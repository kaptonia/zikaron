use std::io::{Read, Write};
use std::process::Command;
use zikaron::json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_zikaron");

fn request(s: &mut impl Read) -> Option<String> {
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
    Some(String::from_utf8_lossy(&body).to_string())
}

fn result_of(method: &str, chain: u64, head: u64) -> String {
    match method {
        "eth_chainId" => format!("\"0x{chain:x}\""),
        "eth_blockNumber" => format!("\"0x{head:x}\""),
        "eth_getBlockByNumber" => format!("{{\"baseFeePerGas\":\"0x3b9aca00\",\"hash\":\"0x{head:064x}\",\"number\":\"0x{head:x}\",\"timestamp\":\"0x64\"}}"),
        "eth_getLogs" => "[]".into(),
        "eth_getCode" => "\"0x\"".into(),
        _ => "null".into(),
    }
}

fn node() -> String {
    node_on(31337, 0x40)
}

fn node_on(chain: u64, head: u64) -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for tcp in l.incoming().flatten() {
            std::thread::spawn(move || {
                let mut tcp = tcp;
                let Some(body) = request(&mut tcp) else { return };
                let Ok(v) = zikaron::json::parse(body.as_bytes()) else { return };
                let one = |q: &Value| format!("{{\"id\":{},\"jsonrpc\":\"2.0\",\"result\":{}}}", q.member("id").and_then(Value::as_int).unwrap_or(1), result_of(q.member("method").and_then(Value::as_str).unwrap_or(""), chain, head));
                let text = match &v {
                    Value::Arr(qs) => format!("[{}]", qs.iter().map(one).collect::<Vec<_>>().join(",")),
                    q => one(q),
                };
                let _ = tcp.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes());
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

fn scratch(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("zk-asks-out-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("a folder");
    d
}

struct Ran {
    code: i32,
    out: Vec<u8>,
    err: String,
}

fn scan_in(at: &std::path::Path, url: &str, asks: Option<&std::path::Path>, lang: &str) -> Ran {
    scan_on(at, url, asks, lang, (31337, &format!("0x{}", "11".repeat(20)), 16))
}

fn scan_on(at: &std::path::Path, url: &str, asks: Option<&std::path::Path>, lang: &str, (chain, registry, to): (u64, &str, u64)) -> Ran {
    let basis = at.join("basis.json");
    std::fs::write(&basis, format!("{{\"chains\":[{{\"chainId\":{chain},\"fromBlock\":0,\"registries\":[\"{}\"],\"senders\":[\"0x{}\"],\"toBlock\":{to}}}]}}", registry.to_ascii_lowercase(), "22".repeat(20))).expect("a basis");
    let mut c = Command::new(BIN);
    c.args(["scan", "--endpoint", &format!("{chain}={url}"), "--basis", basis.to_str().expect("a path")])
        .current_dir(at)
        .env(zikaron_os::HOME_VAR, at.join("user"))
        .env_remove(app::own::ASKS_OUT)
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .env("LANG", lang);
    if let Some(f) = asks {
        c.env(app::own::ASKS_OUT, f);
    }
    let o = c.output().expect("zikaron runs");
    Ran { code: o.status.code().unwrap_or(-1), out: o.stdout, err: String::from_utf8_lossy(&o.stderr).to_string() }
}

fn scan(at: &std::path::Path, url: &str, asks: Option<&std::path::Path>) -> Ran {
    scan_in(at, url, asks, "en_US.UTF-8")
}

fn digest(node: &str) -> String {
    zikaron::hexfmt::encode(&zikaron::cryptox::sha256(node.as_bytes())).trim_start_matches("0x").to_string()
}

#[test]
fn the_command_line_writes_a_line_for_each_question_and_answers_as_it_does_unset() {
    let at = scratch("lines");
    let url = node();
    let file = at.join("asks.jsonl");
    let unset = scan(&at, &url, None);
    let set = scan(&at, &url, Some(&file));
    assert_eq!((set.code, &set.out), (unset.code, &unset.out), "stdout and exit the same either way: {}", set.err);
    assert_eq!(set.err.lines().count(), unset.err.lines().count(), "stderr as many lines: {} / {}", set.err, unset.err);
    let all = std::fs::read_to_string(&file).expect("the file is written");
    let rows: Vec<Value> = all.lines().map(|l| zikaron::json::parse(l.as_bytes()).expect("a JSON line")).collect();
    assert!(!rows.is_empty(), "a line a question: {}", String::from_utf8_lossy(&set.out));
    for row in &rows {
        for k in ["at", "pid", "ms"] {
            assert!(row.member(k).and_then(Value::as_int).is_some(), "{k}: {all}");
        }
        assert_eq!(row.member("node").and_then(Value::as_str), Some(digest(&format!("{url}/")).as_str()), "the node by the digest of where it is: scheme://host:port/path, the path / when none is written");
        assert!(row.member("method").and_then(Value::as_str).is_some_and(|m| !m.is_empty()) && row.member("ended").and_then(Value::as_str).is_some(), "{all}");
    }
    let logs: Vec<&Value> = rows.iter().filter(|r| r.member("method").and_then(Value::as_str) == Some("eth_getLogs")).collect();
    assert!(!logs.is_empty(), "the scan asked for logs: {all}");
    for r in logs {
        assert!(r.member("from").and_then(Value::as_int).is_some() && r.member("to").and_then(Value::as_int).is_some(), "the block range asked: {all}");
        assert_eq!(r.member("ended").and_then(Value::as_str), Some("answered"));
        assert_eq!(r.member("logs").and_then(Value::as_int), Some(0));
        assert!(r.member("bytes").and_then(Value::as_int).is_some_and(|b| b > 0));
    }
    assert!(!all.contains("127.0.0.1") && !all.contains(url.rsplit(':').next().unwrap_or_default()), "no address, host or port: {all}");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_file_that_cannot_be_opened_is_said_once_and_the_answer_is_as_unset() {
    let at = scratch("folder");
    let url = node();
    let folder = at.join("a-folder");
    std::fs::create_dir_all(&folder).expect("a folder");
    let unset = scan(&at, &url, None);
    let set = scan(&at, &url, Some(&folder));
    assert_eq!((set.code, &set.out), (unset.code, &unset.out), "stdout and exit the same either way: {}", set.err);
    assert_eq!(set.err.lines().count(), unset.err.lines().count() + 1, "one line more: {} / {}", set.err, unset.err);
    assert_eq!(set.err.matches(app::own::ASKS_OUT).count(), 1, "said once: {}", set.err);
    if let Some(first) = unset.err.lines().next() {
        assert_eq!(set.err.lines().next(), Some(first), "the answer's own first line stays first: {}", set.err);
    }
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_file_that_cannot_be_written_is_said_in_two_parts_in_the_language_asked() {
    let at = scratch("words");
    let url = node();
    let folder = at.join("a-folder");
    std::fs::create_dir_all(&folder).expect("a folder");
    let (zh, en) = app::lang::both(app::lang::Key::AsksOutUnwritable);
    let path = folder.display().to_string();
    for (lang, template, other, next) in [("en_US.UTF-8", en, zh, "Point it at a writable file."), ("zh_CN.UTF-8", zh, en, "请改指一个可写的文件。")] {
        let unset = scan_in(&at, &url, None, lang);
        let set = scan_in(&at, &url, Some(&folder), lang);
        assert_eq!((set.code, &set.out), (unset.code, &unset.out), "{lang}: stdout and exit the same either way: {}", set.err);
        let extra: Vec<&str> = set.err.lines().filter(|l| !unset.err.lines().any(|u| u == *l)).collect();
        assert_eq!(extra.len(), 1, "{lang}: one line more, once: {}", set.err);
        let line = extra[0];
        let head = template.split("{0}").next().unwrap_or_default();
        assert!(line.starts_with(head) && line.contains(&path) && line.ends_with(next), "{lang}: what happened, the path, then what to do: {line}");
        assert!(!line.starts_with(other.split("{0}").next().unwrap_or_default()), "{lang}: not the other language: {line}");
        assert_eq!(set.err.lines().last(), Some(line), "{lang}: after the answer's own lines: {}", set.err);
    }
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_scan_from_block_zero_on_a_preset_registry_asks_from_its_deployment_block() {
    let at = scratch("floor");
    let row = zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == 11_155_111).expect("the preset row");
    let head = row.from_block + 200;
    let url = node_on(row.chain_id, head);
    let file = at.join("asks.jsonl");
    let ran = scan_on(&at, &url, Some(&file), "en_US.UTF-8", (row.chain_id, row.registry, head));
    let all = std::fs::read_to_string(&file).unwrap_or_default();
    let starts: Vec<u64> = all.lines().filter_map(|l| zikaron::json::parse(l.as_bytes()).ok()).filter(|r| r.member("method").and_then(Value::as_str) == Some("eth_getLogs")).filter_map(|r| r.member("from").and_then(Value::as_int)).collect();
    assert!(!starts.is_empty(), "the registry's logs were asked: {all} / {}", ran.err);
    assert!(starts.iter().all(|f| *f == row.from_block), "every log question from block {}: {starts:?}", row.from_block);
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn each_line_says_the_lane_it_went_by_and_the_logs_go_to_the_log_index() {
    let at = scratch("lane");
    let public = node();
    let index = node();
    let file = at.join("asks.jsonl");
    let basis = at.join("basis.json");
    std::fs::write(&basis, format!("{{\"chains\":[{{\"chainId\":31337,\"fromBlock\":0,\"registries\":[\"0x{}\"],\"senders\":[\"0x{}\"],\"toBlock\":16}}]}}", "11".repeat(20), "22".repeat(20))).expect("a basis");
    let o = Command::new(BIN)
        .args(["scan", "--endpoint", &format!("31337={public}"), "--log-index", &format!("31337={index}"), "--basis", basis.to_str().expect("a path")])
        .current_dir(&at)
        .env(zikaron_os::HOME_VAR, at.join("user"))
        .env("LANG", "en_US.UTF-8")
        .env(app::own::ASKS_OUT, &file)
        .output()
        .expect("zikaron runs");
    let all = std::fs::read_to_string(&file).unwrap_or_default();
    let rows: Vec<Value> = all.lines().filter_map(|l| zikaron::json::parse(l.as_bytes()).ok()).collect();
    let lane = |r: &Value| r.member("lane").and_then(Value::as_str).unwrap_or_default().to_string();
    let node_of = |url: &str| digest(&format!("{url}/"));
    assert!(!rows.is_empty(), "{all} / {}", String::from_utf8_lossy(&o.stderr));
    for r in &rows {
        let at_index = r.member("node").and_then(Value::as_str) == Some(node_of(&index).as_str());
        assert_eq!(lane(r), if at_index { "index" } else { "node" }, "each line says its lane: {all}");
    }
    let logs: Vec<&Value> = rows.iter().filter(|r| r.member("method").and_then(Value::as_str) == Some("eth_getLogs")).collect();
    assert!(!logs.is_empty() && logs.iter().all(|r| lane(r) == "index"), "the logs asked of the log index alone: {all}");
    let _ = std::fs::remove_dir_all(&at);
}

const REGISTRY_CODE: &str = include_str!("../../zikaron-send/tests/data/ZikaronRegistry.runtime.hex");
const REVOCATION_CODE: &str = include_str!("../../zikaron-send/tests/data/ZikaronRevocation.runtime.hex");
const BOOK_CODE: &str = include_str!("../../zikaron-send/tests/data/SuccessionBook.runtime.hex");

fn preset_node(head: u64) -> String {
    let chain = 11_155_111u64;
    let row = zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == chain).expect("the preset row");
    let reg = row.registry.to_ascii_lowercase();
    let rev = zikaron::hexfmt::encode(&zikaron_anchor::revoke::at(chain).expect("revocations"));
    let book = zikaron::hexfmt::encode(&zikaron_anchor::book::at(chain).expect("book"));
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for tcp in l.incoming().flatten() {
            let (reg, rev, book) = (reg.clone(), rev.clone(), book.clone());
            std::thread::spawn(move || {
                let mut tcp = tcp;
                let Some(body) = request(&mut tcp) else { return };
                let Ok(v) = zikaron::json::parse(body.as_bytes()) else { return };
                let one = |q: &Value| {
                    let method = q.member("method").and_then(Value::as_str).unwrap_or("");
                    let first = q.member("params").and_then(Value::as_arr).and_then(|p| p.first());
                    let result = match method {
                        "eth_getCode" => {
                            let at = first.and_then(Value::as_str).unwrap_or_default().to_ascii_lowercase();
                            let code = if at == reg { REGISTRY_CODE.trim() } else if at == rev { REVOCATION_CODE.trim() } else if at == book { BOOK_CODE.trim() } else { "0x" };
                            format!("\"{code}\"")
                        }
                        "eth_call" => {
                            let data = first.and_then(|c| c.member("data").or_else(|| c.member("input"))).and_then(Value::as_str).unwrap_or_default().to_string();
                            let who = if data.len() >= 74 { data[data.len() - 40..].to_string() } else { "0".repeat(40) };
                            format!("\"0x{:0>64}\"", who)
                        }
                        "eth_getBlockByNumber" => {
                            let n = first.and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok()).unwrap_or(head).min(head);
                            format!("{{\"baseFeePerGas\":\"0x3b9aca00\",\"hash\":\"0x{n:064x}\",\"number\":\"0x{n:x}\",\"timestamp\":\"0x{:x}\"}}", 1_700_000_000 + n * 12)
                        }
                        m => result_of(m, chain, head),
                    };
                    format!("{{\"id\":{},\"jsonrpc\":\"2.0\",\"result\":{}}}", q.member("id").and_then(Value::as_int).unwrap_or(1), result)
                };
                let text = match &v {
                    Value::Arr(qs) => format!("[{}]", qs.iter().map(one).collect::<Vec<_>>().join(",")),
                    q => one(q),
                };
                let _ = tcp.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes());
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

#[test]
fn a_face_read_through_given_nodes_asks_its_logs_of_the_log_index_alone() {
    let at = scratch("face-index");
    let head = zikaron_anchor::revoke::row(11_155_111).expect("the row").from_block + 500;
    let (a, b, index) = (preset_node(head), preset_node(head), preset_node(head));
    let ledger = at.join("ledger");
    let made = Command::new(BIN)
        .args(["init", "--ledger", ledger.to_str().expect("a path"), "--key", "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d", "--statement", "face"])
        .current_dir(&at)
        .env(zikaron_os::HOME_VAR, at.join("user"))
        .output()
        .expect("zikaron runs");
    assert_eq!(made.status.code(), Some(0), "{}", String::from_utf8_lossy(&made.stdout));
    let root = format!("0x{}", "22".repeat(20));
    for (form, whose) in [("root", ["--root", root.as_str()]), ("ledger", ["--ledger", ledger.to_str().expect("a path")])] {
        face_read_through(&at, form, &whose, (&a, &b, &index));
    }
    let _ = std::fs::remove_dir_all(&at);
}

fn face_read_through(at: &std::path::Path, form: &str, whose: &[&str; 2], (a, b, index): (&str, &str, &str)) {
    let file = at.join(format!("asks-{form}.jsonl"));
    let o = Command::new(BIN)
        .args(["face-table", whose[0], whose[1], "--endpoint", &format!("11155111={a}"), "--endpoint", &format!("11155111={b}"), "--log-index", &format!("11155111={index}")])
        .current_dir(at)
        .env(zikaron_os::HOME_VAR, at.join("user"))
        .env("LANG", "en_US.UTF-8")
        .env(app::own::ASKS_OUT, &file)
        .output()
        .expect("zikaron runs");
    let all = std::fs::read_to_string(&file).unwrap_or_default();
    let rows: Vec<Value> = all.lines().filter_map(|l| zikaron::json::parse(l.as_bytes()).ok()).collect();
    let logs: Vec<&Value> = rows.iter().filter(|r| r.member("method").and_then(Value::as_str) == Some("eth_getLogs")).collect();
    assert!(!logs.is_empty(), "{form}: the face read asked for logs: {} / {} / {all}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(logs.iter().all(|r| r.member("lane").and_then(Value::as_str) == Some("index") && r.member("node").and_then(Value::as_str) == Some(digest(&format!("{index}/")).as_str())), "{form}: every log question to the log index alone: {all}");
}


fn kept_log() -> String {
    format!(r#"{{"address":"0x{}","blockHash":"0x{:064x}","blockNumber":"0x7","data":"0x","logIndex":"0x0","topics":["0x{}"],"transactionHash":"0x{}","transactionIndex":"0x0"}}"#, "11".repeat(20), 7, "aa".repeat(32), "cd".repeat(32))
}

fn logs_node(head: u64, logs: bool) -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for tcp in l.incoming().flatten() {
            std::thread::spawn(move || {
                let mut tcp = tcp;
                let Some(body) = request(&mut tcp) else { return };
                let Ok(v) = zikaron::json::parse(body.as_bytes()) else { return };
                let one = |q: &Value| {
                    let method = q.member("method").and_then(Value::as_str).unwrap_or("");
                    let first = q.member("params").and_then(Value::as_arr).and_then(|p| p.first()).cloned().unwrap_or(Value::Null);
                    let n = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok());
                    let result = match method {
                        "eth_getLogs" if logs => {
                            let (from, to) = (n(first.member("fromBlock")).unwrap_or(0), n(first.member("toBlock")).unwrap_or(head));
                            if (from..=to).contains(&7) { format!("[{}]", kept_log()) } else { "[]".into() }
                        }
                        "eth_getTransactionReceipt" if !logs => format!(r#"{{"blockHash":"0x{:064x}","blockNumber":"0x7","logs":[{}],"status":"0x1","transactionHash":"0x{}"}}"#, 7, kept_log(), "cd".repeat(32)),
                        "eth_getBlockByNumber" => {
                            let b = n(Some(&first)).unwrap_or(head);
                            format!(r#"{{"baseFeePerGas":"0x3b9aca00","hash":"0x{b:064x}","number":"0x{b:x}","timestamp":"0x64"}}"#)
                        }
                        other => result_of(other, 31337, head),
                    };
                    format!("{{\"id\":{},\"jsonrpc\":\"2.0\",\"result\":{result}}}", q.member("id").and_then(Value::as_int).unwrap_or(1))
                };
                let text = match &v {
                    Value::Arr(qs) => format!("[{}]", qs.iter().map(one).collect::<Vec<_>>().join(",")),
                    q => one(q),
                };
                let _ = tcp.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes());
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

#[test]
fn a_scan_read_again_asks_no_receipt_for_the_logs_its_record_holds() {
    let at = scratch("vouched-again");
    let public = logs_node(0x200, false);
    let index = logs_node(0x200, true);
    let basis = at.join("basis.json");
    std::fs::write(&basis, format!("{{\"chains\":[{{\"chainId\":31337,\"fromBlock\":0,\"registries\":[\"0x{}\"],\"senders\":[\"0x{}\"],\"toBlock\":512}}]}}", "11".repeat(20), "22".repeat(20))).expect("a basis");
    let run = |file: &std::path::Path| {
        let o = Command::new(BIN)
            .args(["scan", "--endpoint", &format!("31337={public}"), "--log-index", &format!("31337={index}"), "--basis", basis.to_str().expect("a path")])
            .current_dir(&at)
            .env(zikaron_os::HOME_VAR, at.join("user"))
            .env("LANG", "en_US.UTF-8")
            .env(app::own::ASKS_OUT, file)
            .output()
            .expect("zikaron runs");
        let all = std::fs::read_to_string(file).unwrap_or_default();
        let receipts = all.lines().filter_map(|l| zikaron::json::parse(l.as_bytes()).ok()).filter(|r: &Value| r.member("method").and_then(Value::as_str) == Some("eth_getTransactionReceipt")).count();
        (o.status.code(), receipts, all, String::from_utf8_lossy(&o.stderr).to_string())
    };
    let (code, first, all, err) = run(&at.join("first.jsonl"));
    assert_eq!((code, first), (Some(0), 1), "the first read checks the index's log on the node: {all} / {err}");
    let (code, again, all, err) = run(&at.join("again.jsonl"));
    assert_eq!((code, again), (Some(0), 0), "read again on the same node and record: no receipt asked: {all} / {err}");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_log_index_behind_the_window_is_named_among_the_unanswered() {
    let at = scratch("index-behind");
    let public = logs_node(0x200, false);
    let index = logs_node(0x30, true);
    let basis = at.join("basis.json");
    std::fs::write(&basis, format!("{{\"chains\":[{{\"chainId\":31337,\"fromBlock\":64,\"registries\":[\"0x{}\"],\"senders\":[\"0x{}\"],\"toBlock\":512}}]}}", "11".repeat(20), "22".repeat(20))).expect("a basis");
    let o = Command::new(BIN)
        .args(["scan", "--endpoint", &format!("31337={public}"), "--log-index", &format!("31337={index}"), "--basis", basis.to_str().expect("a path")])
        .current_dir(&at)
        .env(zikaron_os::HOME_VAR, at.join("user"))
        .env("LANG", "en_US.UTF-8")
        .output()
        .expect("zikaron runs");
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(o.status.code(), Some(0), "read by the public node as before: {out} / {}", String::from_utf8_lossy(&o.stderr));
    let v = zikaron::json::parse(out.as_bytes()).expect("an answer");
    let unanswered: Vec<String> = v.member("unanswered").and_then(Value::as_arr).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    assert!(unanswered.iter().any(|u| u.contains("LOG_INDEX") && u.contains("BEHIND 48")), "the log index behind the window is named; victim: one whose reads all go to the public nodes without a word: {unanswered:?}");
    let _ = std::fs::remove_dir_all(&at);
}
