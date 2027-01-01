mod common;
#[path = "../../../crates/app/tests/support/without_test_items.rs"]
mod left_out;

use common::*;

const PASSWORD: &str = "a backup password 9";

fn roster() -> std::collections::BTreeSet<String> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = std::collections::BTreeSet::new();
    for file in ["lib.rs", "own.rs"] {
        let text = std::fs::read_to_string(src.join(file)).expect("a source file");
        let text = left_out::without_test_items(&text);
        for part in text.split("#[uniffi::export]").skip(1) {
            let one = !part.trim_start().starts_with("impl");
            let part = part.split("\n}\n").next().unwrap_or_default();
            let names = part.lines().filter_map(|l| l.trim().strip_prefix("pub fn ")).filter_map(|l| l.split(['(', '<']).next()).map(str::to_string);
            out.extend(names.take(if one { 1 } else { usize::MAX }));
        }
    }
    out
}

#[test]
fn every_port_the_host_can_call_is_measured_and_only_one_hands_words_over() {
    use zikaron_mobile as m;
    let r = root("ports");
    let heard = std::sync::Arc::new(Heard::default());
    let e = start(&r, &heard);
    set_up(&e);
    let mut said: std::collections::BTreeMap<&str, Vec<String>> = std::collections::BTreeMap::new();
    let bytes = photo(5, 2_000);
    let content = sha(&bytes);
    let id = e.keep_open("dusk.jpg".into(), "file".into(), false, bytes.len() as u64).expect("an item");
    let room = e.room("pick".into()).expect("a room");
    let at = std::path::Path::new(&room).join("dusk.jpg").display().to_string();
    std::fs::write(&at, &bytes).expect("copied in");
    e.keep(id, at.clone()).expect("kept");
    settle(&e);
    act(&e, &format!(r#"{{"do":"RevealWords","pin":"{PIN}"}}"#));
    settle(&e);
    act(&e, &format!(r#"{{"do":"ExportBackup","pin":"{PIN}","password":"{PASSWORD}","again":"{PASSWORD}","dir":"{}"}}"#, e.room("out".into()).expect("a room")));
    act(&e, r#"{"do":"SetProxy","choice":"socks5://lin:pr0xy-pass@127.0.0.1:9"}"#);
    settle(&e);
    let words = e.shown_words().expect("the words");
    assert_eq!(words.len(), 12);
    let watch = r.join("watch/watch.json").display().to_string();
    let key = vec![7u8; 32];
    macro_rules! tell {
        ($($name:ident => $got:expr),+ $(,)?) => { $( let got = $got; said.entry(stringify!($name)).or_default().push(format!("{got:?}")); )+ };
    }
    let s = String::new;
    let first = e.running().is_ok();
    assert!(first);
    tell! {
        start => m::Engine::start(r.display().to_string(), Some("zh".into()), now_ms(), std::sync::Arc::new(Heard::default())).map(|_| ()),
        running => e.running(),
        turn => e.turn(now_ms()),
        touch => e.touch(now_ms()),
        act => e.act(format!(r#"{{"do":"NoSuch","pin":"{PIN}"}}"#)),
        check_pin => e.check_pin(WRONG.into()),
        gate_card => e.gate_card(false, false),
        aside_plan => e.aside_plan(),
        backup_waiting => e.backup_waiting(),
        backup_stored => e.backup_stored(true),
        key_waiting => e.key_waiting(),
        key_stored => e.key_stored(true),
        word => (e.word("en".into(), "Nothing".into()), m::word("en".into(), "Nothing".into())),
        word_misses => e.word_misses(),
        room => e.room("share".into()),
        done => e.done(room.clone()),
        open_url => e.open_url("https://a.example/x".into()),
        scan => (e.scan(words.join(" "), s()), e.scan(PIN.into(), "address".into()), e.scan(format!("0x{}", "ab".repeat(32)), s())),
        read_code => e.read_code(words.join(" ")),
        check_code => e.check_code(),
        code_of => e.code_of("0x00".into()),
        compare => e.compare(at.clone()),
        compare_side => e.compare_side(at.clone(), true),
        let_go => e.let_go("code".into()),
        set_notes => e.set_notes("0x00".into(), "a".into(), "b".into()),
        renew => e.renew("0x00".into()),
        what_is => e.what_is(at.clone()),
        keep_open => e.keep_open("b.jpg".into(), "file".into(), false, 3),
        keep_part => e.keep_part(id, 5),
        keep => e.keep(id, at.clone()),
        keep_fail => e.keep_fail(id, "read".into(), "x".into()),
        keep_again => e.keep_again(id),
        keep_drop => e.keep_drop(vec![id + 1]),
        keep_end => e.keep_end(),
        original => e.original(content.clone(), 1 << 20).map(|b| b.len()),
        original_out => e.original_out(content.clone(), e.room("out".into()).expect("a room")),
        address_cell => (e.address_cell(words.join(" ")), e.address_cell(PIN.into())),
        deleting => identities(&e).iter().map(|x| e.deleting(text(x, "id").into())).collect::<Vec<_>>(),
        node_refused => e.node_refused(1, "http://u:n0de-pass@127.0.0.1:9".into()),
        mirror_room => e.mirror_room(),
        hand_out => e.hand_out(),
        hand_stored => e.hand_stored("untouched".into()),
        hand_take => e.hand_take(at.clone()),
        installed => e.installed(4, "x".into()),
        watch => (e.watch(watch.clone(), Some(key.clone())), e.turn(now_ms())),
        watch_kind => e.watch_kind(true),
        watch_round => m::own::watch_round(watch.clone(), key.clone(), now_ms()).map(|n| n.len()),
        watch_posted => m::own::watch_posted(watch.clone(), key.clone(), vec!["x".into()]),
        version => m::version(),
        third_party => m::third_party().len(),
        third_party_parts => m::own::third_party_parts().len(),
        own_licences => m::own::own_licences().len(),
        word_keys => m::word_keys().len(),
        qr_modules => m::qr_modules("a".into()).len(),
        size_said => m::own::size_said(1024),
        file_hash => m::own::file_hash(watch.clone()).is_some(),
        qr_trouble => m::own::qr_trouble("a".into()),
        pin_trouble => m::pin_trouble(PIN.into()),
        strangers => m::strangers(words.clone()),
        wrong_cells => m::own::wrong_cells(words.clone()),
        pages => m::pages(),
        set_zone_file => m::set_zone_file(vec![1]),
        set_zone_rule => m::set_zone_rule("no such rule".into()),
        set_zone_years => m::set_zone_years(Vec::new()),
        set_proxy => m::set_proxy(s(), 0, Vec::new(), None),
        chain_blank => m::own::chain_blank(),
        chain_presets => m::own::chain_presets().len(),
        chain_typed => m::own::chain_typed(m::own::chain_blank(), 1, "10".into()),
        reroot_chain_trouble => m::own::reroot_chain_trouble("x".into()),
        proxy_check => m::own::proxy_check("SOCKS5".into(), vec!["a b".into(), "x".into(), s(), "pr0xy-pass".into()]).cells,
        proxy_split => m::own::proxy_split("HTTP".into(), "nothing whole".into()).is_none(),
        mirror_root => m::own::mirror_root(b"{}".to_vec()),
    }
    let pages: Vec<String> = m::pages().iter().map(|p| e.snapshot(p.clone(), String::new()).unwrap_or_else(|x| x.to_string())).collect();
    said.insert("snapshot", pages);
    settle(&e);
    let fresh = act(&e, &format!(r#"{{"do":"ChangePin","old":"{WRONG}","pin":"{PIN}","again":"{PIN}"}}"#));
    said.entry("act").or_default().push(format!("{fresh:?}"));
    settle(&e);
    said.entry("turn").or_default().push(heard_all(&heard));
    said.insert("quit", vec![format!("{:?}", e.quit())]);
    let mut measured: std::collections::BTreeSet<String> = said.keys().map(|k| k.to_string()).collect();
    measured.insert("shown_words".to_string());
    assert_eq!(measured, roster(), "victim: whoever uses a port nobody looked at, which hands a secret to the screen's data");
    for (name, all) in &said {
        for x in all {
            for held in [PIN, WRONG, PASSWORD, "pr0xy-pass", "n0de-pass", &words[..3].join(" "), &words[..3].join("\", \"")] {
                assert!(!x.contains(held), "{name} hands out {held}: {x}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&r);
}

fn heard_all(h: &Heard) -> String {
    h.turned.lock().unwrap().join("\n")
}
