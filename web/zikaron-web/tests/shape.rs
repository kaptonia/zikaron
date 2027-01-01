mod common;

use common::*;
use zikaron::json::Value;
use zikaron_webread::wire::W;

const SHAPE: &[u8] = include_bytes!("fixtures/core-shape.json");

fn shape() -> W {
    zikaron_webread::wire::parse(SHAPE).expect("the shape reads")
}

fn members(w: &W) -> Vec<(String, W)> {
    let Some(Value::Obj(m)) = zikaron_webread::wire::to_core(w) else { return Vec::new() };
    m.into_iter().map(|(k, _)| (k.clone(), w.member(&k).expect("a member").clone())).collect()
}

fn fits(v: &Value, ty: &str, types: &W) -> bool {
    if let Some(t) = ty.strip_suffix('?') {
        return *v == Value::Null || fits(v, t, types);
    }
    if let Some(t) = ty.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
        return v.as_arr().is_some_and(|a| a.iter().all(|x| fits(x, t, types)));
    }
    if let Some(words) = ty.strip_prefix('=') {
        return v.as_str().is_some_and(|s| words.split('|').any(|w| w == s));
    }
    if let Some(t) = ty.strip_prefix('@') {
        let of = types.member(t).unwrap_or_else(|| panic!("type {t}"));
        let Value::Obj(have) = v else { return false };
        let want: Vec<(String, String)> = members(of).into_iter().map(|(k, t)| (k, t.as_str().expect("a type").to_string())).chain(added(ty)).collect();
        return have.len() == want.len() && want.iter().all(|(k, t)| v.member(k).is_some_and(|x| fits(x, t, types)));
    }
    match ty {
        "bytes" => v.as_arr().is_some(),
        "int" | "secs" => v.as_int().is_some(),
        "bool" => matches!(v, Value::Bool(_)),
        "address" => v.as_str().is_some_and(|s| s.len() == 42 && s.starts_with("0x")),
        "string" | "secret" | "hex" | "hash" => v.as_str().is_some(),
        other => panic!("type {other}"),
    }
}

const ADDED_WAYS: [(&str, &str); 15] = [
    ("link-form", "link-done"),
    ("link-send", "link-done"),
    ("link-send", "fund"),
    ("link-send", "record-go"),
    ("link-go", "link-send"),
    ("link-go", "import-check"),
    ("link-go", "record-go"),
    ("record-send", "fund"),
    ("record-send", "link-go"),
    ("record-go", "record-send"),
    ("record-go", "import-check"),
    ("record-go", "link-go"),
    ("record-kit", "record-go"),
    ("record-kit", "link-go"),
    ("verify", "verify-grant"),
];

const ADDED_FIELDS: [(&str, &str, &str); 2] = [("home", "desktop", "int"), ("@checked", "withdrawn", "bool")];

fn added(to: &str) -> impl Iterator<Item = (String, String)> + '_ {
    ADDED_FIELDS.iter().filter(move |(p, ..)| *p == to).map(|(_, k, t)| (k.to_string(), t.to_string()))
}

fn check(p: &Page, seen: &mut std::collections::BTreeSet<String>) {
    let s = shape();
    let (types, pages) = (s.member("types").expect("types"), s.member("pages").expect("pages"));
    for (name, def) in members(pages) {
        let Some(page) = p.web.page(&name) else { continue };
        let Value::Obj(m) = &page else { panic!("{name}") };
        let state = page.member("state").and_then(Value::as_str);
        let own = match state {
            None => name == "zk",
            Some(s) => {
                let sub = if s == name { Some("") } else { s.strip_prefix(&format!("{name}.")) };
                match sub {
                    Some(sub) => {
                        let states: Vec<&str> = def.member("states").and_then(W::as_arr).expect("states").iter().filter_map(W::as_str).collect();
                        assert!(states.contains(&sub), "{name} has no state {sub:?}");
                        seen.insert(s.to_string());
                        true
                    }
                    None => {
                        let to: Vec<&str> = def.member("to").and_then(W::as_arr).map(|a| a.iter().filter_map(W::as_str).collect()).unwrap_or_default();
                        let gate = ["unlock", "start", "home"];
                        assert!(to.contains(&s) || gate.contains(&s) || ADDED_WAYS.contains(&(name.as_str(), s)), "{name} points at {s}, which its shape does not name");
                        false
                    }
                }
            }
        };
        if !own {
            continue;
        }
        let mut fields: Vec<(String, String)> = def.member("fields").map(members).unwrap_or_default().into_iter().map(|(k, t)| (k, t.as_str().expect("a type").to_string())).collect();
        fields.extend(added(&name));
        for (k, ty) in &fields {
            let v = page.member(k).unwrap_or_else(|| panic!("{name} ({state:?}) lacks {k}"));
            assert!(fits(v, ty, types), "{name}.{k}: {v:?} is no {ty}");
        }
        for (k, v) in m.iter().filter(|(k, _)| k != "state") {
            if k == "fault" {
                assert!(fits(v, "@fault", types), "{v:?}");
                continue;
            }
            assert!(fields.iter().any(|(f, _)| f == k), "{name} says {k}, which its shape does not name");
        }
    }
}

#[test]
fn every_page_of_these_screens_is_of_the_shape_the_screens_were_drawn_for() {
    let _one = fast();
    let mut seen = std::collections::BTreeSet::new();
    let mut p = Page::fresh();
    let mut walk = |p: &mut Page, act: &mut dyn FnMut(&mut Page)| {
        act(p);
        check(p, &mut seen);
    };
    for s in ["start", "import", "import-words", "import-file", "about", "settings", "new-pin", "home", "backup", "link", "record-kit"] {
        walk(&mut p, &mut |p| {
            p.open(s);
        });
    }
    walk(&mut p, &mut |p| {
        p.open("new-pin");
    });
    for pin in ["x", "11111111"] {
        walk(&mut p, &mut |p| p.act("pin-first", &format!(r#"{{"pin":"{pin}"}}"#)));
    }
    walk(&mut p, &mut |p| p.act("pin-first", &format!(r#"{{"pin":"{PIN}"}}"#)));
    walk(&mut p, &mut |p| p.act("SetPin", r#"{"pin":"y"}"#));
    walk(&mut p, &mut |p| assert!(p.step("SetPin", &format!(r#"{{"pin":"{PIN}"}}"#))));
    walk(&mut p, &mut |p| p.settle());
    walk(&mut p, &mut |p| {
        p.open("new-words");
    });
    walk(&mut p, &mut |p| p.act("RevealWords", "{}"));
    let words = p.words("new-words");
    walk(&mut p, &mut |p| p.confirm(&vec![String::new(); 12]));
    walk(&mut p, &mut |p| p.confirm(&words));
    walk(&mut p, &mut |p| {
        p.open("new-ledger");
    });
    p.stores = false;
    walk(&mut p, &mut |p| p.act("Genesis", "{}"));
    p.stores = true;
    walk(&mut p, &mut |p| assert!(p.step("Genesis", "{}")));
    walk(&mut p, &mut |p| p.settle());
    for s in ["new-done", "home", "backup", "backup-words", "backup-file", "settings", "site-share"] {
        walk(&mut p, &mut |p| {
            p.open(s);
        });
    }
    p.open("backup-words");
    walk(&mut p, &mut |p| p.act("RevealWords", r#"{"pin":"y"}"#));
    walk(&mut p, &mut |p| assert!(p.step("RevealWords", &format!(r#"{{"pin":"{PIN}"}}"#))));
    walk(&mut p, &mut |p| p.settle());
    p.open("backup-file");
    let ask = |pin: &str, a: &str, b: &str| format!(r#"{{"pin":"{pin}","password":"{a}","again":"{b}"}}"#);
    for args in [ask(PIN, "x", "x"), ask(PIN, PASSWORD, "x"), ask("y", PASSWORD, PASSWORD), ask(PIN, PASSWORD, PASSWORD)] {
        walk(&mut p, &mut |p| assert!(p.step("ExportBackup", &args)));
        walk(&mut p, &mut |p| p.settle());
    }
    p.takes = false;
    p.open("backup-file");
    walk(&mut p, &mut |p| p.act("ExportBackup", &ask(PIN, PASSWORD, PASSWORD)));
    p.takes = true;
    p.open("home");
    walk(&mut p, &mut |p| assert!(p.step("refresh", "{}")));
    walk(&mut p, &mut |p| p.settle());
    p.open("settings");
    walk(&mut p, &mut |p| p.act("Lock", "{}"));
    walk(&mut p, &mut |p| {
        p.open("unlock");
    });
    walk(&mut p, &mut |p| assert!(p.step("Unlock", r#"{"pin":"y"}"#)));
    for _ in 0..4 {
        walk(&mut p, &mut |p| p.settle());
        walk(&mut p, &mut |p| assert!(p.step("Unlock", r#"{"pin":"y"}"#)));
    }
    walk(&mut p, &mut |p| p.settle());
    assert_eq!(p.state("unlock"), "unlock.dead");
    for part in ["new-pin.shape", "new-pin.simple", "new-pin.again", "new-pin.differ", "new-pin.busy", "new-words.covered", "new-words", "new-check.wrong", "new-ledger.store-fail", "new-ledger.busy", "new-done", "home", "home.syncing", "backup-words.ask", "backup-words.wrong", "backup-words.busy", "backup-words", "backup-file.short", "backup-file.differ", "backup-file.bad-pin", "backup-file.busy", "backup-file.saved", "backup-file.blocked", "unlock.wrong", "unlock.busy", "unlock.dead"] {
        assert!(seen.contains(part), "{part} was walked: {seen:?}");
    }
}

#[test]
fn every_page_of_linking_and_of_the_face_is_of_that_shape_too() {
    use common::ground::{Say, ETH};
    let _one = fast();
    let mut seen = std::collections::BTreeSet::new();
    let mut p = Page::on(Default::default());
    p.start("null", true);
    let chain = p.on_chain();
    fn each(p: &mut Page, seen: &mut std::collections::BTreeSet<String>) {
        for _ in 0..100_000 {
            check(p, seen);
            let t = p.web.tick(p.now_ms);
            if p.beat(t) {
                return check(p, seen);
            }
        }
    }
    let mut go = |p: &mut Page, name: &str, args: &str| {
        assert!(p.step(name, args), "{name} {:?}", p.here());
        each(p, &mut seen);
    };
    let screen = |s: &str| format!(r#"{{"screen":"{s}","args":{{}}}}"#);
    let pin = format!(r#"{{"pin":"{PIN}"}}"#);
    let made = format!(r#"{{"id":"0x01","salt":"0x{0}","secret":[{1}]}}"#, "07".repeat(32), vec!["1"; 32].join(","));
    let words = p.to_the_words();
    p.confirm(&words);
    go(&mut p, "Open", &screen("new-ledger"));
    go(&mut p, "Genesis", "{}");
    for (name, args) in [("Open", screen("quick").as_str()), ("quick-on", "{}"), ("quick-refused", r#"{"why":"missed"}"#), ("quick-on", "{}"), ("quick-refused", r#"{"why":"no-seal"}"#), ("quick-skip", "{}")] {
        go(&mut p, name, args);
    }
    for (name, args) in [("Open", r#"{"screen":"quick","args":{"way":"settings"}}"#), ("quick-pin", r#"{"pin":"x"}"#), ("quick-pin", pin.as_str()), ("quick-on", "{}"), ("quick-made", made.as_str()), ("quick-skip", "{}"), ("Open", &screen("settings")), ("Lock", "{}"), ("Open", &screen("unlock"))] {
        go(&mut p, name, args);
    }
    for (name, args) in [("quick-open", "{}"), ("use-pin", "{}"), ("quick-open", "{}"), ("quick-refused", r#"{"why":"missed"}"#), ("quick-open", "{}"), ("quick-refused", r#"{"why":"no-seal"}"#), ("Unlock", pin.as_str())] {
        go(&mut p, name, args);
    }
    p.backed_up();
    chain.fund(&p.text("zk", "identity"), 1_000);
    go(&mut p, "Open", &screen("import-check"));
    go(&mut p, "Open", &screen("link"));
    go(&mut p, "Open", &screen("link-form"));
    go(&mut p, "read-consent", r#"{"text":"x"}"#);
    go(&mut p, "Open", &screen("link-account"));
    go(&mut p, "FaceAccount", r#"{"platform":"X","handle":"x"}"#);
    go(&mut p, "FaceAccount", r#"{"platform":"web","handle":"x"}"#);
    go(&mut p, "Open", &screen("home"));
    go(&mut p, "send-all", "{}");
    go(&mut p, "Open", &screen("link-send"));
    go(&mut p, "SendBatch", "{}");
    for (name, args) in [("Open", screen("fund").as_str()), ("ReadChain", "{}"), ("fund-wallet", "{}"), ("wallet-refused", r#"{"detail":"no"}"#), ("fund-wallet", "{}")] {
        go(&mut p, name, args);
    }
    chain.fund(&p.text("zk", "identity"), ETH);
    go(&mut p, "wallet-confirmed", &format!(r#"{{"hash":"0x{}"}}"#, "ab".repeat(32)));
    chain.bend(|_| Some(Say::Cut));
    go(&mut p, "Open", &screen("import-check"));
    go(&mut p, "Open", &screen("link"));
    go(&mut p, "Open", &screen("link-send"));
    chain.bend(|a| (a.method == "eth_sendRawTransaction").then(|| Say::Err(-32000, "transaction underpriced".into())));
    go(&mut p, "refresh", "{}");
    go(&mut p, "SendBatch", "{}");
    go(&mut p, "Open", &screen("link-go"));
    chain.straight();
    chain.forgets_the_pool();
    chain.reverts(true);
    go(&mut p, "SendBatch", "{}");
    chain.reverts(false);
    go(&mut p, "SendBatch", "{}");
    go(&mut p, "Open", &screen("link-done"));
    go(&mut p, "Open", &screen("link"));
    for part in [
        "quick", "quick.pin", "quick.wrong", "quick.checking", "quick.asking", "quick.missed", "quick.no-seal", "quick.done", "unlock", "unlock.pin", "unlock.asking", "unlock.missed", "unlock.gone", "import-check.reading", "import-check.ok", "import-check.unread", "link", "link.reading",
        "link-form", "link-form.not-consent", "link-account", "link-account.bad-platform", "link-send", "link-send.estimating", "link-send.no-estimate", "fund", "fund.checking", "fund.not-seen", "fund.asking", "fund.refused", "fund.sent", "fund.arrived", "link-go", "link-go.refused", "link-go.reverted", "link-done",
    ] {
        assert!(seen.contains(part), "{part} was walked: {seen:?}");
    }
}

#[test]
fn every_page_of_records_and_of_checking_is_of_that_shape_too() {
    use common::ground::{Say, ETH};
    let _one = fast();
    let mut seen = std::collections::BTreeSet::new();
    let mut p = Page::on(Default::default());
    p.start(r#"{"do":"record","accounts":[],"consents":[],"ref":"","back":"none"}"#, false);
    let chain = p.on_chain();
    p.made();
    p.backed_up();
    let id = p.text("zk", "identity");
    chain.fund(&id, ETH);
    fn go(p: &mut Page, seen: &mut std::collections::BTreeSet<String>, name: &str, args: &str) {
        assert!(p.step(name, args), "{name} {:?}", p.here());
        for _ in 0..100_000 {
            check(p, seen);
            let t = p.web.tick(p.now_ms);
            if p.beat(t) {
                return check(p, seen);
            }
        }
    }
    let screen = |s: &str| format!(r#"{{"screen":"{s}","args":{{}}}}"#);
    let give = |p: &mut Page, name: &str, bytes: &[u8]| format!(r#"{{"file":{}}}"#, p.web.file(name, bytes.to_vec()));
    let mut walk = |p: &mut Page, steps: &[(&str, &str)]| steps.iter().for_each(|(n, a)| go(p, &mut seen, n, a));
    walk(&mut p, &[("Open", &screen("record")), ("pick-file", r#"{"file":{"name":"x","size":999999999999}}"#)]);
    let f = give(&mut p, "a.png", b"a");
    walk(&mut p, &[("pick-file", &f), ("RecordWork", r#"{"label":"a"}"#), ("Open", &screen("home")), ("Open", &screen("record-kit"))]);
    chain.bend(|_| Some(Say::Cut));
    walk(&mut p, &[("Open", &screen("record-send"))]);
    chain.bend(|a| (a.method == "eth_sendRawTransaction").then(|| Say::Err(-32000, "transaction underpriced".into())));
    walk(&mut p, &[("refresh", "{}"), ("SendBatch", "{}"), ("Open", &screen("record-go"))]);
    chain.straight();
    chain.reverts(true);
    walk(&mut p, &[("SendBatch", "{}")]);
    chain.reverts(false);
    chain.bend(|_| Some(Say::Cut));
    walk(&mut p, &[("SendBatch", "{}")]);
    chain.straight();
    walk(&mut p, &[("refresh", "{}"), ("Open", &screen("record-kit"))]);
    chain.bend(|_| Some(Say::Cut));
    walk(&mut p, &[("ExportKit", "{}")]);
    chain.straight();
    walk(&mut p, &[("refresh", "{}"), ("save-with-original", "{}"), ("Open", &screen("home")), ("Open", &screen("settings")), ("Lock", "{}")]);
    let whole = p.given.last().expect("a kit").1.clone();
    p.unlock();
    p.open("home");
    let record = p.page("home").member("recent").and_then(Value::as_arr).and_then(|a| a[0].member("record").and_then(Value::as_str).map(str::to_string)).expect("one");
    walk(&mut p, &[("Open", &format!(r#"{{"screen":"record-kit","args":{{"record":"{record}"}}}}"#))]);
    let f = give(&mut p, "b.png", b"b");
    walk(&mut p, &[("pick-original", &f), ("Open", &screen("verify"))]);
    let (kit, picture) = (give(&mut p, "a.zkit", &whole), b"a picture");
    walk(&mut p, &[("pick-kit", &kit)]);
    let f = give(&mut p, "a.png", b"a");
    walk(&mut p, &[("pick-compare", &f), ("VerifyWork", "{}")]);
    let f = give(&mut p, "a.zkit", &whole[..whole.len() - 3]);
    walk(&mut p, &[("pick-kit", &f), ("VerifyWork", "{}")]);
    let f = give(&mut p, "a.png", picture);
    walk(&mut p, &[("pick-kit", &f), ("Open", &screen("verify-grant")), ("CheckPayload", r#"{"code":"x"}"#)]);
    let shelf = zikaron_web::Shelf::new(p.kept.clone(), random);
    let mut who = p.whose();
    let s = |x: String| Value::Str(x);
    let body = |from: u64, to: u64| Value::Obj(vec![("grantee".into(), s(format!("0x{}", "44".repeat(20)))), ("revocation".into(), Value::Obj(vec![("at".into(), s(zikaron_web::deploy::ROWS[0].revocations.to_ascii_lowercase())), ("chain".into(), Value::Int(1))])), ("terms".into(), s(format!("0x{}", "71".repeat(32)))), ("window".into(), Value::Obj(vec![("from".into(), Value::Int(from)), ("to".into(), Value::Int(to))])), ("work".into(), s(format!("0x{}", "72".repeat(32))))]);
    let mut codes = Vec::new();
    for (from, to) in [(1, 2), (1, NOW * 2)] {
        let id = who.write(&shelf, "grant", body(from, to), NOW).expect("a grant");
        let hop = who.items.iter().find(|b| zikaron::hexfmt::encode(&zikaron_ledger::book::entry_id(b)) == id).expect("it").clone();
        codes.push(format!(r#"{{"code":"{}"}}"#, zikaron_kit::v2::doc::badge_encode(&[hop]).expect("a code")));
    }
    walk(&mut p, &[("CheckPayload", &codes[0]), ("CheckPayload", &codes[1])]);
    chain.bend(|_| Some(Say::Cut));
    walk(&mut p, &[("CheckPayload", &codes[1])]);
    for part in [
        "record", "record.hashing", "record.ready", "record.unreadable", "record.busy", "record-send", "record-send.estimating", "record-send.no-estimate", "record-go", "record-go.refused", "record-go.reverted", "record-go.no-node", "record-kit", "record-kit.not-anchored", "record-kit.unread", "record-kit.checking",
        "record-kit.made", "record-kit.pick-original", "record-kit.mismatch", "verify", "verify.picked", "verify.checking", "verify.good", "verify.bad", "verify.not-record", "verify-grant", "verify-grant.checking", "verify-grant.expired", "verify-grant.undecided", "verify-grant.unread", "verify-grant.not-grant",
    ] {
        assert!(seen.contains(part), "{part} was walked: {seen:?}");
    }
}

#[test]
fn a_sites_request_leads_where_the_identity_stands() {
    let _one = fast();
    let entry = |body: &str| format!(r#"{{"do":"{body}","accounts":[],"consents":[],"ref":null,"back":"ok"}}"#);
    let mut p = Page::on(Default::default());
    p.start(&entry("identity"), false);
    assert_eq!(p.open("site-entry"), "start");
    p.made();
    assert_eq!(p.open("site-share"), "site-share");
    p.backed_up();
    assert_eq!(p.state("backup-file"), "site-share", "back to what the site asked for");
    assert!(p.step("EntryDone", "{}") && p.page("zk").member("task") == Some(&Value::Null));
    for bad in [r#"{"do":"link","accounts":["no colon"],"consents":[],"back":"ok"}"#, r#"{"do":"link","accounts":[],"consents":["zikaron-consent:x"],"back":"ok"}"#, r#"{"do":"other","back":"ok"}"#, r#"{"do":"identity","back":"maybe"}"#] {
        let mut p = Page::on(Default::default());
        p.start(bad, false);
        assert_eq!(p.open("site-entry"), "site-entry.bad-params", "{bad}");
    }
    let mut p = Page::on(Default::default());
    p.start(r#"{"do":"link","accounts":["web:a:b"],"consents":[],"ref":"7","back":"refused"}"#, false);
    assert_eq!(p.open("site-entry"), "site-entry.back-refused");
    p.act("entry-go", "{}");
    assert_eq!(p.state("site-entry"), "start");
    let t = p.page("zk").member("task").cloned().expect("a task");
    assert_eq!((t.member("do").and_then(Value::as_str), t.member("ref").and_then(Value::as_str)), (Some("link"), Some("7")));
}

#[test]
fn a_page_or_a_step_nobody_knows_moves_nothing() {
    let _one = fast();
    let mut p = Page::on(Default::default());
    assert!(!p.step("Open", r#"{"screen":"home"}"#), "before the site is told");
    p.start("null", false);
    assert!(p.web.page("nowhere").is_none());
    for (name, args) in [("Open", r#"{"screen":"nowhere"}"#), ("Open", "{}"), ("Open", "not json"), ("SetPin", "{}"), ("Unlock", r#"{"pin":7}"#), ("Genesis", "{}"), ("nothing", "{}")] {
        assert!(!p.step(name, args), "{name} {args}");
    }
    assert!(!p.step("Start", r#"{"site":{"chain":{"id":5,"name":"x","rpc":[]}}}"#), "a chain this product has no registry on");
}
