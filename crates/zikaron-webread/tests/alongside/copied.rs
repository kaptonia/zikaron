use std::collections::BTreeMap;

const WHOLE: [&str; 4] = ["rlp.rs", "trie.rs", "tx.rs", "wire.rs"];

const FROM: [(&str, &str); 13] = [
    ("action.rs", "action.rs"),
    ("address.rs", "../../zikaron-net/src/lib.rs"),
    ("deploy.rs", "deploy.rs"),
    ("endpoints.rs", "endpoints.rs"),
    ("nonce.rs", "nonce.rs"),
    ("patience.rs", "patience.rs"),
    ("proof.rs", "ahead.rs"),
    ("rpc.rs", "rpc.rs"),
    ("said.rs", "said.rs"),
    ("scan.rs", "scan.rs"),
    ("send.rs", "send.rs"),
    ("settled.rs", "settled.rs"),
    ("trouble.rs", "trouble.rs"),
];

const OTHERWISE: [(&str, &str); 25] = [
    ("action.rs asked_raw", "written here"),
    ("address.rs Target", "nothing is dialled here"),
    ("deploy.rs BLOCK_MS", "written here: the desktop's table keeps the same numbers beside its nodes"),
    ("deploy.rs block_ms", "reads that table"),
    ("endpoints.rs agree_over", "leaves no mark of its own"),
    ("endpoints.rs place_of", "no services other than nodes are asked"),
    ("endpoints.rs places_of", "no services other than nodes are asked"),
    ("rpc.rs Broke", "no proxy, no key and no service besides nodes comes here"),
    ("rpc.rs ProofGap", "only what a header or an account lacks is told here"),
    ("rpc.rs Trouble", "two kinds of trouble cannot come here"),
    ("rpc.rs read_answer", "takes the status and the bytes the host hands back"),
    ("said.rs says_rate_limited", "two kinds of trouble cannot come here"),
    ("said.rs refusal", "two kinds of trouble cannot come here"),
    ("scan.rs Cut", "a machine let go asks nothing more, so none is cut short"),
    ("scan.rs Refusal", "only a question left unanswered is refused here"),
    ("scan.rs IndexMiss", "two kinds of trouble cannot come here"),
    ("scan.rs Asked", "only a question left unanswered is refused here"),
    ("send.rs data_fee_call", "written here: the question the desktop writes in one with its asking"),
    ("send.rs data_fee_of", "written here: the answer the desktop reads in one with its asking"),
    ("send.rs Said", "what each node said of a receipt is told to whoever asked"),
    ("send.rs Unsigned", "no key comes here, so nothing is signed"),
    ("trouble.rs Code", "only the codes a read or a send ends in"),
    ("trouble.rs Trouble", "no proxy script is read here"),
    ("trouble.rs Why", "only the reasons a read or a send ends in"),
    ("trouble.rs said", "says those reasons"),
];

fn src(p: &str) -> String {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(p);
    let text = std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    text.split("\n#[cfg(test)]\n").next().unwrap_or_default().to_string()
}

fn items(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut held, mut depth) = (Vec::new(), 0i64);
    for line in text.lines() {
        if held.is_empty() && line.trim().is_empty() {
            continue;
        }
        held.push(line);
        let (mut quoted, mut last) = (false, ' ');
        let mut line = line.to_string();
        for c in ['"', '{', '(', '[', ']', ')', '}'] {
            line = line.replace(&format!("'{c}'"), "");
        }
        for c in line.chars() {
            match c {
                '"' if last != '\\' => quoted = !quoted,
                '{' | '(' | '[' if !quoted => depth += 1,
                '}' | ')' | ']' if !quoted => depth -= 1,
                _ => {}
            }
            last = if last == '\\' { ' ' } else { c };
        }
        if depth == 0 && (line.ends_with(';') || line.ends_with('}')) {
            let head = held.iter().find(|l| !l.starts_with('#')).copied().unwrap_or_default();
            let words: Vec<&str> = head.split([' ', '(', ':', '<', ';']).filter(|w| !w.is_empty() && !w.starts_with("pub") && !w.starts_with("crate)")).collect();
            let name = match words.as_slice() {
                ["use", ..] => String::new(),
                ["const", "fn", n, ..] | [_, n, ..] => n.to_string(),
                _ => head.to_string(),
            };
            if !name.is_empty() {
                out.entry(name).or_default().push(held.join("\n"));
            }
            held.clear();
        }
    }
    out
}

fn plain(t: &str) -> String {
    t.replace("pub(crate) ", "").replace("pub ", "").replace("std::net::", "core::net::").replace("zikaron_net::", "crate::address::").replace("#[derive(Clone, Debug)]\n", "#[derive(Debug)]\n")
}

#[test]
fn what_was_taken_from_the_reading_crate_still_reads_as_it_does_there() {
    for f in WHOLE {
        assert_eq!(src(&format!("src/{f}")).trim_end(), src(&format!("../zikaron-anchor/src/{f}")).trim_end(), "{f}");
    }
    let mut apart = Vec::new();
    let mut same = 0;
    for (f, from) in FROM {
        let theirs = items(&src(&format!("../zikaron-anchor/src/{from}")));
        for (name, texts) in items(&src(&format!("src/{f}"))) {
            let at = format!("{f} {name}");
            let known: Vec<String> = theirs.get(&name).map(|t| t.iter().map(|t| plain(t)).collect()).unwrap_or_default();
            if texts.iter().all(|t| known.contains(&plain(t))) {
                same += 1;
            } else {
                apart.push(at);
            }
        }
    }
    let listed: Vec<String> = OTHERWISE.iter().map(|(n, _)| n.to_string()).collect();
    let unlisted: Vec<&String> = apart.iter().filter(|a| !listed.contains(a)).collect();
    let alike: Vec<&String> = listed.iter().filter(|l| !apart.contains(l)).collect();
    assert!(unlisted.is_empty() && alike.is_empty(), "victim: one whose page goes on judging by a rule the desktop changed. Read otherwise and not listed: {unlisted:?}; listed and read the same: {alike:?}");
    assert!(same > 150, "{same}");
}

#[test]
fn nothing_here_opens_a_socket_a_file_a_thread_or_a_clock() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for e in std::fs::read_dir(dir).expect("the source").flatten() {
        let text = std::fs::read_to_string(e.path()).expect("a source file");
        for w in ["std::thread", "std::net", "std::fs", "std::process", "std::env", "std::io", "Instant", "SystemTime", "getrandom", "rand::", "\nstatic ", "\npub static ", "thread_local!", "unsafe {"] {
            assert!(!text.contains(w), "{} says {w}", e.file_name().to_string_lossy());
        }
    }
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).expect("the manifest");
    let needs: Vec<&str> = manifest.split("[dependencies]").nth(1).and_then(|t| t.split('[').next()).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).collect();
    assert!(matches!(needs.as_slice(), [one] if one.starts_with("zikaron = ")), "{needs:?}");
}
