use std::collections::BTreeSet;

fn asked(source: &str) -> Vec<&str> {
    ["w(\"", "Words.t(\"", "Words.fill(\""].iter().flat_map(|open| source.split(open).skip(1).filter_map(|rest| rest.split_once('"').map(|(key, _)| key))).collect()
}

#[test]
fn every_word_a_screen_asks_for_is_in_the_table() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../android/app/src/main/kotlin/com/kaptonia/zikaron/app");
    let table: BTreeSet<String> = zikaron_mobile::word_keys().into_iter().collect();
    let mut seen = 0;
    for e in std::fs::read_dir(dir).expect("the screens").flatten() {
        let source = std::fs::read_to_string(e.path()).expect("read");
        for key in asked(&source) {
            assert!(table.contains(key), "victim: one who reads {key} on the screen ({})", e.path().display());
            seen += 1;
        }
    }
    assert!(seen > 500, "{seen}");
}

fn source(rel: &str) -> String {
    std::fs::read_to_string(format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn every_alert_that_leads_somewhere_opens_it() {
    let alerts = source("crates/app/src/handset/alerts.rs");
    let screen = source("android/app/src/main/kotlin/com/kaptonia/zikaron/app/Alerts.kt");
    let table = screen.split_once("fun alertGo(").and_then(|(_, rest)| rest.split_once("else -> null")).expect("where an alert goes").0;
    let to: BTreeSet<&str> = alerts.split("Some(\"").skip(1).filter_map(|rest| rest.split_once('"').map(|(w, _)| w)).collect();
    assert!(to.len() > 6, "{to:?}");
    for go in to {
        assert!(table.contains(&format!("\"{go}\" ->")), "victim: one told a key change waits for them, on a row that does nothing when pressed: {go}");
    }
}

#[test]
fn a_page_that_waits_for_a_check_also_reads_that_it_was_refused() {
    let mut seen = 0;
    for e in std::fs::read_dir(format!("{}/../../android/app/src/main/kotlin/com/kaptonia/zikaron/app", env!("CARGO_MANIFEST_DIR"))).expect("the screens").flatten() {
        let source = std::fs::read_to_string(e.path()).expect("read");
        for page in source.split("\nfun ").filter(|p| p.contains("if (run || (x == null && f == null))")) {
            let face = page.split_once("|| ui.busy(").and_then(|(_, rest)| rest.split_once(')')).expect("the action it waits for").0;
            assert!(page.contains("ended(") && page.contains(&format!("ui.troubles[{face}]")), "victim: one who watches a check that was refused at once turn for ever: {face}");
            seen += 1;
        }
    }
    assert_eq!(seen, 3, "a package, a grant and another ledger");
}

fn screens() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../android/app/src/main/kotlin/com/kaptonia/zikaron/app");
    let mut all: Vec<_> = std::fs::read_dir(dir).expect("the screens").flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).expect("read"))).collect();
    all.sort();
    all
}

fn after<'a>(source: &'a str, open: &'a str) -> impl Iterator<Item = &'a str> {
    source.split(open).skip(1).map(|rest| &rest[..rest.find(|c: char| !c.is_alphanumeric() && c != '"' && c != '_' && c != '-').unwrap_or(rest.len())])
}

#[test]
fn every_place_a_failure_is_put_is_read_by_a_screen() {
    let sources = screens();
    let all = sources.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>().join("\n");
    let named: std::collections::BTreeMap<&str, &str> = all.split("const val ").skip(1).filter_map(|l| l.lines().next()?.split_once(" = \"").map(|(k, v)| (k, v.trim_end_matches('"')))).collect();
    let place = |x: &str| x.strip_prefix('"').and_then(|x| x.strip_suffix('"')).map(str::to_string).or_else(|| named.get(x).map(|x| x.to_string()));
    let put: BTreeSet<String> = ["face = ", "Waiting(", " fail(", "host.fail("].iter().flat_map(|open| after(&all, open).filter_map(place)).filter(|x| !x.is_empty()).collect();
    let mut read: BTreeSet<String> = ["troubles[", "troubles.take("].iter().flat_map(|open| after(&all, open).filter_map(place)).collect();
    for one in all.split("\nfun ").flat_map(|x| x.split("\nprivate fun ")).filter(|x| x.contains("troubles[face]")) {
        let name = one.split('(').next().expect("its name");
        for call in all.split(&format!("{name}(")).skip(1) {
            read.extend(call.split(')').next().unwrap_or_default().split(", ").filter_map(place));
        }
    }
    assert!(put.len() > 30, "{put:?}");
    let unread: Vec<_> = put.difference(&read).collect();
    assert!(unread.is_empty(), "victim: one whose tap was refused, and whose screen says nothing: {unread:?}");
    for (name, source) in &sources {
        assert!(name == "Host.kt" || !source.contains("troubles.put("), "a failure is put by the host alone, which also says it where no screen draws it: {name}");
    }
}

#[test]
fn every_row_of_a_ledger_takes_its_title_from_one_place() {
    let mut seen = 0;
    for (name, source) in screens() {
        for l in source.lines().filter(|l| l.contains("optString(\"summary\")") || l.contains("optString(\"tag\")")) {
            assert!(["rowFace(", "EntryRow(", "WorkRow(", "val title = "].iter().any(|x| l.contains(x)), "victim: one who picks what goes into a package and meets a row with no name ({name}): {}", l.trim());
            seen += 1;
        }
    }
    assert!(seen >= 9, "{seen}");
}
