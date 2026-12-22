use std::io::{Read, Write};
use std::sync::Arc;
use zikaron::json::Value;
use zikaron_anchor::rpc::{self, Endpoint};

const KEY: &str = "K-ASKS-OUT-SECRET";

fn request(s: &mut impl Read) -> Option<(String, String, String)> {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    let split = loop {
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p + 4;
        }
        match s.read(&mut chunk) {
            Ok(0) | Err(_) => return None,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    };
    let head = String::from_utf8_lossy(&buf[..split]).to_string();
    let want: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0))).unwrap_or(0);
    let mut body = buf[split..].to_vec();
    while body.len() < want {
        match s.read(&mut chunk) {
            Ok(0) | Err(_) => return None,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
        }
    }
    let mut line = head.lines().next().unwrap_or("").split(' ');
    Some((line.next().unwrap_or("").to_string(), line.next().unwrap_or("").to_string(), String::from_utf8_lossy(&body).to_string()))
}

enum Says {
    Http(u16, String),
    Close,
    Wait,
}

fn plain(answer: impl Fn(&str, u16) -> Says + Send + Sync + 'static) -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    let answer = Arc::new(answer);
    std::thread::spawn(move || {
        for tcp in l.incoming().flatten() {
            let answer = answer.clone();
            std::thread::spawn(move || {
                let mut tcp = tcp;
                let Some((_, _, body)) = request(&mut tcp) else { return };
                match answer(&body, port) {
                    Says::Http(status, text) => {
                        let _ = tcp.write_all(format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes());
                    }
                    Says::Close => {}
                    Says::Wait => std::thread::sleep(std::time::Duration::from_secs(3)),
                }
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

fn result_of(method: &str) -> &'static str {
    match method {
        "eth_chainId" => "\"0x7a69\"",
        "eth_blockNumber" => "\"0x40\"",
        "eth_getLogs" => "[{\"logIndex\":\"0x0\"},{\"logIndex\":\"0x1\"}]",
        _ => "null",
    }
}

fn answered(body: &str) -> Says {
    let v = zikaron::json::parse(body.as_bytes()).expect("a JSON body");
    let one = |q: &Value| format!("{{\"id\":{},\"jsonrpc\":\"2.0\",\"result\":{}}}", q.member("id").and_then(Value::as_int).unwrap_or(1), result_of(q.member("method").and_then(Value::as_str).unwrap_or("")));
    match &v {
        Value::Arr(qs) => Says::Http(200, format!("[{}]", qs.iter().map(one).collect::<Vec<_>>().join(","))),
        q => Says::Http(200, one(q)),
    }
}

fn dead() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://127.0.0.1:{}", l.local_addr().expect("addr").port());
    drop(l);
    url
}


fn logs_params() -> Value {
    Value::Arr(vec![Value::Obj(vec![("fromBlock".into(), Value::Str("0x10".into())), ("toBlock".into(), Value::Str("0x20".into()))])])
}

#[derive(Clone, Debug)]
struct Seen {
    place: String,
    method: String,
    methods: Vec<String>,
    from: Value,
    to: Value,
    ms: u128,
    ended: String,
    detail: String,
    lane: String,
}

fn seen() -> &'static std::sync::Mutex<Vec<Seen>> {
    static ALL: std::sync::OnceLock<std::sync::Mutex<Vec<Seen>>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    static ON: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ON.get_or_init(|| {
        assert!(rpc::watch_asks(|a| {
            let (ended, detail) = match &a.ended {
                rpc::Ended::Answered { logs, bytes } => ("answered", format!("{logs:?} {bytes}")),
                rpc::Ended::Rejected(w) => ("rejected", (*w).to_string()),
                rpc::Ended::Deadline => ("deadline", String::new()),
                rpc::Ended::Closed => ("closed", String::new()),
                rpc::Ended::Status(c) => ("status", c.to_string()),
                rpc::Ended::Broke(k) => ("broke", (*k).to_string()),
                rpc::Ended::Unserved => ("unserved", String::new()),
                rpc::Ended::Contradiction => ("contradiction", String::new()),
            };
            let one = Seen { place: a.place.into(), method: a.method.into(), methods: a.methods.iter().map(|m| (*m).to_string()).collect(), from: a.from.clone(), to: a.to.clone(), ms: a.took.as_millis(), ended: ended.into(), detail, lane: a.lane.word().into() };
            seen().lock().unwrap_or_else(|e| e.into_inner()).push(one);
        }), "the watch is installed once");
    });
    all
}

fn of(place: &str) -> Vec<Seen> {
    seen().lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|s| s.place == place).cloned().collect()
}

#[test]
fn the_watch_is_handed_each_round_trip_by_where_its_node_is_and_how_it_ended() {
    let _ = seen();
    let good = plain(|body, _| answered(body));
    let refusing = plain(|_, port| Says::Http(200, format!("{{\"id\":1,\"jsonrpc\":\"2.0\",\"error\":{{\"code\":-32005,\"message\":\"too many results at http://127.0.0.1:{port}\"}}}}")));
    let busy = plain(|_, _| Says::Http(503, "busy".into()));
    let letting_go = plain(|_, _| Says::Close);
    let slow = plain(|_, _| Says::Wait);
    let gone = dead();
    let mut g = rpc::Http::new(&good).expect("a node");
    assert!(g.call("eth_getLogs", &logs_params()).is_ok());
    let asks: Vec<rpc::Ask<'_>> = vec![("eth_chainId", Value::Arr(Vec::new())), ("eth_blockNumber", Value::Arr(Vec::new())), ("eth_chainId", Value::Arr(Vec::new()))];
    assert!(matches!(g.call_batch(&asks), Some(Ok(_))));
    assert!(rpc::Http::new(&refusing).expect("a node").call("eth_getLogs", &logs_params()).is_err());
    assert!(rpc::Http::new(&busy).expect("a node").call("eth_blockNumber", &Value::Arr(Vec::new())).is_err());
    assert!(rpc::Http::new(&letting_go).expect("a node").call("eth_blockNumber", &Value::Arr(Vec::new())).is_err());
    let limits = rpc::Limits { deadline: std::time::Duration::from_millis(300), max_answer: 1 << 20 };
    assert!(rpc::Http::new(&slow).expect("a node").with_limits(limits).call("eth_blockNumber", &Value::Arr(Vec::new())).is_err());
    assert!(rpc::Http::new(&gone).expect("a node").call("eth_blockNumber", &Value::Arr(Vec::new())).is_err());
    let indexed = plain(|body, _| answered(body));
    assert!(rpc::on_index(|| rpc::Http::new(&indexed).expect("a log index").call("eth_getLogs", &logs_params())).is_ok());
    let place = |url: &str| format!("{url}/");
    assert_eq!(of(&place(&indexed)).iter().map(|s| s.lane.as_str()).collect::<Vec<_>>(), ["index"], "a question to the log index is said as the index lane");
    let g = of(&place(&good));
    assert!(g.iter().all(|s| s.lane == "node"), "a question to a node is said as the node lane: {g:?}");
    assert_eq!(g.len(), 2, "one a round trip: {g:?}");
    assert_eq!((g[0].method.as_str(), &g[0].from, &g[0].to, g[0].ended.as_str(), g[0].detail.as_str()), ("eth_getLogs", &Value::Int(16), &Value::Int(32), "answered", "Some(2) 73"), "{g:?}");
    assert_eq!((g[1].method.as_str(), g[1].methods.clone(), &g[1].from, g[1].ended.as_str()), ("batch", vec!["eth_chainId".to_string(), "eth_blockNumber".into(), "eth_chainId".into()], &Value::Null, "answered"), "{g:?}");
    let r = of(&place(&refusing));
    assert_eq!((r.len(), r[0].ended.as_str()), (1, "rejected"), "{r:?}");
    assert!(r[0].detail.contains("too many results") && !r[0].detail.contains("127.0.0.1"), "the node's words, its address taken out: {r:?}");
    assert_eq!(of(&place(&busy)).iter().map(|s| (s.ended.clone(), s.detail.clone())).collect::<Vec<_>>(), vec![("status".to_string(), "503".to_string())]);
    assert_eq!(of(&place(&letting_go)).iter().map(|s| (s.ended.clone(), s.detail.clone())).collect::<Vec<_>>(), vec![("broke".to_string(), "stream".to_string())], "a connection let go with no answer");
    let s = of(&place(&slow));
    assert_eq!((s.len(), s[0].ended.as_str()), (1, "deadline"), "{s:?}");
    assert!(s[0].ms >= 300, "{s:?}");
    assert_eq!(of(&place(&gone)).iter().map(|s| (s.ended.clone(), s.detail.clone())).collect::<Vec<_>>(), vec![("broke".to_string(), "connect".to_string())]);
}

fn tls_service(answer: impl Fn(&str, &str) -> String + Send + Sync + 'static) -> u16 {
    let _ = zikaron_net::drive_trust_root(include_bytes!("../../zikaron-net/tests/fixtures/tls/ca.crt.der"));
    let cfg = Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_no_client_auth()
            .with_single_cert(
                vec![rustls::pki_types::CertificateDer::from(include_bytes!("../../zikaron-net/tests/fixtures/tls/localhost.crt.der").to_vec())],
                rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(include_bytes!("../../zikaron-net/tests/fixtures/tls/localhost.key.der").to_vec())),
            )
            .expect("the certificate"),
    );
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    let answer = Arc::new(answer);
    let l6 = std::net::TcpListener::bind(("::1", port)).ok();
    for l in std::iter::once(l).chain(l6) {
        let (cfg, answer) = (cfg.clone(), answer.clone());
        std::thread::spawn(move || {
            for tcp in l.incoming().flatten() {
                let (cfg, answer) = (cfg.clone(), answer.clone());
                std::thread::spawn(move || {
                    let Ok(conn) = rustls::ServerConnection::new(cfg) else { return };
                    let mut tls = rustls::StreamOwned::new(conn, tcp);
                    let Some((m, t, _)) = request(&mut tls) else { return };
                    let text = answer(&m, &t);
                    let _ = tls.write_all(format!("HTTP/1.1 200 X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes());
                    tls.conn.send_close_notify();
                    let _ = tls.flush();
                });
            }
        });
    }
    port
}

fn query<'a>(target: &'a str, k: &str) -> Option<&'a str> {
    target.split_once('?')?.1.split('&').filter_map(|kv| kv.split_once('=')).find(|(x, _)| *x == k).map(|(_, v)| v)
}

#[test]
fn a_rest_row_is_handed_as_rest_and_its_service_and_its_key_is_handed_nowhere() {
    let _ = seen();
    let port = tls_service(|_, t| match (query(t, "module"), query(t, "action")) {
        (Some("proxy"), Some("eth_blockNumber")) => r#"{"jsonrpc":"2.0","id":1,"result":"0x100"}"#.into(),
        _ => r#"{"status":"0","message":"NOTOK","result":"Error! Invalid action"}"#.into(),
    });
    zikaron_anchor::rest::hold_keys(vec![(format!("localhost:{port}"), KEY.into())]);
    let row = zikaron_send::node::Endpoint::at(1, zikaron_send::node::NodeAddr::rest(&format!("https://localhost:{port}/api"), 1));
    let _ = zikaron_send::node::serving(&[row], 1);
    let rows = of(&format!("rest://localhost:{port}"));
    assert!(!rows.is_empty(), "the REST row's questions are handed to the watch by rest:// and its service");
    assert!(rows.iter().all(|r| r.method.contains('.')), "a REST question by its module and action: {rows:?}");
    assert!(rows.iter().any(|r| r.method == "proxy.eth_blockNumber" && r.ended == "answered"), "{rows:?}");
    assert!(rows.iter().all(|r| r.lane == "rest"), "a REST row's question is said as the rest lane: {rows:?}");
    let all = format!("{:?}", seen().lock().unwrap_or_else(|e| e.into_inner()));
    assert!(!all.contains(KEY), "the key is handed nowhere");
}
