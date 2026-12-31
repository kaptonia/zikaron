use zikaron::json::Value;
use zikaron_cli::mcp::{self, Table};

fn told(tool: &str) -> &'static str {
    if tool == "annotate" { "one" } else { "other" }
}

static T: Table = Table {
    name: "engine-test",
    withheld: &["keygen"],
    reads: &[("show", &["path"]), ("scan", &["endpoint", "fixture", "basis", "proxy"]), ("kit-verify", &["ledger", "key"])],
    writes_too: &["kit-verify"],
    home_optional: &[],
    as_home: &[("scan", "ledger")],
    paths: &[("", "home")],
    joined: &[],
    sends: &["annotate"],
    door_reads: &[],
    alone_home: ("ledger", "ledger"),
    alone_more: &[],
    told,
    says,
    guide: || "",
};

fn says(tool: &str, param: &str) -> Option<(zikaron_cli::verbs::Takes, &'static str, &'static str)> {
    use zikaron_cli::verbs::Takes;
    match param {
        "now" if tool == "check-grant" => Some((Takes::Moment { by_clock: true }, "此刻", "the present")),
        "now" => Some((Takes::Moment { by_clock: false }, "哪一刻", "which moment")),
        "secs" => Some((Takes::Moment { by_clock: true }, "", "")),
        "window-from" => Some((Takes::Whole, "起", "from")),
        "exclusive" => Some((Takes::OnOff, "独", "sole")),
        "grantee" => Some((Takes::Address, "谁", "who")),
        "entry" => Some((Takes::Hash, "哪条", "which")),
        _ => None,
    }
}

fn tool<'a>(list: &'a Value, name: &str) -> &'a Value {
    let Some(Value::Arr(all)) = list.member("tools") else { panic!("tools") };
    all.iter().find(|t| t.member("name").and_then(Value::as_str) == Some(name)).unwrap_or_else(|| panic!("{name} listed"))
}

fn params(t: &Value) -> Vec<String> {
    match t.member("inputSchema").and_then(|s| s.member("properties")) {
        Some(Value::Obj(ms)) => ms.iter().map(|(k, _)| k.clone()).collect(),
        _ => panic!("properties"),
    }
}

fn required(t: &Value) -> bool {
    t.member("inputSchema").and_then(|s| s.member("required")).is_some()
}

fn required_names(t: &Value) -> Vec<String> {
    match t.member("inputSchema").and_then(|s| s.member("required")) {
        Some(Value::Arr(a)) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

fn hint(t: &Value, k: &str) -> Option<bool> {
    match t.member("annotations").and_then(|a| a.member(k)) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    }
}

#[test]
fn the_tools_are_read_off_the_verb_table_and_the_table_handed_in() {
    let list = mcp::listed(&T);
    let Some(Value::Arr(all)) = list.member("tools") else { panic!("tools") };
    let names: Vec<&str> = all.iter().filter_map(|t| t.member("name").and_then(Value::as_str)).collect();
    let mut want: Vec<&str> = zikaron_cli::verbs::VERBS.iter().copied().filter(|v| !["keygen", "mcp"].contains(v) && !zikaron_cli::verbs_own::at_desk(v)).collect();
    let mut got = names.clone();
    want.sort();
    got.sort();
    assert_eq!(got, want, "every verb but the ones the credential leaves to the desktop, the server itself and the ones withheld by name");
    let door: Vec<&str> = names.iter().copied().take_while(|v| zikaron_cli::verbs::HOME.iter().any(|(h, _)| h == v)).collect();
    assert_eq!(door.first(), Some(&"history"), "the desktop's rows come first, in their order");

    let annotate = tool(&list, "annotate");
    assert_eq!(params(annotate), ["home", "subject", "note"]);
    assert!(required(annotate), "a write needs its home");
    assert_eq!((hint(annotate, "readOnlyHint"), hint(annotate, "destructiveHint"), hint(annotate, "openWorldHint")), (Some(false), Some(true), Some(true)));
    assert_eq!(annotate.member("description").and_then(Value::as_str), Some("one"));

    let export = tool(&list, "kit-export");
    assert_eq!(hint(export, "destructiveHint"), None, "only the table's senders send");
    let entry = export.member("inputSchema").and_then(|s| s.member("properties")).and_then(|p| p.member("entry"));
    assert_eq!(entry.and_then(|e| e.member("type")).and_then(Value::as_str), Some("array"), "a repeated flag is a list");

    let show = tool(&list, "show");
    assert_eq!(params(show), ["ledger", "entry"], "a withheld flag is no parameter");
    assert_eq!(hint(show, "readOnlyHint"), Some(true));
    assert_eq!(required_names(show), ["entry"]);
    assert!(show.member("inputSchema").and_then(|s| s.member("oneOf")).is_none());

    let scan = tool(&list, "scan");
    assert!(params(scan).contains(&"home".to_string()) && !params(scan).contains(&"ledger".to_string()), "the flag given as the home is named home");

    let verify = tool(&list, "kit-verify");
    assert_eq!(hint(verify, "readOnlyHint"), Some(false), "a read tool that writes");
    assert_eq!(required_names(verify), ["home", "kit"], "its home is required unless the table lets it be left out, and its kit always");
    assert!(!params(verify).iter().any(|p| p == "key" || p == "ledger"));
}

#[test]
fn a_refused_token_is_named_where_it_stands() {
    assert_eq!(mcp::fault_at(br#"{"params":{"arguments":{"n":-1}}}"#), "params.arguments.n");
    assert_eq!(mcp::fault_at(br#"{"a":[1,2,3.5]}"#), "a.2");
    assert_eq!(mcp::fault_at(br#"{"a":9007199254740992}"#), "a");
    assert_eq!(mcp::fault_at(br#"{"a":9007199254740991,"b":1,"b":2}"#), "b");
    assert_eq!(mcp::fault_at(br#"{"a":01}"#), "a");
    let deep = format!("{}{}", "[".repeat(129), "]".repeat(129));
    assert_eq!(mcp::fault_at(deep.as_bytes()), (0..128).map(|_| "0").collect::<Vec<_>>().join("."));
    assert_eq!(mcp::fault_at(br#"{"a":"-1.5e3","b":[0,7]}"#), ".");
}

#[test]
fn a_row_of_the_desktops_verbs_can_be_offered_as_a_read_through_the_desktop() {
    let reads = Table {
        name: "engine-door-reads",
        withheld: T.withheld,
        reads: T.reads,
        writes_too: T.writes_too,
        home_optional: T.home_optional,
        as_home: T.as_home,
        paths: T.paths,
        joined: T.joined,
        sends: T.sends,
        door_reads: &["kit-export"],
        alone_home: T.alone_home,
        alone_more: T.alone_more,
        told: T.told,
        says: T.says,
        guide: T.guide,
    };
    let list = mcp::listed(&reads);
    let export = tool(&list, "kit-export");
    assert_eq!(hint(export, "readOnlyHint"), Some(true), "offered as a read");
    assert_eq!(required_names(export).first().map(String::as_str), Some("home"), "its home still required");
    let home = std::env::temp_dir().join("h");
    let given = vec![("home".to_string(), Value::Str(home.display().to_string())), ("out".to_string(), Value::Str(home.join("o").display().to_string()))];
    let through = mcp::argv_of(&reads, "kit-export", &given, false).expect("a tool").expect("an argv");
    assert_eq!(&through[..3], ["kit-export", "--home", &home.display().to_string()], "through the desktop, as a write goes");
    let alone = mcp::argv_of(&reads, "kit-export", &given, true).expect("a tool").expect("an argv");
    assert_eq!(&alone[..3], ["kit-export", "--ledger", &home.join("ledger").display().to_string()], "with the credential, as a write goes");
    assert_eq!(hint(tool(&mcp::listed(&T), "kit-export"), "readOnlyHint"), Some(false), "none named: it writes");
}


#[test]
fn a_parameters_type_and_words_come_from_the_flags_kind() {
    let list = mcp::listed(&T);
    let schema = |name: &str, param: &str| tool(&list, name).member("inputSchema").and_then(|s| s.member("properties")).and_then(|p| p.member(param)).cloned().unwrap_or_else(|| panic!("{name} {param}"));
    let word = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).map(str::to_string);
    let from = schema("grant", "window-from");
    assert_eq!(word(&from, "type").as_deref(), Some("integer"), "victim: an AI that sends a date in words where a whole number is read");
    let sole = schema("grant", "exclusive");
    assert_eq!(sole.member("enum"), Some(&Value::Arr(vec![Value::Str("on".into()), Value::Str("off".into())])), "victim: an AI that guesses true");
    for (name, param, digits) in [("grant", "grantee", "40"), ("kit-export", "entry", "64")] {
        let said = word(&schema(name, param), "description").expect("described");
        assert!(said.contains(digits) && (said.contains("who") || said.contains("which") || said.contains('谁') || said.contains("哪条")), "{name} {param}: {said}");
    }
    assert_eq!(schema("kit-export", "entry").member("items").and_then(|i| word(i, "type")).as_deref(), Some("string"), "a repeated flag's kind is its items'");
    assert_eq!(schema("grant", "scope"), Value::Obj(vec![("type".to_string(), Value::Str("string".into()))]), "a flag the table says nothing of stays a text");
    let home = std::env::temp_dir().join("h").display().to_string();
    let argv = |v: Value| mcp::argv_of(&T, "grant", &[("home".to_string(), Value::Str(home.clone())), ("window-from".to_string(), v)], false).expect("a tool");
    let by_number = argv(Value::Int(7)).expect("a whole number is taken as one");
    assert_eq!(by_number, argv(Value::Str("7".into())).expect("and as its digits, as an earlier list said"));
    assert_eq!(&by_number[by_number.len() - 2..], ["--window-from", "7"]);
    let text = mcp::argv_of(&T, "grant", &[("home".to_string(), Value::Str(home.clone())), ("scope".to_string(), Value::Int(7))], false).expect("a tool");
    assert!(text.is_err(), "a number where words are read is still refused");
}

#[test]
fn what_an_entry_itself_must_have_is_required_beside_the_home() {
    let list = mcp::listed(&T);
    assert_eq!(required_names(tool(&list, "revoke")), ["home", "grant"], "victim: an AI told of one missing flag a call");
    assert_eq!(required_names(tool(&list, "face-account")), ["home", "platform", "handle"]);
    let grant = tool(&list, "grant");
    assert_eq!(required_names(grant), ["home", "grantee", "work"]);
    assert!(grant.member("inputSchema").and_then(|s| s.member("anyOf")).is_some(), "the terms by digest or by file");
}

#[test]
fn a_group_one_of_which_is_filled_in_asks_for_nothing_and_none_is_listed_twice() {
    fn terms(tool: &str, param: &str) -> Option<(zikaron_cli::verbs::Takes, &'static str, &'static str)> {
        (tool == "grant" && param == "terms").then_some((zikaron_cli::verbs::Takes::Moment { by_clock: true }, "", ""))
    }
    let groups = |t: &Value| {
        let schema = t.member("inputSchema").cloned().expect("a schema");
        let mut all: Vec<Value> = ["oneOf", "anyOf"].iter().filter_map(|k| schema.member(k).map(|v| Value::Obj(vec![(k.to_string(), v.clone())]))).collect();
        if let Some(Value::Arr(more)) = schema.member("allOf") {
            all.extend(more.iter().cloned());
        }
        all
    };
    let real = &zikaron_cli::mcptools::TABLE;
    let any = |list: &Value| groups(tool(list, "grant")).iter().any(|g| g.member("anyOf").is_some());
    assert!(any(&mcp::listed(real)), "its terms, one way or the other");
    let filled: &'static Table = Box::leak(Box::new(Table { says: terms, ..*real }));
    assert!(!any(&mcp::listed(filled)), "victim: an AI told to give what is filled in for it");
    let list = mcp::listed(real);
    let Some(Value::Arr(all)) = list.member("tools") else { panic!("tools") };
    for t in all {
        let said = groups(t);
        assert!(said.iter().enumerate().all(|(i, g)| !said[..i].contains(g)), "{:?}: {said:?}", t.member("name"));
    }
}

#[test]
fn a_moment_left_out_is_the_machines_clock_where_the_host_says_so_and_one_given_is_taken_as_given() {
    let clock = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after 1970").as_secs();
    let at = std::env::temp_dir().join("g").display().to_string();
    let argv = |tool: &str, now: Option<Value>| {
        let mut given = vec![(if tool == "check-grant" { "grant" } else { "hop" }.to_string(), Value::Str(at.clone()))];
        given.extend(now.map(|v| ("now".to_string(), v)));
        mcp::argv_of(&T, tool, &given, false).expect("a tool").expect("goes")
    };
    let moment = |argv: &[String]| argv.iter().position(|x| x == "--now").map(|i| argv[i + 1].parse::<u64>().expect("a whole number"));
    let before = clock();
    let filled = moment(&argv("check-grant", None)).expect("victim: a buyer's AI that has no clock and made a moment up");
    assert!((before..=clock()).contains(&filled), "{filled}");
    for given in [5, before - 1000, before + 1000] {
        assert_eq!(moment(&argv("check-grant", Some(Value::Int(given)))), Some(given), "taken as given");
        assert_eq!(moment(&argv("check-grant", Some(Value::Str(given.to_string())))), Some(given));
    }
    assert_eq!(moment(&argv("chain-check", None)), None, "left to the verb where the host leaves it");
    let list = mcp::listed(&T);
    assert_eq!(required_names(tool(&list, "audit-every")), ["home"], "what is filled in is not required");
    let now = tool(&list, "check-grant").member("inputSchema").and_then(|s| s.member("properties")).and_then(|p| p.member("now")).cloned().expect("now");
    assert_eq!(now.member("type").and_then(Value::as_str), Some("integer"));
    assert!(now.member("description").and_then(Value::as_str).is_some_and(|d| d.contains("Unix")), "{now:?}");
}
