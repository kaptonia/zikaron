use super::*;

pub fn on(v: &Value, key: &str) -> bool {
    matches!(v.member(key), Some(Value::Bool(true)))
}

pub fn heard(h: &Heard) -> String {
    h.turned.lock().unwrap().join("\n")
}

pub fn hush(h: &Heard) {
    h.turned.lock().unwrap().clear();
}

pub fn identities(e: &Engine) -> Vec<Value> {
    snap(e, "vault").member("identities").and_then(Value::as_arr).cloned().unwrap_or_default()
}

pub fn hand(r: &std::path::Path) -> app::handset::Hand {
    let start = app::handset::Start { root: r.display().to_string(), lang: Some(app::lang::Lang::En), now_ms: now_ms() };
    app::handset::boot(&start, Arc::new(|| {})).expect("boot")
}

pub fn ask(h: &mut app::handset::Hand, json: &str) -> Value {
    h.act(&parse(json.as_bytes()).expect("json"))
}

pub fn quiet(h: &mut app::handset::Hand) -> Vec<Value> {
    let mut all = Vec::new();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let t = h.turn(now_ms());
        all.extend(t.applied.iter().chain(&t.landed).cloned());
        if t.wake_ms.is_none_or(|w| w > 100) || std::time::Instant::now() > until {
            return all;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

pub fn hand_with_a_ledger(r: &std::path::Path) -> app::handset::Hand {
    let mut h = hand(r);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"SetPin","pin":"{PIN}","again":"{PIN}"}}"#))));
    quiet(&mut h);
    assert!(ok(&ask(&mut h, r#"{"do":"NewIdentity"}"#)));
    let (words, picks) = (h.shown_words(), h.shell.new_words.as_ref().expect("new words").picks);
    let answers: Vec<String> = picks.iter().map(|i| format!(r#"[{i},"{}"]"#, words[*i])).collect();
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"ConfirmIdentity","answers":[{}],"label":"t","network":"custom"}}"#, answers.join(",")))));
    quiet(&mut h);
    let began = ask(&mut h, r#"{"do":"Genesis","statement":"a ledger on a phone"}"#);
    assert_eq!(text(&began, "applied"), "Genesised", "{began:?}");
    quiet(&mut h);
    h
}

pub fn look(h: &mut app::handset::Hand, page: &str, look: &str) -> Value {
    h.snapshot(page, &parse(look.as_bytes()).expect("json")).unwrap_or_else(|e| panic!("{page}: {e}"))
}

pub fn record(h: &mut app::handset::Hand) -> Value {
    look(h, "record", "{}").member("shown").cloned().expect("shown")
}

pub fn items(v: &Value) -> Vec<Value> {
    v.member("items").and_then(Value::as_arr).cloned().expect("items")
}

pub fn bring(h: &mut app::handset::Hand, room: &str, from: &str, name: &str, bytes: &[u8]) -> u64 {
    let id = h.keep_open(name, from, false, bytes.len() as u64).expect("an item");
    let at = std::path::Path::new(&h.room(room).expect("a room")).join("in");
    std::fs::write(&at, bytes).expect("copied in");
    h.keep(id, &at.display().to_string()).expect("handed over");
    id
}

pub fn write(h: &mut app::handset::Hand, note: &str) -> Vec<Value> {
    let files: Vec<String> = items(&record(h)).iter().map(|i| format!("\"{}\"", text(i, "at"))).collect();
    let a = ask(h, &format!(r#"{{"do":"RecordWork","note":"{note}","files":[{}]}}"#, files.join(",")));
    assert!(ok(&a), "{a:?}");
    quiet(h)
}

pub fn rows(h: &mut app::handset::Hand) -> Vec<app::ledgerx::Row> {
    look(h, "works", "{}");
    quiet(h);
    h.shell.rows.as_ref().map(|(r, _)| r.clone()).unwrap_or_default()
}

pub fn sha(bytes: &[u8]) -> String {
    zikaron::hexfmt::encode(&zikaron::cryptox::sha256(bytes))
}

pub fn sealed(r: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut all: Vec<_> = std::fs::read_dir(r.join("originals")).expect("the originals").flatten().map(|e| e.path()).collect();
    all.sort();
    all
}

pub fn photo(seed: u8, len: usize) -> Vec<u8> {
    let mut b = vec![0xff, 0xd8, 0xff, 0xe1, 0x00, 0x24];
    b.extend_from_slice(b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0");
    b.extend((0..len).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)));
    b.extend_from_slice(&[0xff, 0xd9]);
    b
}
