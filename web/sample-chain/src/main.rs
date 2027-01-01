#[path = "../../zikaron-web/tests/common/mod.rs"]
mod common;

use common::ground::{Ground, Say};
use common::{Page, NOW};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use zikaron::cryptox::address_of_privkey;
use zikaron::hexfmt::{decode, encode};
use zikaron::json::Value;
use zikaron_ledger::face::Consent;
use zikaron_ledger::{book, grantfile};
use zikaron_webread::Came;

fn consent(root: &str, key: &[u8; 32], role: &str) -> String {
    let address = address_of_privkey(key).expect("a key");
    let sig = zikaron_face::consent::sign(key, root, &encode(&address), role).expect("signed");
    let root = decode(root).and_then(|b| b.try_into().ok()).expect("a root");
    Consent { root, address, role: role.into(), sig }.text()
}

struct Granted {
    key: [u8; 32],
    hop: Vec<u8>,
}

fn grant(g: &Ground, until: u64) -> (Granted, Vec<u8>, String) {
    let mut p = Page::fresh();
    let words = p.made();
    let mut who = p.whose();
    let shelf = zikaron_web::Shelf::new(p.kept.clone(), common::random);
    let s = |x: &str| Value::Str(x.into());
    let body = Value::Obj(vec![
        ("grantee".into(), s(&format!("0x{}", "44".repeat(20)))),
        ("revocation".into(), Value::Obj(vec![("at".into(), s(&zikaron_web::deploy::ROWS[0].revocations.to_ascii_lowercase())), ("chain".into(), Value::Int(1))])),
        ("terms".into(), s(&format!("0x{}", "71".repeat(32)))),
        ("window".into(), Value::Obj(vec![("from".into(), Value::Int(NOW - 1_000_000)), ("to".into(), Value::Int(until))])),
        ("work".into(), s(&format!("0x{}", "72".repeat(32)))),
    ]);
    let id = who.write(&shelf, "grant", body, NOW).expect("a grant");
    let hop = who.items.iter().find(|b| encode(&book::entry_id(b)) == id).expect("it").clone();
    let code = zikaron_kit::v2::doc::badge_encode(&[hop.clone()]).expect("a code");
    let said = String::from_utf8(code.clone().into_bytes()).expect("text");
    let parts = grantfile::Parts { hops: vec![hop.clone()], ledger: who.items.clone(), root: Some(who.id.clone()), code, ..Default::default() };
    let file = grantfile::lay(parts).unwrap_or_else(|e| panic!("{e:?}")).0;
    let e = zikaron_vault::words::entropy_of(&words.join(" ")).expect("words");
    let key = zikaron_vault::words::derive(&e, &zikaron_vault::family::path(zikaron_vault::roles::Role::Author)).expect("a key");
    g.anchors(&key, &who.items[0], false);
    g.anchors(&key, &hop, false);
    (Granted { key, hop }, file, said)
}

fn main() {
    let mut grounds: BTreeMap<String, Ground> = BTreeMap::new();
    let mut granted: BTreeMap<String, Granted> = BTreeMap::new();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line");
        let v = zikaron::json::parse(line.as_bytes()).expect("JSON");
        let text = |k: &str| v.member(k).and_then(Value::as_str).unwrap_or_default();
        let int = |k: &str| v.member(k).and_then(Value::as_int).unwrap_or_default();
        let g = grounds.entry(text("on").to_string()).or_default();
        g.at(int("at"));
        let mut said = "null".to_string();
        match text("do") {
            "ask" => {
                said = match g.came(int("node") as usize, text("method"), v.member("params").unwrap_or(&Value::Null), int("id")) {
                    Came::Answer { body, .. } => String::from_utf8(body).expect("text"),
                    _ => "null".into(),
                }
            }
            "fund" => g.fund(text("who"), text("wei").parse().expect("an amount")),
            "mines" => g.mines(int("how") == 1),
            "reverts" => g.reverts(int("how") == 1),
            "refuses" => match int("how") {
                1 => g.bend(|a| (a.method == "eth_sendRawTransaction").then(|| Say::Err(-32000, "transaction underpriced".into()))),
                _ => g.straight(),
            },
            "silent" => match int("how") {
                1 => g.bend(|_| Some(Say::Cut)),
                _ => g.straight(),
            },
            "consent" => said = format!("\"{}\"", consent(text("root"), &[int("key") as u8; 32], text("role"))),
            "split" => match int("how") {
                1 => g.bend(|a| (a.node == 1 && a.method == "eth_getLogs").then(|| Say::Ok("[]".into())).or((a.node > 1).then_some(Say::Cut))),
                _ => g.straight(),
            },
            "alone" => match int("how") {
                1 => g.bend(|a| (a.node > 0).then_some(Say::Cut)),
                _ => g.straight(),
            },
            "grant" => {
                let (kept, file, code) = grant(g, int("until"));
                granted.insert(text("on").to_string(), kept);
                said = format!(r#"{{"file":"{}","code":"{code}"}}"#, encode(&file));
            }
            "revoke" => {
                let k = &granted[text("on")];
                g.revokes(&k.key, b"a withdrawal", &book::entry_id(&k.hop));
            }
            "sent" => said = g.raws().len().to_string(),
            other => panic!("no such thing: {other}"),
        }
        writeln!(out, "{said}").and_then(|()| out.flush()).expect("a line out");
    }
}
