use app::cli_local::action_of;
use zikaron_cli::flagsays::says;
use zikaron_cli::mcptools::TABLE;
use zikaron_cli::verbs::{self, Takes};
use zikaron_cli::verbs_own::LOCAL;

const JUDGED_BY_THE_ACTION: [(&str, &str); 15] = [
    ("chain-test", "chain"),
    ("chain-add", "chain"),
    ("chain-test", "from-block"),
    ("chain-add", "from-block"),
    ("chain-remove", "chain"),
    ("chain-move", "chain"),
    ("rest-add", "chain"),
    ("rest-remove", "chain"),
    ("log-index-add", "chain"),
    ("log-index-remove", "chain"),
    ("diligence", "window-from"),
    ("diligence", "window-to"),
    ("diligence", "work"),
    ("held-upstream", "grant"),
    ("held-note", "grant"),
];

fn wrong(kind: Takes) -> Option<&'static str> {
    match kind {
        Takes::Whole | Takes::Moment { .. } => Some("2027-01-01T00:00:00Z"),
        Takes::OnOff | Takes::Words(_) => Some("true"),
        Takes::Hash => Some("0x12"),
        Takes::Address | Takes::Path | Takes::Text => None,
    }
}

fn secret_file() -> String {
    let at = std::env::temp_dir().join(format!("zk-tool-params-secret-{}", std::process::id()));
    if !at.exists() {
        zikaron_glue::landing::land_bytes_for(zikaron_glue::landing::Readers::Owner, &at, b"a long password").expect("a file of the owner's");
    }
    at.display().to_string()
}

fn right(verb: &str, flag: &str) -> String {
    match says(verb, flag).map(|(k, _, _)| k) {
        Some(Takes::Whole | Takes::Moment { .. }) => "10".into(),
        Some(Takes::OnOff) => "on".into(),
        Some(Takes::Words(ws)) => ws[0].into(),
        Some(Takes::Hash) => format!("0x{}", "1".repeat(64)),
        Some(Takes::Address) => format!("0x{}", "1".repeat(40)),
        Some(Takes::Path) if flag.ends_with("-file") => secret_file(),
        Some(Takes::Path) => std::env::temp_dir().join("zk-tool-params-none").display().to_string(),
        _ => "x".into(),
    }
}

#[test]
fn the_kind_a_tool_says_a_parameter_takes_is_the_kind_its_reader_takes() {
    let mut judged = 0;
    for verb in LOCAL.iter().copied().filter(|v| zikaron_cli::mcp::given(&TABLE, v)) {
        let flags: Vec<&str> = verbs::accepts(verb, false).unwrap_or_default().into_iter().filter(|f| !["data", "ledger", "home", "passcode-file"].contains(f)).collect();
        for flag in &flags {
            let (kind, _, _) = says(verb, flag).unwrap_or_else(|| panic!("{verb} {flag} is described"));
            let Some(bad) = wrong(kind) else { continue };
            if JUDGED_BY_THE_ACTION.contains(&(verb, flag)) {
                continue;
            }
            let args = |v: &str| -> Vec<(String, String)> {
                let others = flags.iter().filter(|f| *f != flag && !["preset", "mnemonic-file"].contains(f));
                std::iter::once((flag.to_string(), v.to_string())).chain(others.map(|f| (f.to_string(), right(verb, f)))).collect()
            };
            let refused = |v: &str| action_of(verb, &args(v)).err().filter(|(f, _, _)| f == flag);
            assert!(refused(bad).is_some(), "victim: an AI told {kind:?} of {verb} {flag}, which its reader does not hold to");
            let goods: Vec<String> = match kind {
                Takes::OnOff => vec!["on".into(), "off".into()],
                Takes::Words(ws) => ws.iter().map(|w| w.to_string()).collect(),
                _ => vec![right(verb, flag)],
            };
            for good in goods {
                assert!(refused(&good).is_none(), "{verb} {flag} takes {good}: {:?}", refused(&good).map(|(_, r, s)| (r, s)));
            }
            judged += 1;
        }
    }
    let _ = std::fs::remove_file(secret_file());
    assert!(judged >= 15, "the flags of a kind their reader refuses by: {judged}");
}
