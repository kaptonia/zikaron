use zikaron_cli::mcptools::TABLE as T;
use zikaron_cli::verbs;

fn row(verb: &str, homed: bool) -> Vec<&'static str> {
    verbs::accepts(verb, homed).unwrap_or_else(|| panic!("{verb} is a verb"))
}

fn homed(verb: &str) -> bool {
    verbs::HOME.iter().any(|(v, _)| *v == verb)
}

#[test]
fn the_tool_table_names_only_verbs_and_flags_of_the_verb_table() {
    for v in T.withheld {
        assert!(verbs::VERBS.contains(v), "{v} is a verb");
    }
    let mut tools: Vec<&str> = verbs::VERBS.iter().copied().filter(|v| zikaron_cli::mcp::given(&T, v)).collect();
    for &(verb, withheld) in T.reads {
        let flags = row(verb, false);
        for f in withheld {
            assert!(flags.contains(f), "{verb} withholds --{f}, a flag of its row");
        }
        assert!(tools.contains(&verb), "{verb} is a tool");
    }
    tools.dedup();
    for v in T.writes_too.iter().chain(T.home_optional).chain(T.sends).chain(T.door_reads) {
        assert!(tools.contains(v), "{v} is a tool");
    }
    for v in T.writes_too {
        assert!(T.reads.iter().any(|(r, _)| r == v) && homed(v), "{v} is a read tool the desktop does too");
    }
    for &(verb, flag) in T.as_home {
        assert!(tools.contains(&verb) && !homed(verb) && row(verb, false).contains(&flag), "{verb} --{flag}");
    }
    let flags_of = |v: &str| if homed(v) && !T.reads.iter().any(|(r, _)| *r == v) { row(v, true) } else { row(v, false) };
    for &(verb, flag) in T.paths {
        if verb.is_empty() {
            assert!(tools.iter().any(|v| flags_of(v).contains(&flag)), "--{flag} is some tool's");
        } else {
            assert!(tools.contains(&verb) && !homed(verb) && flags_of(verb).contains(&flag), "{verb} --{flag}: a path the desktop's table does not already say");
        }
    }
    for f in T.joined {
        assert!(T.paths.iter().any(|(_, p)| p == f), "--{f} is a path");
    }
    for v in &tools {
        assert!(!(T.told)(v).is_empty(), "{v} says its sentence");
    }
}

#[test]
fn a_parameter_says_it_takes_a_path_exactly_where_a_relative_path_is_refused() {
    use zikaron::json::Value;
    let list = zikaron_cli::mcp::listed(&T);
    let tools = list.member("tools").and_then(Value::as_arr).expect("tools");
    let mut described = 0;
    for tool in tools {
        let name = tool.member("name").and_then(Value::as_str).expect("a name");
        let Some(Value::Obj(props)) = tool.member("inputSchema").and_then(|s| s.member("properties")) else { panic!("properties of {name}") };
        for (param, schema) in props {
            let given = if schema.member("type").and_then(Value::as_str) == Some("array") { Value::Arr(vec![Value::Str("relative".into())]) } else { Value::Str("relative".into()) };
            let mut call = vec![(param.clone(), given)];
            let home_needed = tool.member("inputSchema").and_then(|s| s.member("required")).and_then(Value::as_arr).is_some_and(|r| r.iter().any(|x| x.as_str() == Some("home")));
            if param != "home" && home_needed {
                call.insert(0, ("home".to_string(), Value::Str(std::env::temp_dir().join("h").display().to_string())));
            }
            let refused = matches!(zikaron_cli::mcp::argv_of(&T, name, &call, false), Some(Err(e)) if e.contains(zikaron_cli::out::Said::McpAbsolute.text()));
            let said = schema.member("description").and_then(Value::as_str);
            let path_said = said.is_some_and(|x| x.contains("本机上的绝对路径") || x.to_lowercase().contains("absolute path"));
            assert_eq!(path_said, refused, "{name} {param}: {schema:?}");
            let says = zikaron_cli::flagsays::says(name, param);
            assert_eq!(says.map(|(k, _, _)| k == verbs::Takes::Path), Some(refused), "{name} {param}: the flag table says so too");
            assert!(says.is_some_and(|(_, zh, en)| !zh.is_empty() && !en.is_empty()), "{name} {param} says what it is in both languages");
            described += usize::from(path_said);
            let mut kept: Vec<&String> = match schema {
                Value::Obj(m) => m.iter().map(|(k, _)| k).filter(|k| !["description", "enum"].contains(&k.as_str())).collect(),
                _ => Vec::new(),
            };
            kept.sort();
            assert!(kept == ["type"] || kept == ["items", "type"], "{name} {param}: one type, or a list of one");
        }
    }
    assert!(described > 0, "some parameter takes a path");
}

fn strs_of(v: Option<&zikaron::json::Value>) -> Vec<String> {
    v.and_then(zikaron::json::Value::as_arr).map(|a| a.iter().filter_map(zikaron::json::Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

#[test]
fn every_verb_is_a_tool_but_the_three_kinds_and_a_local_verb_goes_by_the_credential_to_the_home_given() {
    use zikaron::json::Value;
    let list = zikaron_cli::mcp::listed(&T);
    let tools = list.member("tools").and_then(Value::as_arr).expect("tools");
    let mut names: Vec<&str> = tools.iter().filter_map(|t| t.member("name").and_then(Value::as_str)).collect();
    for t in tools {
        let schema = t.member("inputSchema").expect("a schema");
        let mut seen: Vec<String> = strs_of(schema.member("required"));
        let all = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), all, "{:?}: each required parameter once", t.member("name"));
        let groups = ["oneOf", "anyOf"].iter().filter(|k| schema.member(k).is_some()).count();
        assert!(groups <= 1 || schema.member("allOf").is_some(), "{:?}: one group or all of them", t.member("name"));
    }
    let withheld: Vec<&str> = verbs::VERBS.iter().copied().filter(|v| !names.contains(v)).collect();
    let mut by_kind: Vec<&str> = verbs::VERBS.iter().copied().filter(|v| zikaron_cli::verbs_own::at_desk(v) || *v == "mcp" || *v == "keygen" || *v == zikaron_cli::verbs_own::BUILD).collect();
    by_kind.sort();
    let mut left_out = withheld.clone();
    left_out.sort();
    assert_eq!(left_out, by_kind, "the verbs left out are the credential's own at-the-desktop ones, the server, keygen and the build");
    assert_eq!(T.withheld, ["keygen", zikaron_cli::verbs_own::BUILD]);
    names.sort();
    names.dedup();
    assert_eq!(names.len() + withheld.len(), verbs::VERBS.len());
    let strs = |v: Option<&Value>| -> Vec<String> { v.and_then(Value::as_arr).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default() };
    for (name, flag) in [("adopt", "dir"), ("mirror-export", "out")] {
        let t = tools.iter().find(|t| t.member("name").and_then(Value::as_str) == Some(name)).unwrap_or_else(|| panic!("{name} offered"));
        let schema = t.member("inputSchema").expect("a schema");
        let props: Vec<String> = match schema.member("properties") {
            Some(Value::Obj(m)) => m.iter().map(|(k, _)| k.clone()).collect(),
            other => panic!("{other:?}"),
        };
        assert_eq!(props, ["home", flag], "{name}");
        assert_eq!(strs(schema.member("required")), ["home", flag], "{name}");
        assert_eq!(t.member("annotations").and_then(|a| a.member("readOnlyHint")), Some(&Value::Bool(false)), "{name} writes");
    }
    let home = std::env::temp_dir().join("h");
    let dir = std::env::temp_dir().join("d");
    let ledger = home.join("ledger").display().to_string();
    let given = vec![("home".to_string(), Value::Str(home.display().to_string())), ("dir".to_string(), Value::Str(dir.display().to_string()))];
    let desk = zikaron_cli::mcp::argv_of(&T, "adopt", &given, false).expect("a tool").expect("an argv");
    assert_eq!(desk, ["adopt", "--home", &home.display().to_string(), "--dir", &dir.display().to_string()], "through the desktop: the home given");
    let data = zikaron_os::machine::here().ok().map(|(m, _)| m.display().to_string());
    let by_credential = |verb: &str, tail: &[&str]| -> Vec<String> {
        let mut v = vec![verb.to_string()];
        if let Some(m) = &data {
            v.extend(["--data".to_string(), m.clone()]);
        }
        v.extend(["--ledger".to_string(), ledger.clone()]);
        v.extend(tail.iter().map(|x| x.to_string()));
        v
    };
    let alone = zikaron_cli::mcp::argv_of(&T, "adopt", &given, true).expect("a tool").expect("an argv");
    assert_eq!(alone, by_credential("adopt", &["--dir", &dir.display().to_string()]), "by the credential: this machine's data, and the home it must have open");
    let auto = vec![("home".to_string(), Value::Str(home.display().to_string())), ("auto".to_string(), Value::Str("on".into()))];
    let alone = zikaron_cli::mcp::argv_of(&T, "auto-anchor", &auto, true).expect("a tool").expect("an argv");
    assert_eq!(alone, by_credential("auto-anchor", &["--auto", "on"]), "a local verb by the credential names the home it must have open");
    assert!(row("auto-anchor", false).contains(&"ledger"), "and the verb takes it");
    let relative = vec![("home".to_string(), Value::Str(home.display().to_string())), ("out".to_string(), Value::Str("rel".into()))];
    assert!(matches!(zikaron_cli::mcp::argv_of(&T, "mirror-export", &relative, true), Some(Err(e)) if e.contains(zikaron_cli::out::Said::McpAbsolute.text())), "the folder whole only");
    let secret = vec![("home".to_string(), Value::Str(home.display().to_string())), ("chain".to_string(), Value::Str("10".into())), ("base".to_string(), Value::Str("https://x".into())), ("rest-key-file".to_string(), Value::Str("rel".into()))];
    assert!(matches!(zikaron_cli::mcp::argv_of(&T, "rest-add", &secret, true), Some(Err(e)) if e.contains(zikaron_cli::out::Said::McpAbsolute.text())), "a secret file whole only");
}

#[test]
fn the_key_road_takes_the_signing_writes_and_the_reads_a_ledger_and_nodes_answer() {
    use zikaron_cli::mcp::{key_road, KeyRoad};
    let on_key_road = |t: &zikaron_cli::mcp::Table, v: &str| key_road(t, v).is_some();
    let on: Vec<&str> = T.door_reads.iter().copied().filter(|v| key_road(&T, v) == Some(KeyRoad::ReadsAPlainFolder)).collect();
    assert_eq!(on, ["face-table", "face-joined", "vault-backup-peek"], "the reads a plain ledger folder and the road's nodes answer");
    for v in T.door_reads.iter().filter(|v| !on.contains(v)) {
        let needs_machine = verbs::required(v, false).iter().any(|n| n.flags().iter().all(|f| *f == "data" || *f == "home"));
        assert!(needs_machine, "{v} stays off the road only for the machine's data it needs");
    }
    for v in verbs::VERBS.iter().filter(|v| !T.door_reads.contains(v)) {
        let signs = row(v, false).iter().filter(|f| verbs::WRITE.contains(f)).count() == verbs::WRITE.len() || verbs::KEYED_TOO.contains(v);
        assert_eq!(on_key_road(&T, v), signs, "{v}: a write is on the road exactly when it signs entries");
    }
    for v in ["kit-export", "grant-package", "clean", "migrate", "kit-verify"] {
        assert!(!on_key_road(&T, v), "{v} keeps its road");
    }
}
