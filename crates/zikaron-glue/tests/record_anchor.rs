use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_glue::book::{self, Law, Sealed};
use zikaron_glue::recordanchor::{self, Asked, Held, Miss};

const A: [u8; 32] = [0x41; 32];
const B: [u8; 32] = [0x42; 32];
const X: [u8; 32] = [0x58; 32];
const CHAIN: u64 = 1;
const REGISTRY: &str = "0x36ea8a857a5fe813429d4d9947000c644a88809a";
const ELSEWHERE: &str = "0x5e00000000000000000000000000000000000001";
const BLOCK: u64 = 26_571_869;
const TX: &str = "0xa286ad0a6a9ed44e9a78029917fad2053233ea8b8540e0814ca50ad4fcb2b654";

const NAMES: [&str; 10] = [
    "ZIKARON-9.1.2-macos-arm64.dmg",
    "ZIKARON-9.1.2-macos-arm64.pkg",
    "zikaron-desk_9.1.2_amd64.deb",
    "ZIKARON-9.1.2-x86_64.AppImage",
    "zikaron-9.1.2-src.tar.gz",
    "ZIKARON-9.1.2-windows-x86_64.zip",
    "Zikaron-CLI-9.1.2-Windows.exe",
    "Zikaron-Desk-9.1.2-Windows.exe",
    "Zikaron 9.1.2 SHA256",
    "Zikaron 9.1.2 github repo",
];

fn addr(k: &[u8; 32]) -> String {
    hexfmt::encode(&zikaron::cryptox::address_of_privkey(k).expect("key"))
}

fn s(x: &str) -> Value {
    Value::Str(x.to_string())
}

fn sealed(law: Law, key: &[u8; 32], typ: &str, seq: u64, prev: Option<&[u8]>, body: Value) -> Vec<u8> {
    let prev = prev.map(|p| hexfmt::encode(&book::entry_id(p)));
    let sign = |pre: &[u8], domain: &str| -> Result<String, ()> {
        let (_, digest) = zikaron::entry::presig_and_digest(pre, domain);
        let (r, s, v) = zikaron::cryptox::sign_digest(key, &digest).ok_or(())?;
        let mut sig = r.to_vec();
        sig.extend_from_slice(&s);
        sig.push(v);
        Ok(hexfmt::encode(&sig))
    };
    match book::seal(law, &addr(key), typ, seq, prev.as_deref(), body, sign) {
        Sealed::Done(e) => e.bytes,
        _ => panic!("sealed {typ}"),
    }
}

fn digest_of(n: usize) -> String {
    hexfmt::encode(&zikaron_glue::recording::content_of(format!("package {n}").as_bytes()))
}

fn history(key: &[u8; 32], seq: u64, prev: &[u8], name: &str, content: &str) -> Vec<u8> {
    let mode = Value::Obj(vec![("mark".into(), s("bytes-sha256/1")), ("toolchain".into(), s(&hexfmt::encode(&[0x70; 32])))]);
    sealed(Law::Two, key, "history", seq, Some(prev), Value::Obj(vec![("content".into(), s(content)), ("mode".into(), mode), ("note_md".into(), s(name))]))
}

struct Ledger {
    entries: Vec<Vec<u8>>,
    histories: Vec<Vec<u8>>,
}

fn ledger_with(key: &[u8; 32], rows: &[(&str, String)]) -> Ledger {
    let g1 = sealed(Law::One, key, "genesis", 0, None, book::genesis_body("Registry", None));
    let close = sealed(Law::One, key, "succession", 1, Some(&g1), book::closing_body(&addr(key), 1, "migration"));
    let g2 = sealed(Law::Two, key, "genesis", 0, None, book::genesis_body("Registry", Some((&addr(key), &hexfmt::encode(&book::entry_id(&close))))));
    let mut entries = vec![g1, close, g2.clone()];
    let mut histories = Vec::new();
    let mut prev = g2;
    for (i, (name, content)) in rows.iter().enumerate() {
        let h = history(key, i as u64 + 1, &prev, name, content);
        histories.push(h.clone());
        entries.push(h.clone());
        prev = h;
    }
    Ledger { entries, histories }
}

fn ledger(key: &[u8; 32]) -> Ledger {
    let rows: Vec<(&str, String)> = NAMES.iter().enumerate().map(|(i, n)| (*n, digest_of(i))).collect();
    ledger_with(key, &rows)
}

fn kit_of(l: &Ledger) -> Vec<u8> {
    let anchors = l.histories.iter().map(|h| zikaron_glue::pack::Anchor { entry_id: hexfmt::encode(&book::entry_id(h)), chain_id: CHAIN, tx: TX.to_string() }).collect();
    let b = zikaron_glue::pack::Bundle {
        entries: l.entries.clone(),
        note: String::new(),
        anchored_on: Some(zikaron_glue::anchoredon::AnchoredOn { chain_id: CHAIN, from_block: BLOCK, registry: REGISTRY.to_string() }),
        anchors,
        ..Default::default()
    };
    let (pairs, _) = zikaron_glue::pack::enumerate(b).expect("the kit packs");
    zikaron_glue::container::encode(&pairs)
}

fn fragment(histories: &[Vec<u8>], chain: u64, registry: &str, sender: &str) -> Value {
    let rows = histories
        .iter()
        .map(|h| {
            Value::Obj(vec![
                ("blockNumber".into(), Value::Int(BLOCK)),
                ("blockTimestamp".into(), Value::Int(1_796_568_683)),
                ("chainId".into(), Value::Int(chain)),
                ("hash".into(), s(&hexfmt::encode(&book::entry_id(h)))),
                ("sender".into(), s(sender)),
                ("tx".into(), s(TX)),
                ("verdict".into(), s(zikaron::tokens::Verdict::Counted.as_str())),
            ])
        })
        .collect();
    let window = Value::Obj(vec![
        ("chainId".into(), Value::Int(chain)),
        ("fromBlock".into(), Value::Int(BLOCK)),
        ("registries".into(), Value::Arr(vec![s(registry)])),
        ("senders".into(), Value::Arr(vec![s(sender)])),
        ("toBlock".into(), Value::Int(BLOCK)),
    ]);
    Value::Obj(vec![("anchors".into(), Value::Arr(rows)), ("basis".into(), Value::Obj(vec![("chains".into(), Value::Arr(vec![window]))]))])
}

fn asked<'a>(root: &'a str, name: &'a str, digest: &'a str) -> Asked<'a> {
    Asked { root, chain: CHAIN, registry: REGISTRY, name, digest }
}

#[test]
fn a_release_package_named_and_digested_as_the_publisher_recorded_it_is_held_with_its_anchor() {
    let l = ledger(&A);
    let kit = kit_of(&l);
    let root = addr(&A);
    let f = fragment(&l.histories, CHAIN, REGISTRY, &root);
    for (i, name) in NAMES.iter().enumerate() {
        let d = digest_of(i);
        let held = recordanchor::held(&kit, &asked(&root, name, &d), &f);
        let want = hexfmt::encode(&book::entry_id(&l.histories[i]));
        assert_eq!(held, Held::Yes { entry: want, block: BLOCK, tx: TX.to_string() }, "{name}");
        let bare = d.trim_start_matches("0x").to_ascii_uppercase();
        assert!(matches!(recordanchor::held(&kit, &asked(&root.to_ascii_uppercase().replace("0X", "0x"), name, &bare), &f), Held::Yes { .. }), "digest and root case and prefix do not matter: {name}");
    }
}

#[test]
fn a_right_name_with_another_digest_is_said_as_another_digest() {
    let l = ledger(&A);
    let root = addr(&A);
    let held = recordanchor::held(&kit_of(&l), &asked(&root, NAMES[0], &digest_of(1)), &fragment(&l.histories, CHAIN, REGISTRY, &root));
    assert_eq!(held, Held::No(Miss::OtherDigest));
}

#[test]
fn a_right_digest_under_another_name_is_said_as_no_such_name() {
    let l = ledger(&A);
    let root = addr(&A);
    let held = recordanchor::held(&kit_of(&l), &asked(&root, "ZIKARON-9.1.1-macos-arm64.dmg", &digest_of(0)), &fragment(&l.histories, CHAIN, REGISTRY, &root));
    assert_eq!(held, Held::No(Miss::NoSuchName));
}

#[test]
fn the_same_name_and_digest_in_another_ledger_is_not_the_publishers() {
    let other = ledger(&B);
    let held = recordanchor::held(&kit_of(&other), &asked(&addr(&A), NAMES[0], &digest_of(0)), &fragment(&other.histories, CHAIN, REGISTRY, &addr(&B)));
    assert_eq!(held, Held::No(Miss::OtherLedger));
}

#[test]
fn an_anchor_on_another_chain_or_another_registry_is_said_as_elsewhere() {
    let l = ledger(&A);
    let kit = kit_of(&l);
    let root = addr(&A);
    let d = digest_of(0);
    let a = asked(&root, NAMES[0], &d);
    assert_eq!(recordanchor::held(&kit, &a, &fragment(&l.histories, 10, REGISTRY, &root)), Held::No(Miss::Elsewhere), "another chain");
    assert_eq!(recordanchor::held(&kit, &a, &fragment(&l.histories, CHAIN, ELSEWHERE, &root)), Held::No(Miss::Elsewhere), "another registry");
}

#[test]
fn a_fragment_without_the_records_anchor_is_said_as_not_anchored() {
    let l = ledger(&A);
    let root = addr(&A);
    let held = recordanchor::held(&kit_of(&l), &asked(&root, NAMES[0], &digest_of(0)), &fragment(&l.histories[1..], CHAIN, REGISTRY, &root));
    assert_eq!(held, Held::No(Miss::NotAnchored));
}

#[test]
fn an_anchor_sent_by_a_key_outside_the_lineage_is_said_as_sender_outside() {
    let l = ledger(&A);
    let root = addr(&A);
    let held = recordanchor::held(&kit_of(&l), &asked(&root, NAMES[0], &digest_of(0)), &fragment(&l.histories, CHAIN, REGISTRY, &addr(&X)));
    assert_eq!(held, Held::No(Miss::SenderOutside));
}

#[test]
fn a_cut_kit_is_unreadable_under_the_kit_laws_own_word() {
    let l = ledger(&A);
    let root = addr(&A);
    let kit = kit_of(&l);
    let f = fragment(&l.histories, CHAIN, REGISTRY, &root);
    for cut in [kit.len() / 2, 20, 0] {
        match recordanchor::held(&kit[..cut], &asked(&root, NAMES[0], &digest_of(0)), &f) {
            Held::Unread { token, .. } => assert!(token.starts_with("E_"), "cut at {cut}: {token}"),
            other => panic!("cut at {cut}: {other:?}"),
        }
    }
}

#[test]
fn when_two_records_share_a_digest_the_one_carrying_the_name_answers() {
    let d = digest_of(7);
    let l = ledger_with(&A, &[("first-name.dmg", d.clone()), ("second-name.dmg", d.clone())]);
    let root = addr(&A);
    let f = fragment(&l.histories, CHAIN, REGISTRY, &root);
    let held = recordanchor::held(&kit_of(&l), &asked(&root, "second-name.dmg", &d), &f);
    assert_eq!(held, Held::Yes { entry: hexfmt::encode(&book::entry_id(&l.histories[1])), block: BLOCK, tx: TX.to_string() });
}

#[test]
fn the_kits_own_anchor_rows_name_the_transaction_to_read() {
    let l = ledger(&A);
    let kit = recordanchor::read_kit(&kit_of(&l)).expect("reads");
    let found = recordanchor::named(&kit, &addr(&A), NAMES[3], &digest_of(3)).expect("named");
    assert_eq!(recordanchor::clues_for(&kit, &found, CHAIN), vec![TX.to_string()]);
    assert!(recordanchor::clues_for(&kit, &found, 10).is_empty());
}

#[test]
fn a_record_is_named_by_its_note_then_its_short_digest() {
    assert_eq!(recordanchor::record_name(Some("ZIKARON.dmg"), Some("f.txt"), Some(&digest_of(0))).as_deref(), Some("ZIKARON.dmg"));
    assert_eq!(recordanchor::record_name(Some("  "), Some("f.txt"), Some(&digest_of(0))).as_deref(), Some("f.txt"));
    let d = digest_of(0);
    assert_eq!(recordanchor::record_name(None, None, Some(&d)), Some(format!("0x{}", &d[2..10])));
    assert_eq!(recordanchor::record_name(None, None, Some("0x12")), None);
    let long = "x".repeat(60);
    assert_eq!(recordanchor::line_of(&long, recordanchor::NAME_CAP).chars().count(), recordanchor::NAME_CAP + 1);
    assert_eq!(recordanchor::line_of("one\ntwo", recordanchor::NAME_CAP), "one");
}

#[test]
fn a_single_file_that_does_not_read_is_rejected_under_the_path_handed_in() {
    let at = std::env::temp_dir().join(format!("zk-entries-named-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).expect("a folder");
    let bad = at.join("one.entry");
    std::fs::write(&bad, b"not a record").expect("a file");
    let rejected_as = |p: &std::path::Path| -> Vec<std::path::PathBuf> {
        let mut open = |_: &std::path::Path, b: &[u8]| -> Result<Vec<u8>, ()> { Ok(b.to_vec()) };
        let (good, bad) = zikaron_glue::recordcheck::entries_at(p, &mut open).map_err(|(f, e)| format!("{}: {e}", f.display())).expect("the file is read");
        assert!(good.is_empty());
        bad.into_iter().map(|(f, _)| f).collect()
    };
    assert_eq!(rejected_as(&bad), vec![bad.clone()], "victim: one whose rejected file is named by a path they never gave");
    #[cfg(unix)]
    {
        let link = at.join("latest");
        std::os::unix::fs::symlink(&bad, &link).expect("a link");
        assert_eq!(rejected_as(&link), vec![link.clone()], "a file handed in through a link is named by the link");
    }
    let _ = std::fs::remove_dir_all(&at);
}
