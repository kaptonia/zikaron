mod common;

use common::*;
use zikaron::json::Value;

fn page(h: &mut app::handset::Hand) -> Value {
    look(h, "settings", "{}");
    quiet(h);
    look(h, "settings", "{}")
}

fn chosen(v: &Value, path: &str) -> String {
    member(v, path).as_arr().expect("choices").iter().find(|x| on(x, "on")).map(|x| said(x, "name").to_string()).unwrap_or_default()
}

#[test]
fn each_setting_reads_back_as_it_was_set_after_the_app_was_closed() {
    let r = root("settings");
    let mut h = hand_with_a_ledger(&r);
    let n = node();
    point(&mut h, &[&n]);
    assert_eq!(chosen(&page(&mut h), "more.appearance"), "system", "victim: one shown a light look as chosen while the phone follows the system");
    let secret = "s0cks-pass";
    for a in [
        r#"{"do":"SetAppearance","appearance":"dark"}"#.to_string(),
        r#"{"do":"SetZone","zone":"utc"}"#.to_string(),
        r#"{"do":"SetAuditEvery","secs":3600}"#.to_string(),
        r#"{"do":"SetReviewEvery","secs":"7200"}"#.to_string(),
        r#"{"do":"SetCap","bytes":5000000000}"#.to_string(),
        r#"{"do":"SetLogAsks","n":300}"#.to_string(),
        r#"{"do":"SetHideLocalDeletions","on":true}"#.to_string(),
        r#"{"do":"SetUpdateCheck","on":false}"#.to_string(),
        format!(r#"{{"do":"SetProxy","choice":"{}"}}"#, app::handset::options::proxy_check("SOCKS5", &["10.0.0.9", "1080", "lin", secret].map(str::to_string)).0.expect("a whole address")),
    ] {
        let got = ask(&mut h, &a);
        assert!(ok(&got), "{a}: {got:?}");
        quiet(&mut h);
    }
    let (whole, _) = app::handset::options::proxy_check("SOCKS5", &["10.0.0.9", "1081", "lin", ""].map(str::to_string));
    let mut h = again(h, &r);
    let v = page(&mut h);
    assert_eq!((chosen(&v, "more.appearance").as_str(), chosen(&v, "more.zones").as_str()), ("dark", "utc"));
    assert_eq!((member(&v, "shown.auditEvery"), member(&v, "shown.reviewEvery")), (&Value::Int(3600), &Value::Int(7200)));
    assert_eq!((member(&v, "shown.data.cap"), member(&v, "shown.network.logAsks")), (&Value::Int(5_000_000_000), &Value::Int(300)));
    assert!(on(member(&v, "shown.data"), "hideLocal") && !on(member(&v, "shown.about.turns.0"), "on"));
    let proxy = member(&v, "more.network.proxy");
    assert_eq!((said(proxy, "mode"), said(proxy, "kind"), said(proxy, "host"), said(proxy, "port"), said(proxy, "user")), ("custom", "SOCKS5", "10.0.0.9", "1080", "lin"));
    assert!(on(proxy, "hasPass") && !format!("{v:?}").contains(secret), "victim: one whose proxy password goes to whoever reads the screen's data");
    assert!(ok(&ask(&mut h, r#"{"do":"SetProxy","choice":"socks5://lin@10.0.0.9:1080"}"#)));
    quiet(&mut h);
    assert!(on(member(&page(&mut h), "more.network.proxy"), "hasPass"), "victim: one whose proxy password is wiped by saving the page as it stood");
    assert!(whole.is_some());
    let bad = app::handset::options::proxy_check("HTTP", &["a b", "99999", "", "x"].map(str::to_string));
    assert!(bad.0.is_none() && bad.1[..3].iter().all(|x| !x.is_empty()), "{bad:?}");
    let split = app::handset::options::proxy_split("HTTP", "socks5://me:pw@h.example:1080").expect("a whole address");
    assert_eq!((split.0.as_str(), split.1[0].as_str(), split.1[1].as_str()), ("SOCKS5", "h.example", "1080"));

    n.closes(true);
    ask(&mut h, r#"{"do":"ReadChains"}"#);
    quiet(&mut h);
    let v = page(&mut h);
    let chain = member(&v, "more.network.chains.0");
    assert!(!said(chain, "nodes.0.why").is_empty() && !said(chain, "trouble.title").is_empty(), "each node says why it does not answer: {chain:?}");
    let details = format!("{:?}{:?}{:?}", member(&v, "more.data.details"), member(&v, "more.keys.details"), member(&v, "more.about.details"));
    assert!(!details.contains(&r.display().to_string()), "a phone names no folder of its own: {details}");
    let _ = std::fs::remove_dir_all(&r);
}
