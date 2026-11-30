use app::chainpages as cp;

fn home_of(registry: &str, id: &str) -> Vec<String> {
    let at = registry.find(&format!("\"id\": \"{id}\"")).unwrap_or_else(|| panic!("the {id} component"));
    let home = &registry[at..];
    let home = &home[home.find("\"home\"").expect("its home")..];
    let home = &home[..home.find(']').expect("its home's end")];
    home.split('"').filter(|x| x.ends_with(".rs") && x.contains("/src/")).map(str::to_string).collect()
}

#[test]
fn the_chain_pages_files_carry_no_content_of_this_product() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let registry = std::fs::read_to_string(root.join("family-components.json")).expect("the component registry");
    let files = home_of(&registry, "chain-pages");
    for f in ["crates/app/src/chainpages.rs", "crates/app/src/window/chainpages.rs", "crates/zikaron-send/src/fingerprint.rs"] {
        assert!(files.iter().any(|x| x == f), "{f} is in the piece's home: {files:?}");
    }
    const NAMES: [&str; 14] = ["ground::Chain", "Standing", "own::Contract", "Contract::", "Known::", "Action::", "deploy::", "readnets::", "zikaron/2", "Sepolia", "sepolia", "Optimism", "op-mainnet", "Ethereum"];
    for f in &files {
        let code = super::code_only(&std::fs::read_to_string(root.join(f)).unwrap_or_else(|_| panic!("{f} reads")));
        for name in NAMES {
            assert!(!code.contains(name), "{f} names `{name}`");
        }
    }
}

#[test]
fn a_judgement_stands_only_over_the_very_cells_it_judged() {
    let cells = cp::blank(&["0xaa".to_string(), "0xbb".to_string()]);
    assert_eq!(cells.len(), cp::CONTRACTS + 2, "the fixed cells and one per contract");
    let j = cp::Judged { cells: cells.clone(), each: vec![true, false] };
    assert!(j.stands(&cells), "the same cells");
    for i in 0..cells.len() {
        let mut edited = cells.clone();
        edited[i].push('1');
        assert!(!j.stands(&edited), "cell {i} edited: the judgement no longer stands");
    }
}

#[test]
fn each_check_runs_once_in_order_and_the_failed_make_one_sentence() {
    let mut ran = Vec::new();
    let got = cp::each(&[3u8, 1, 2], |k| {
        ran.push(k);
        k * 10
    });
    assert_eq!(ran, vec![3, 1, 2], "each in the order given, once");
    assert_eq!(got, vec![(3, 30), (1, 10), (2, 20)]);
    assert_eq!(cp::said(&[]), None, "nothing failed, nothing said");
    assert_eq!(cp::said(&[("A".into(), "x".into()), ("C".into(), "z".into())]).as_deref(), Some("A: x \u{b7} C: z"), "one sentence, each failed one by name");
    assert!(!cp::may_next(true, false), "a failure over these cells holds the next step");
    assert!(!cp::may_next(false, true), "a check under way holds it");
    assert!(cp::may_next(false, false));
}

#[test]
fn the_count_online_takes_only_chains_read_and_up() {
    let read = |c: u64| match c {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    };
    let o = cp::Online::of(&[1, 2, 3], read);
    assert_eq!((o.chains, o.read, o.up, o.all()), (3, 2, 1, false), "a chain not read is neither read nor counted up");
    assert_eq!(cp::Online::of(&[3], read).read, 0, "nothing read yet");
    assert!(cp::Online::of(&[1], read).all());
    assert!(!cp::Online::of(&[], read).all(), "no chain is not all online");
    assert_eq!(cp::order(vec![(7, 2u8), (5, 0), (6, 1), (8, 2)], |c| c.1), vec![(5, 0), (6, 1), (7, 2), (8, 2)], "ranked, and kept in their order within a rank");
}
