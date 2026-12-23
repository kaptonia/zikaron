use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron_net::{env, get, host_is, parse, post_json, read_system_with, set_choice, Ask, Choice, Host, Kind, Limits, Proxy, SystemProxies, USER_AGENT};

fn head_of(s: &mut TcpStream) -> String {
    let mut head = Vec::new();
    let mut one = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && s.read(&mut one).unwrap_or(0) == 1 {
        head.push(one[0]);
    }
    String::from_utf8_lossy(&head).into_owned()
}

fn place(answer: &'static [u8]) -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = seen.clone();
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let head = head_of(&mut s);
            let length = head.lines().find_map(|l| l.strip_prefix("Content-Length: ")).and_then(|n| n.trim().parse::<usize>().ok()).unwrap_or(0);
            let _ = s.read_exact(&mut vec![0u8; length]);
            kept.lock().expect("kept").push(head);
            let _ = s.write_all(answer);
        }
    });
    (port, seen)
}

fn agents(heads: &Mutex<Vec<String>>) -> Vec<String> {
    let mut heads = heads.lock().expect("heads");
    let said = heads.iter().map(|h| h.lines().filter(|l| l.to_ascii_lowercase().starts_with("user-agent:")).collect::<Vec<_>>().join("|")).collect();
    heads.clear();
    said
}

fn read_by(name: &str, value: &str) -> Limits {
    Limits::from_vars(|k| (k == name).then(|| value.to_string()))
}

#[test]
fn a_host_named_once_is_what_every_request_and_every_limit_goes_by() {
    read_system_with(|| Some(SystemProxies::default()));
    let (node, asked) = place(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");
    let (proxy, connects) = place(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let limits = Limits { deadline: Duration::from_secs(5), max_answer: 0 };
    let every_form = || {
        set_choice(Choice::Off);
        post_json(&parse(&format!("http://127.0.0.1:{node}/rpc")).expect("address"), b"{}", &limits, Ask::Once).expect("posted");
        get(&parse(&format!("http://127.0.0.1:{node}/file")).expect("address"), &limits).expect("fetched");
        set_choice(Choice::Manual(Proxy { kind: Kind::Http, host: "127.0.0.1".into(), port: proxy, auth: None }));
        assert!(get(&parse("https://node.invalid/").expect("address"), &limits).is_err(), "the proxy lets nothing through");
        (agents(&asked), agents(&connects))
    };
    let named = |name: &str| (vec![format!("User-Agent: {name}"); 2], vec![format!("User-Agent: {name}")]);

    for torn in ["GUEST\r\nX-Other: 1", "GUEST\n", " GUEST", "GUEST ", "\t", "GU\u{0}EST"] {
        assert!(!host_is(Host { user_agent: torn, ..Host::default() }), "{torn:?}; victim: a host whose name comes from a file and splits the request it is put in");
    }
    assert_eq!(every_form(), named(USER_AGENT), "no host named, and a name not taken names none");
    assert_eq!(read_by(env::TIMEOUT_MS, "250").deadline, Duration::from_millis(250));

    let guest = Host { user_agent: "GUEST", timeout_ms: "GUEST_TIMEOUT_MS", max_answer_bytes: "GUEST_MAX", ..Host::default() };
    assert!(host_is(guest), "the first is taken");
    assert!(!host_is(Host { user_agent: "OTHER", timeout_ms: "OTHER_TIMEOUT_MS", ..Host::default() }), "a second is refused");

    assert_eq!(every_form(), named("GUEST"), "the first stands in every form; victim: a person whose nodes are told another program asks");
    assert_eq!(read_by("GUEST_TIMEOUT_MS", "250").deadline, Duration::from_millis(250));
    assert_eq!(read_by("GUEST_MAX", "9").max_answer, 9);
    assert_eq!(read_by(env::TIMEOUT_SECS, "7").deadline, Duration::from_secs(7), "left empty: this product's own name");
    let own = read_by("NONE", "");
    for passed_over in [env::TIMEOUT_MS, env::MAX_ANSWER_BYTES, "OTHER_TIMEOUT_MS"] {
        let read = read_by(passed_over, "250");
        assert_eq!((read.deadline, read.max_answer), (own.deadline, own.max_answer), "{passed_over}; victim: whoever sets the limit under the name their program gives and has it read under another");
    }
}
