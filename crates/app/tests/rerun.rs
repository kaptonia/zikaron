use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

const BIN: &str = env!("CARGO_BIN_EXE_zikaron");
const KEY: &str = "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d";
const HASH: [u8; 32] = [0x77; 32];

const UNREAD: &str = "unread";

#[derive(Clone, Default)]
struct Scene {
    refuse: bool,
    receipt: Option<String>,
    holds: bool,
    latest: u64,
    pending: u64,
    serves: Option<u64>,
    base: Option<&'static str>,
    gas: Option<&'static str>,
    known: bool,
}

struct Node {
    url: String,
    scene: Arc<Mutex<Scene>>,
    asked: Arc<Mutex<Vec<String>>>,
    raws: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Node {
    fn set(&self, s: Scene) {
        *self.scene.lock().unwrap() = s;
        self.asked.lock().unwrap().clear();
    }
    fn asked(&self, m: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|x| *x == m).count()
    }
    fn broadcasts(&self) -> usize {
        self.raws.lock().unwrap().len()
    }
}

fn node() -> Node {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let scene: Arc<Mutex<Scene>> = Arc::default();
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let raws: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
    let (sc, a, r) = (scene.clone(), asked.clone(), raws.clone());
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let (sc, a, r) = (sc.clone(), a.clone(), r.clone());
            std::thread::spawn(move || {
                let mut s = s;
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                let body = loop {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => raw.extend_from_slice(&buf[..n]),
                    }
                    let text = String::from_utf8_lossy(&raw).to_string();
                    if let Some(i) = text.find("\r\n\r\n") {
                        let len: usize = text[..i].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                        if raw.len() >= i + 4 + len {
                            break text[i + 4..].to_string();
                        }
                    }
                };
                let req = zikaron::json::parse(body.as_bytes()).unwrap_or(zikaron::json::Value::Null);
                let method = req.member("method").and_then(|m| m.as_str()).unwrap_or("").to_string();
                let params: Vec<zikaron::json::Value> = match req.member("params") {
                    Some(zikaron::json::Value::Arr(p)) => p.clone(),
                    _ => Vec::new(),
                };
                let id = body.split("\"id\":").nth(1).and_then(|x| x.split([',', '}']).next()).unwrap_or("1").trim().to_string();
                a.lock().unwrap().push(method.clone());
                let scene = sc.lock().unwrap().clone();
                let result: Result<String, String> = match method.as_str() {
                    "eth_chainId" => Ok(scene.serves.map(|c| format!("\"0x{c:x}\"")).unwrap_or_else(|| "null".into())),
                    "eth_blockNumber" => Ok("\"0x40\"".into()),
                    "eth_getBlockByNumber" if scene.base == Some(UNREAD) => Err("{\"code\":-32000,\"message\":\"header not found\"}".into()),
                    "eth_getBlockByNumber" => Ok(format!("{{\"baseFeePerGas\":\"{}\",\"number\":\"0x40\",\"timestamp\":\"0x64\"}}", scene.base.unwrap_or("0x3b9aca00"))),
                    "eth_feeHistory" => Ok("{\"oldestBlock\":\"0x2d\",\"reward\":[[\"0x5f5e100\"]]}".into()),
                    "eth_estimateGas" if scene.gas == Some(UNREAD) => Err("{\"code\":-32005,\"message\":\"request limit reached\"}".into()),
                    "eth_estimateGas" => Ok(format!("\"{}\"", scene.gas.unwrap_or("0x7530"))),
                    "eth_getCode" => Ok("\"0x\"".into()),
                    "eth_getBalance" => Ok("\"0xde0b6b3a7640000\"".into()),
                    "eth_getLogs" => Ok("[]".into()),
                    "eth_getTransactionCount" => {
                        let n = if params.get(1).and_then(|x| x.as_str()) == Some("latest") { scene.latest } else { scene.pending };
                        Ok(format!("\"0x{n:x}\""))
                    }
                    "eth_sendRawTransaction" => {
                        let bytes = params.first().and_then(|x| x.as_str()).and_then(zikaron::hexfmt::decode).unwrap_or_default();
                        let h = zikaron::cryptox::keccak256(&bytes);
                        r.lock().unwrap().push(bytes);
                        if scene.serves.is_some_and(|c| c != 31337) {
                            Err("{\"code\":-32000,\"message\":\"invalid chain id for signer\"}".into())
                        } else if scene.known {
                            Err("{\"code\":-32000,\"message\":\"already known\"}".into())
                        } else if scene.refuse {
                            Err("{\"code\":-32000,\"message\":\"insufficient funds for gas * price + value\"}".into())
                        } else {
                            Ok(format!("\"{}\"", zikaron::hexfmt::encode(&h)))
                        }
                    }
                    "eth_getTransactionReceipt" => Ok(scene.receipt.clone().unwrap_or_else(|| "null".into())),
                    "eth_getTransactionByHash" if scene.holds => {
                        let h = params.first().and_then(|x| x.as_str()).unwrap_or_default().to_string();
                        Ok(format!("{{\"hash\":\"{h}\",\"nonce\":\"0x0\"}}"))
                    }
                    _ => Ok("null".into()),
                };
                let body = match result {
                    Ok(v) => format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{v}}}"),
                    Err(e) => format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{e}}}"),
                };
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    Node { url, scene, asked, raws }
}

struct Ran {
    code: i32,
    out: zikaron::json::Value,
    err: String,
}

impl Ran {
    fn text(&self, k: &str) -> String {
        self.out.member(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
    }
}

fn home(tag: &str) -> PathBuf {
    let h = std::env::temp_dir().join(format!("zk-cli-rerun-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&h);
    std::fs::create_dir_all(&h).expect("a home");
    h
}

fn anchor(home: &Path, n: &Node) -> Ran {
    anchor_where(n, |c| {
        c.env(zikaron_os::HOME_VAR, home);
    })
}

fn anchor_where(n: &Node, set: impl FnOnce(&mut Command)) -> Ran {
    let mut c = Command::new(BIN);
    c.args(["anchor", "--endpoint", &format!("31337={}", n.url), "--key", KEY, "--form", "registry", "--registry", "0x5fbdb2315678afecb367f032d93f642f64180aa3", "--hash", &zikaron::hexfmt::encode(&HASH), "--wait-secs", "0"]);
    set(&mut c);
    let o = c.output().expect("zikaron runs");
    Ran { code: o.status.code().unwrap_or(-1), out: zikaron::json::parse(&o.stdout).unwrap_or(zikaron::json::Value::Null), err: String::from_utf8_lossy(&o.stderr).to_string() }
}

fn record(home: &Path) -> PathBuf {
    let key = zikaron::hexfmt::scalar32(KEY).expect("a key");
    let from = zikaron::cryptox::address_of_privkey(&key).expect("an address");
    let (machine, _) = zikaron_os::machine::of(&zikaron_os::machine::pointer_dir(home)).expect("the machine folder");
    let registry = zikaron::hexfmt::decode("0x5fbdb2315678afecb367f032d93f642f64180aa3").and_then(|b| <[u8; 20]>::try_from(b.as_slice()).ok()).expect("a registry");
    let (to, data) = zikaron_anchor::send::target(zikaron_anchor::send::Form::Registry, Some(registry), &[HASH], None, from).expect("the calldata");
    zikaron_cli::sent::place(&machine, 31337, &from, &to, &data)
}

fn seal_of(at: &Path) -> zikaron_cli::sent::Seal {
    zikaron_cli::sent::Seal::of(&zikaron::hexfmt::scalar32(KEY).expect("a key"), at)
}

fn read_record(home: &Path) -> Result<Vec<(u64, [u8; 32])>, String> {
    let at = record(home);
    zikaron_cli::sent::read(&at, &seal_of(&at))
}

fn hex(raw: &[u8]) -> String {
    zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(raw))
}

#[test]
fn a_rerun_asks_about_what_was_sent_before_signing_anything_new() {
    let h = home("story");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("token")), (1, "E_SEND_REFUSED".to_string(), "BROADCAST_REFUSED".to_string()), "victim: one whose every node refused the transaction itself, told it is unknown and to run again: {}", r.err);
    assert!(r.text("detail").contains("insufficient funds"), "each node's own words: {}", r.text("detail"));
    let first = hex(&n.raws.lock().unwrap()[0]);
    assert_eq!(r.text("tx"), first, "the broadcast's trouble carries the hash");
    assert_eq!(read_record(&h).expect("the record").len(), 1, "landed");
    n.set(Scene { holds: true, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_TX_NOT_YET".to_string(), first.clone()), "in the pool");
    assert_eq!((n.broadcasts(), n.asked("eth_estimateGas"), n.asked("eth_getTransactionCount")), (1, 0, 0), "in the pool: nothing new");
    n.set(Scene { receipt: Some("{\"blockNumber\":\"0x9\",\"status\":\"0x1\"}".into()), ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("tx")), (0, first.clone()), "in the block");
    assert_eq!(r.out.member("blockNumber"), Some(&zikaron::json::Value::Int(9)));
    assert_eq!(n.broadcasts(), 1, "in the block: nothing new");
    n.set(Scene { receipt: Some("\"0x1\"".into()), ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_UNREACHABLE".to_string(), first.clone()), "another shape");
    assert_eq!(n.broadcasts(), 1, "another shape: nothing new");
    n.set(Scene { latest: 1, pending: 1, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (1, "E_TX_VOID".to_string(), first.clone()), "void: {}", r.err);
    assert_eq!(n.broadcasts(), 1, "void: nothing sent now");
    assert_eq!(read_record(&h).expect("the record"), vec![], "the void one no longer waited on");
    n.set(Scene { latest: 1, pending: 1, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!(n.broadcasts(), 2, "sent afresh");
    let second = hex(&n.raws.lock().unwrap()[1]);
    assert_ne!(second, first);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_TX_NOT_YET".to_string(), second.clone()));
    let mut tx2 = [0u8; 32];
    tx2.copy_from_slice(&zikaron::hexfmt::decode(&second).unwrap());
    assert_eq!(read_record(&h).expect("the record"), vec![(1, tx2)], "the new one at the nonce now");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_void_then_a_send_refused_again_answers_with_the_new_hash() {
    let h = home("void-again");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let _ = anchor(&h, &n);
    n.set(Scene { latest: 1, pending: 1, ..Scene::default() });
    assert_eq!(anchor(&h, &n).text("reason"), "E_TX_VOID");
    n.set(Scene { refuse: true, latest: 1, pending: 1, ..Scene::default() });
    let r = anchor(&h, &n);
    let second = hex(&n.raws.lock().unwrap()[1]);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (1, "E_SEND_REFUSED".to_string(), second), "{}", r.err);
    assert_eq!(read_record(&h).expect("the record").len(), 1);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn of_two_sent_at_one_nonce_the_one_in_a_block_is_the_answer() {
    let h = home("one-included");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let _ = anchor(&h, &n);
    n.set(Scene { base: Some(ABOVE), ..Scene::default() });
    let _ = anchor(&h, &n);
    assert_eq!(read_record(&h).expect("the record").len(), 2, "the first priced out: signed again, both kept");
    n.set(Scene { receipt: Some("{\"blockNumber\":\"0x7\",\"status\":\"0x1\"}".into()), latest: 1, pending: 1, ..Scene::default() });
    let r = anchor(&h, &n);
    let first = hex(&n.raws.lock().unwrap()[0]);
    assert_eq!((r.code, r.text("tx")), (0, first));
    assert_eq!(n.broadcasts(), 2, "nothing new");
    let _ = std::fs::remove_dir_all(&h);
}

const ABOVE: &str = "0x12a05f200";

fn fee_cells(raw: &[u8]) -> (u64, u64, u64, u64) {
    let items = zikaron_anchor::rlp::decode_all(&raw[1..]).and_then(|x| x.list().map(<[_]>::to_vec)).expect("a type 2 transaction");
    let at = |i: usize| items[i].u64().expect("a number");
    (at(1), at(2), at(3), at(4))
}

#[test]
fn held_by_no_node_with_its_nonce_unused_the_same_bytes_go_out_again() {
    let h = home("unused");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let _ = anchor(&h, &n);
    n.set(Scene { base: Some("0x35a4e900"), latest: 0, pending: 5, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!(n.broadcasts(), 2, "{}", r.err);
    let raws = n.raws.lock().unwrap().clone();
    assert!(raws[0] == raws[1], "victim: one whose transaction did not make a block and who runs the command again: a second one at its nonce, which a node holding the first refuses as underpriced");
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_TX_NOT_YET".to_string(), hex(&raws[0])), "the same hash, waited on");
    let got = read_record(&h).expect("the record");
    assert_eq!(got.iter().map(|(nonce, _)| *nonce).collect::<Vec<_>>(), vec![0], "one row still");
    n.set(Scene { base: Some("0x77359400"), latest: 0, pending: 5, ..Scene::default() });
    let _ = anchor(&h, &n);
    assert!(n.raws.lock().unwrap()[2] == raws[0], "the price doubled and still within its cap: the same bytes");
    n.set(Scene { known: true, pending: 5, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_TX_NOT_YET".to_string(), hex(&raws[0])), "a node that already holds it and shows none pending: waited on, not refused: {}", r.err);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn one_whose_cap_the_chain_has_passed_is_signed_again_at_that_nonce_at_a_price_that_replaces_it() {
    for (form, scene) in [("price", Scene { base: Some(ABOVE), pending: 5, ..Scene::default() }), ("gas", Scene { gas: Some("0xd6d8"), pending: 5, ..Scene::default() })] {
        let h = home(&format!("priced-out-{form}"));
        let n = node();
        n.set(Scene { refuse: true, ..Scene::default() });
        let _ = anchor(&h, &n);
        let now = u64::from_str_radix(scene.base.unwrap_or("0x3b9aca00").trim_start_matches("0x"), 16).expect("a price");
        n.set(scene);
        let r = anchor(&h, &n);
        assert_eq!(n.broadcasts(), 2, "{form}: {}", r.err);
        let raws = n.raws.lock().unwrap().clone();
        let ((n0, tip0, cap0, gas0), (n1, tip1, cap1, gas1)) = (fee_cells(&raws[0]), fee_cells(&raws[1]));
        assert_eq!((n0, n1), (0, 0), "{form}: at the same nonce");
        assert!(tip1 * 10 >= tip0 * 11 && cap1 * 10 >= cap0 * 11, "{form}: each at least a tenth above; victim: one whose replacement a node refuses as underpriced: {tip0} {cap0} then {tip1} {cap1}");
        assert!(cap1 >= now && gas1 >= gas0, "{form}: and no lower than the price now: {cap1} against {now}");
        assert_eq!(form == "gas", gas1 > gas0, "{form}: {gas0} then {gas1}");
        assert_eq!(read_record(&h).expect("the record").iter().map(|(nonce, _)| *nonce).collect::<Vec<_>>(), vec![0, 0], "{form}: both kept, both asked about");
        let _ = std::fs::remove_dir_all(&h);
    }
}

#[test]
fn with_the_price_or_the_gas_unread_nothing_else_is_signed() {
    for (form, scene) in [("price", Scene { base: Some(UNREAD), pending: 5, ..Scene::default() }), ("gas", Scene { base: Some(ABOVE), gas: Some(UNREAD), pending: 5, ..Scene::default() })] {
        let h = home(&format!("unread-{form}"));
        let n = node();
        n.set(Scene { refuse: true, ..Scene::default() });
        let _ = anchor(&h, &n);
        n.set(scene);
        let r = anchor(&h, &n);
        let raws = n.raws.lock().unwrap().clone();
        assert!(raws.iter().all(|x| *x == raws[0]), "{form}: victim: one whose node left the price unsaid and who pays for a second transaction: {}", r.err);
        assert_eq!(read_record(&h).expect("the record").len(), 1, "{form}: one row");
        let _ = std::fs::remove_dir_all(&h);
    }
}

#[cfg(unix)]
#[allow(clippy::permissions_set_readonly_false)]
#[test]
fn a_hash_that_cannot_be_landed_sends_nothing() {
    let h = home("unlanded");
    let n = node();
    let at = record(&h);
    std::fs::create_dir_all(&at).expect("the record's folder");
    let mut p = std::fs::metadata(&at).expect("meta").permissions();
    p.set_readonly(true);
    std::fs::set_permissions(&at, p.clone()).expect("read-only");
    let r = anchor(&h, &n);
    p.set_readonly(false);
    std::fs::set_permissions(&at, p).expect("back");
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_UNREACHABLE".to_string(), String::new()), "{}", r.err);
    assert_eq!(n.broadcasts(), 0, "nothing broadcast");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_record_that_does_not_read_signs_nothing() {
    let n = node();
    for (form, name, bytes) in [("notJson", "0", &b"not json"[..]), ("notNumbered", "x", &b"{}"[..]), ("noTx", "0", &b"{\"nonce\":\"0x0\"}"[..]), ("nonceNotAQuantity", "0", &b"{\"nonce\":7,\"tx\":\"0x00\"}"[..])] {
        let h = home(form);
        let at = record(&h);
        std::fs::create_dir_all(&at).expect("the record's folder");
        std::fs::write(at.join(name), bytes).expect("a record that does not read");
        let r = anchor(&h, &n);
        assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_UNREACHABLE".to_string(), String::new()), "{form}: {}", r.err);
        assert!(r.text("detail").contains(&at.display().to_string()), "{form}: the record named: {}", r.text("detail"));
        assert_eq!(n.broadcasts(), 0, "{form}: nothing signed or sent");
        let _ = std::fs::remove_dir_all(&h);
    }
}

#[test]
fn a_machine_folder_that_does_not_read_signs_nothing() {
    let h = home("pointer");
    let n = node();
    let ptr = zikaron_os::machine::pointer_dir(&h).join(zikaron_os::machine::POINTER);
    std::fs::create_dir_all(ptr.parent().expect("a parent")).expect("the pointer's folder");
    std::fs::write(&ptr, "../not a path inside\n").expect("a pointer that does not read");
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("token"), r.text("tx")), (1, "E_NO_MACHINE".to_string(), "POINTER_SHAPE".to_string(), String::new()), "{}", r.err);
    assert_eq!(n.broadcasts(), 0, "nothing signed or sent");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_record_keeps_any_nonce() {
    let h = home("nonces");
    let at = h.join("record");
    zikaron_cli::sent::land(&at, &seal_of(&at), 0, &[1u8; 32], None).expect("landed");
    zikaron_cli::sent::land(&at, &seal_of(&at), u64::MAX, &[2u8; 32], None).expect("landed");
    assert_eq!(zikaron_cli::sent::read(&at, &seal_of(&at)).expect("read"), vec![(0, [1u8; 32]), (u64::MAX, [2u8; 32])]);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn the_record_is_sealed_to_the_sending_key() {
    let h = home("sealed");
    let at = h.join("record");
    let tx = [0xabu8; 32];
    zikaron_cli::sent::land(&at, &seal_of(&at), 7, &tx, None).expect("landed");
    let hex_tx = zikaron::hexfmt::encode(&tx);
    for e in std::fs::read_dir(&at).expect("the folder") {
        let bytes = std::fs::read(e.expect("an item").path()).expect("reads");
        assert!(!bytes.windows(hex_tx.len() - 2).any(|w| w == hex_tx[2..].as_bytes()), "no hash in the clear");
    }
    let other = zikaron_cli::sent::Seal::of(&[0x11u8; 32], &at);
    assert!(zikaron_cli::sent::read(&at, &other).is_err(), "another key reads nothing");
    let plain = h.join("plain");
    std::fs::create_dir_all(&plain).expect("a folder");
    std::fs::write(plain.join("0"), format!("{{\"nonce\":\"0x3\",\"tx\":\"{hex_tx}\"}}")).expect("written");
    assert_eq!(zikaron_cli::sent::read(&plain, &seal_of(&plain)).expect("read"), vec![(3, tx)], "a 0.1.x record still reads");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_reverted_inclusion_is_said_once_and_the_next_run_sends_afresh() {
    let h = home("reverted");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let _ = anchor(&h, &n);
    let first = hex(&n.raws.lock().unwrap()[0]);
    n.set(Scene { receipt: Some("{\"blockNumber\":\"0x7\",\"status\":\"0x0\"}".into()), latest: 1, pending: 1, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (1, "E_TX_STATUS".to_string(), first), "{}", r.err);
    assert_eq!(n.broadcasts(), 1, "nothing sent on the run that found it");
    assert!(read_record(&h).expect("the record").is_empty(), "marked void");
    n.set(Scene { latest: 1, pending: 1, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!(n.broadcasts(), 2, "sent afresh: {}", r.err);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_hidden_file_beside_the_record_is_not_a_record() {
    let h = home("hidden");
    let n = node();
    let at = record(&h);
    std::fs::create_dir_all(&at).expect("the record's folder");
    std::fs::write(at.join(".DS_Store"), b"\0\0\0\x01Bud1").expect("a hidden file");
    n.set(Scene { refuse: true, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!(n.broadcasts(), 1, "signed and sent: {}", r.err);
    assert_eq!(zikaron_cli::sent::read(&at, &seal_of(&at)).expect("the record reads").len(), 1);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_home_handed_through_the_systems_variable_keeps_its_record_apart() {
    let h = home("apart");
    let fresh = h.join("not-there-yet");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let r = anchor(&fresh, &n);
    assert_eq!(n.broadcasts(), 1, "signed and sent: {}", r.err);
    assert_eq!(read_record(&fresh).expect("the record reads").len(), 1, "recorded under the home it was handed");
    let other = home("apart-other");
    assert!(!record(&other).exists(), "nothing under another home");
    let r = anchor(&other, &n);
    assert_eq!(n.broadcasts(), 2, "the other home starts from nothing and sends: {}", r.err);
    assert_eq!(n.asked("eth_getTransactionByHash"), 0, "and asks about nothing it did not send");
    let _ = std::fs::remove_dir_all(&h);
    let _ = std::fs::remove_dir_all(&other);
}

#[cfg(unix)]
#[allow(clippy::permissions_set_readonly_false)]
#[test]
fn a_home_that_cannot_be_written_sends_nothing() {
    let h = home("unwritable");
    let n = node();
    let mut p = std::fs::metadata(&h).expect("meta").permissions();
    p.set_readonly(true);
    std::fs::set_permissions(&h, p.clone()).expect("read-only");
    let r = anchor(&h, &n);
    p.set_readonly(false);
    std::fs::set_permissions(&h, p).expect("back");
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_UNREACHABLE".to_string(), String::new()), "{}", r.err);
    assert_eq!(n.broadcasts(), 0, "nothing broadcast");
    let _ = std::fs::remove_dir_all(&h);
}

#[cfg(unix)]
#[test]
fn no_home_sends_nothing() {
    let n = node();
    for (form, r) in [
        ("unset", anchor_where(&n, |c| {
            c.env_remove(zikaron_os::HOME_VAR);
        })),
        ("empty", anchor_where(&n, |c| {
            c.env(zikaron_os::HOME_VAR, "");
        })),
    ] {
        assert_eq!((r.code, r.text("reason"), r.text("token"), r.text("tx")), (1, "E_NO_MACHINE".to_string(), "NO_HOME".to_string(), String::new()), "{form}: {}", r.err);
    }
    assert_eq!(n.broadcasts(), 0, "nothing broadcast");
}

fn entries(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p.clone());
            }
            out.push(p);
        }
    }
    out
}

fn record_in(folder: &Path) -> Result<Vec<(u64, [u8; 32])>, String> {
    let key = zikaron::hexfmt::scalar32(KEY).expect("a key");
    let from = zikaron::cryptox::address_of_privkey(&key).expect("an address");
    let (machine, _) = zikaron_os::machine::of(folder).expect("the machine folder");
    let registry = zikaron::hexfmt::decode("0x5fbdb2315678afecb367f032d93f642f64180aa3").and_then(|b| <[u8; 20]>::try_from(b.as_slice()).ok()).expect("a registry");
    let (to, data) = zikaron_anchor::send::target(zikaron_anchor::send::Form::Registry, Some(registry), &[HASH], None, from).expect("the calldata");
    let at = zikaron_cli::sent::place(&machine, 31337, &from, &to, &data);
    zikaron_cli::sent::read(&at, &seal_of(&at))
}

#[test]
fn a_data_folder_named_holds_what_is_sent_and_the_home_is_left_alone() {
    let h = home("data-home");
    let d = home("data-named").join("not-there-yet");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let r = anchor_where(&n, |c| {
        c.env(zikaron_os::HOME_VAR, &h).env(zikaron_os::DATA_VAR, &d);
    });
    assert_eq!((r.code, r.text("reason")), (1, "E_SEND_REFUSED".to_string()), "{}", r.err);
    assert_eq!(n.broadcasts(), 1, "sent");
    assert_eq!(record_in(&d).expect("the record in the named folder").len(), 1, "landed in the named folder, made where it was not");
    assert_eq!(entries(&h), Vec::<PathBuf>::new(), "the system's place for this home: not a byte");
    let _ = std::fs::remove_dir_all(&h);
    let _ = std::fs::remove_dir_all(d.parent().expect("a parent"));
}

#[test]
fn a_data_folder_not_named_in_full_is_refused_by_name_and_nothing_is_written() {
    let h = home("data-rel-home");
    let cwd = home("data-rel-cwd");
    let n = node();
    for rel in ["data", "./data", "../data"] {
        let r = anchor_where(&n, |c| {
            c.current_dir(&cwd).env(zikaron_os::HOME_VAR, &h).env(zikaron_os::DATA_VAR, rel);
        });
        assert_eq!(r.code, 2, "{rel}: misuse: {}", r.err);
        assert_eq!(r.err.lines().next().unwrap_or_default(), format!("E_ARGS {}", zikaron_os::DATA_VAR), "{rel}: the variable named");
        assert_eq!(entries(&cwd), Vec::<PathBuf>::new(), "{rel}: not joined to the current folder");
        assert_eq!(entries(&h), Vec::<PathBuf>::new(), "{rel}: not the system's place either");
    }
    assert_eq!(n.broadcasts(), 0, "nothing signed or sent");
    let _ = std::fs::remove_dir_all(&h);
    let _ = std::fs::remove_dir_all(&cwd);
}

#[cfg(not(windows))]
#[test]
fn a_data_folder_named_as_a_file_is_refused_where_it_is_read() {
    let h = home("data-file-home");
    let f = home("data-file").join("a-file");
    std::fs::write(&f, b"not a folder").expect("a file");
    let n = node();
    let r = anchor_where(&n, |c| {
        c.env(zikaron_os::HOME_VAR, &h).env(zikaron_os::DATA_VAR, &f);
    });
    assert_eq!((r.code, r.text("reason"), r.text("token"), r.text("tx")), (1, "E_NO_MACHINE".to_string(), "POINTER_UNREAD".to_string(), String::new()), "{}", r.err);
    assert_eq!(n.broadcasts(), 0, "nothing signed or sent");
    assert_eq!(std::fs::read(&f).expect("the file"), b"not a folder", "the file left as it was");
    assert_eq!(entries(&h), Vec::<PathBuf>::new(), "not the system's place instead");
    let _ = std::fs::remove_dir_all(&h);
    let _ = std::fs::remove_dir_all(f.parent().expect("a parent"));
}

#[cfg(unix)]
#[allow(clippy::permissions_set_readonly_false)]
#[test]
fn a_data_folder_without_write_permission_is_refused_where_it_is_written() {
    let h = home("data-ro-home");
    let d = home("data-ro");
    let n = node();
    let mut p = std::fs::metadata(&d).expect("meta").permissions();
    p.set_readonly(true);
    std::fs::set_permissions(&d, p.clone()).expect("read-only");
    let r = anchor_where(&n, |c| {
        c.env(zikaron_os::HOME_VAR, &h).env(zikaron_os::DATA_VAR, &d);
    });
    p.set_readonly(false);
    std::fs::set_permissions(&d, p).expect("back");
    assert_eq!((r.code, r.text("reason"), r.text("tx")), (4, "E_UNREACHABLE".to_string(), String::new()), "{}", r.err);
    assert_eq!(n.broadcasts(), 0, "nothing signed or sent");
    assert_eq!(entries(&d), Vec::<PathBuf>::new(), "nothing written there");
    assert_eq!(entries(&h), Vec::<PathBuf>::new(), "not the system's place instead");
    let _ = std::fs::remove_dir_all(&h);
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn no_home_with_a_data_folder_named_sends_and_keeps_its_record_there() {
    let d = home("data-no-home");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let r = anchor_where(&n, |c| {
        c.env_remove(zikaron_os::HOME_VAR).env(zikaron_os::DATA_VAR, &d);
    });
    assert_eq!((r.code, r.text("reason")), (1, "E_SEND_REFUSED".to_string()), "{}", r.err);
    assert_eq!(n.broadcasts(), 1, "sent: the home is not asked");
    assert_eq!(record_in(&d).expect("the record").len(), 1, "kept in the named folder");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_node_of_another_chain_is_refused_before_anything_is_signed() {
    let h = home("other-chain");
    let n = node();
    n.set(Scene { serves: Some(31338), ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("token")), (4, "E_UNREACHABLE".to_string(), "E_CHAIN_ID".to_string()), "{}", r.err);
    assert_eq!(r.text("detail"), "chain 31337 eth_chainId \"0x7a6a\"", "the chain given and the chain served");
    assert_eq!(r.text("tx"), "", "nothing signed: no hash");
    assert_eq!((n.broadcasts(), n.asked("eth_estimateGas"), n.asked("eth_getTransactionCount"), n.asked("eth_getLogs")), (0, 0, 0, 0), "nothing asked past the chain");
    assert!(!record(&h).exists(), "no record kept");
    n.set(Scene { serves: Some(31337), ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), n.broadcasts()), (4, "E_TX_NOT_YET".to_string(), 1), "{}", r.err);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn every_node_refusing_the_transaction_itself_is_a_named_refusal_and_one_that_takes_it_sends_it() {
    let h = home("two-refuse");
    let (a, b) = (node(), node());
    a.set(Scene { refuse: true, ..Scene::default() });
    b.set(Scene { refuse: true, ..Scene::default() });
    let two = |h: &Path| {
        let mut c = Command::new(BIN);
        c.args(["anchor", "--endpoint", &format!("31337={}", a.url), "--endpoint", &format!("31337={}", b.url), "--key", KEY, "--form", "registry", "--registry", "0x5fbdb2315678afecb367f032d93f642f64180aa3", "--hash", &zikaron::hexfmt::encode(&HASH), "--wait-secs", "0"]);
        c.env(zikaron_os::HOME_VAR, h);
        let o = c.output().expect("zikaron runs");
        Ran { code: o.status.code().unwrap_or(-1), out: zikaron::json::parse(&o.stdout).unwrap_or(zikaron::json::Value::Null), err: String::from_utf8_lossy(&o.stderr).to_string() }
    };
    let r = two(&h);
    assert_eq!((r.code, r.text("reason"), r.text("token")), (1, "E_SEND_REFUSED".to_string(), "BROADCAST_REFUSED".to_string()), "victim: one whose every node refused the transaction itself, told it is unknown: {}", r.err);
    assert_eq!(r.text("detail").matches("insufficient funds").count(), 2, "each node's own words: {}", r.text("detail"));
    assert!(!r.text("tx").is_empty() && read_record(&h).expect("the record").len() == 1, "the transaction named and its record kept");
    b.set(Scene::default());
    let r = two(&h);
    assert_ne!(r.text("reason"), "E_SEND_REFUSED", "one node took it: not a refusal: {}", r.err);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_record_with_no_bytes_kept_is_signed_again_as_before() {
    let h = home("no-bytes");
    let n = node();
    n.set(Scene { refuse: true, ..Scene::default() });
    let _ = anchor(&h, &n);
    let sent = read_record(&h).expect("the record");
    let at = record(&h);
    std::fs::remove_dir_all(&at).expect("the record taken away");
    zikaron_cli::sent::land(&at, &seal_of(&at), sent[0].0, &sent[0].1, None).expect("as an earlier version wrote it");
    n.set(Scene { base: Some("0x35a4e900"), pending: 5, ..Scene::default() });
    let r = anchor(&h, &n);
    let raws = n.raws.lock().unwrap().clone();
    assert!(raws.len() == 2 && raws[0] != raws[1], "{}", r.err);
    assert_eq!(read_record(&h).expect("the record").iter().map(|(nonce, _)| *nonce).collect::<Vec<_>>(), vec![0, 0], "both at nonce zero, both kept");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_first_send_a_node_says_it_already_holds_is_not_taken_on_its_word() {
    let h = home("known-first");
    let n = node();
    n.set(Scene { known: true, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), n.broadcasts()), (4, "E_UNREACHABLE".to_string(), 1), "victim: one told a transaction just signed is out when no node shows it: {}", r.err);
    assert_eq!(read_record(&h).expect("the record").len(), 1, "kept, to be asked about by its hash");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_rerun_behind_an_empty_nonce_is_refused_by_name_and_sends_nothing() {
    let h = home("nonce-gap");
    let n = node();
    n.set(Scene { refuse: true, latest: 6, pending: 6, ..Scene::default() });
    let _ = anchor(&h, &n);
    let kept = read_record(&h).expect("the record");
    assert_eq!((kept.len(), kept[0].0, n.broadcasts()), (1, 6, 1));
    n.set(Scene { latest: 5, pending: 5, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.code, r.text("reason"), r.text("detail")), (1, "E_NONCE_GAP".to_string(), "nextNonce=5 nonce=6".to_string()), "victim: one told to wait for a block this transaction can never get into: {}", r.err);
    assert!(r.err.contains("发送任意一笔交易") || r.err.contains("Send any transaction"), "and how to go on: {}", r.err);
    assert_eq!((n.broadcasts(), read_record(&h).expect("the record")), (1, kept), "nothing handed over, the record as it was");
    n.set(Scene { latest: 6, pending: 6, ..Scene::default() });
    let r = anchor(&h, &n);
    assert_eq!((r.text("reason"), n.broadcasts()), ("E_TX_NOT_YET".to_string(), 2), "no gap: the same bytes again");
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn with_two_nodes_a_nonce_one_alone_counts_is_not_passed_over() {
    for (one, other, want) in [(6, 5, 5), (6, 6, 6)] {
        let h = home("nonce-alone");
        let (a, b) = (node(), node());
        a.set(Scene { serves: Some(31337), latest: 5, pending: one, ..Scene::default() });
        b.set(Scene { serves: Some(31337), latest: 5, pending: other, ..Scene::default() });
        let r = anchor_where(&a, |c| {
            c.env(zikaron_os::HOME_VAR, &h).args(["--endpoint", &format!("31337={}", b.url)]);
        });
        assert_eq!(r.text("reason"), "E_TX_NOT_YET", "{}", r.err);
        assert_eq!(read_record(&h).expect("the record")[0].0, want, "pending {one} at one, {other} at the other");
        let _ = std::fs::remove_dir_all(&h);
    }
}
