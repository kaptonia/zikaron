use std::path::PathBuf;
use zikaron_glue::anchorproofs::{beside, file_of};
use zikaron_seal::exports::{self, Kind, Why};

struct Place(PathBuf);

impl Place {
    fn new(tag: &str) -> Place {
        let d = std::env::temp_dir().join(format!("proofs-folder-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(beside(&d.join("package"))).expect("a folder beside the package");
        Place(d)
    }

    fn package(&self) -> PathBuf {
        self.0.join("package")
    }

    fn put(&self, name: &str) {
        std::fs::write(beside(&self.package()).join(name), b"{}").expect("a file in the folder");
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_folder_of_proofs_alone_goes_with_its_package() {
    let p = Place::new("alone");
    p.put(&file_of(&[0xab; 32]));
    p.put(&file_of(&[0x01; 32]));
    for kept in [None, Some(Why::Missing)] {
        let plan = exports::beside(&p.package(), kept);
        assert_eq!(plan.remove.iter().map(|i| (i.kind, i.path.clone())).collect::<Vec<_>>(), [(Kind::Proofs, beside(&p.package()).display().to_string())]);
        assert!(plan.keep.is_empty());
    }
}

#[test]
fn a_file_not_named_exactly_as_a_proof_keeps_the_folder() {
    let proof = file_of(&[0xab; 32]);
    let stem = proof.strip_suffix(".json").expect("a proof is a .json file");
    let bare = stem.strip_prefix("0x").expect("a proof is named by a 0x hash");
    let named = [
        "notes.txt".to_string(),
        "notes.json".to_string(),
        ".DS_Store".to_string(),
        format!(".{proof}"),
        format!("{bare}.json"),
        format!("0x{}.json", bare.to_uppercase()),
        format!("0x{}.json", &bare[2..]),
        format!("{stem}ab.json"),
        format!("{stem} copy.json"),
        format!("{stem}.JSON"),
        format!("{proof}.bak"),
        stem.to_string(),
    ];
    for name in &named {
        let p = Place::new("named");
        p.put(&file_of(&[0x01; 32]));
        p.put(name);
        let plan = exports::beside(&p.package(), None);
        assert!(plan.remove.is_empty(), "someone keeps {name} beside the proofs, and it would go with them");
        assert_eq!(plan.keep.iter().map(|(i, w)| (i.kind, w.clone())).collect::<Vec<_>>(), [(Kind::Proofs, Why::Foreign)], "{name}");
    }
}

#[test]
fn a_folder_named_as_a_proof_is_no_proof() {
    let p = Place::new("dir");
    let inside = beside(&p.package()).join(file_of(&[0xab; 32]));
    std::fs::create_dir(&inside).expect("a folder inside");
    std::fs::write(inside.join("mine.txt"), b"mine").expect("a file inside it");
    let plan = exports::beside(&p.package(), None);
    assert!(plan.remove.is_empty(), "what someone keeps in it would go");
    assert_eq!(plan.keep.len(), 1);
}
