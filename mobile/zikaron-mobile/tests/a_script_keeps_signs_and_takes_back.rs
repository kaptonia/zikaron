mod common;

use common::*;
use std::process::Command;
use zikaron::json::{parse, Value};

#[test]
fn a_script_brings_a_photo_in_records_it_and_takes_the_same_bytes_out() {
    let r = root("walked");
    let (app, script, sample) = (r.join("app"), r.join("script.json"), r.join("sample.jpg"));
    let jpeg = photo(3, 90_000);
    std::fs::write(&sample, &jpeg).expect("a sample");
    let mut h = hand_with_a_ledger(&app);
    assert!(h.close());
    drop(h);
    let content = sha(&jpeg);
    let steps = format!(
        r#"{{"steps":[
        {{"do":"act","action":{{"do":"Unlock","pin":"{PIN}"}}}},
        {{"do":"room","kind":"shot"}},
        {{"do":"put","name":"in","from":"{}"}},
        {{"do":"keep","name":"photo.jpg","from":"shot","path":"$room/in"}},
        {{"do":"act","action":{{"do":"RecordWork","note":"","files":["$kept"]}}}},
        {{"do":"snap","page":"record"}},
        {{"do":"snap","page":"works"}},
        {{"do":"original","content":"{content}"}},
        {{"do":"room","kind":"out"}},
        {{"do":"original-out","content":"{content}"}}
    ]}}"#,
        sample.display()
    );
    std::fs::write(&script, steps.replace('\n', "")).expect("a script");
    let out = Command::new(env!("CARGO_BIN_EXE_zikaron-mobile-drive")).args(["drive", "--home", &app.display().to_string(), "--script", &script.display().to_string()]).output().expect("the drive runs");
    let got = parse(&out.stdout).unwrap_or_else(|e| panic!("{e:?}: {}", String::from_utf8_lossy(&out.stderr)));
    let steps = got.member("steps").and_then(Value::as_arr).expect("steps");
    assert!(steps.iter().all(ok), "{steps:?}");
    assert_eq!(text(&steps[7], "answer"), content, "the bytes the script takes back are the bytes it brought");
    assert_eq!(std::fs::read(text(&steps[9], "answer")).expect("written out"), jpeg);
    let works = got.member("snaps").and_then(|s| s.member("works")).expect("the works page");
    let rows = works.member("shown").and_then(|s| s.member("rows")).and_then(Value::as_arr).expect("rows");
    assert_eq!((rows.len(), text(&rows[0], "work"), text(&rows[0], "name")), (1, content.as_str(), "photo.jpg"));
    let _ = std::fs::remove_dir_all(&r);
}
