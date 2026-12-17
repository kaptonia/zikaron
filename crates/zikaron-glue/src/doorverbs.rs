#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    Value,
    File,
    Out,
    Place,
}

impl Flag {
    pub fn is_path(self) -> bool {
        !matches!(self, Flag::Value)
    }
}

use Flag::{File, Out, Place, Value};

pub const HOME: [(&str, &[(&str, Flag)]); 84] = [
    ("init", &[("statement", Value)]),
    ("history", &[("file", File), ("note", Value), ("dir", Place), ("repo", Place), ("for-app", Value), ("for-identity", Value), ("for-ref", Value), ("for-seat", Value)]),
    ("grant", &[("grantee", Value), ("work", Value), ("terms", Value), ("history", Value), ("window-from", Value), ("window-to", Value), ("scope", Value), ("upstream", Value), ("supersedes", Value), ("exclusive", Value), ("terms-file", Place)]),
    ("revoke", &[("grant", Value), ("case", Value)]),
    ("annotate", &[("subject", Value), ("note", Value)]),
    ("retract", &[("subject", Value), ("note", Value)]),
    ("anchor", &[]),
    ("kit-export", &[("entry", Value), ("note", Value), ("out", Out), ("as", Value), ("to", Value), ("to-key", Value), ("originals", Value), ("since", Value), ("until", Value), ("companion", Value), ("leave-out", Value)]),
    ("kit-verify", &[("kit", Place), ("originals-to", Place), ("work", Value), ("file", Place)]),
    ("grant-package", &[("grant", Value), ("originals", Value), ("to", Value), ("out", Out)]),
    ("clean", &[("yes", Value)]),
    ("face-table", &[]),
    ("face-home", &[("chain", Value)]),
    ("face-account", &[("platform", Value), ("handle", Value), ("note", Value)]),
    ("face-key", &[("address", Value), ("role", Value), ("sig", Value), ("note", Value)]),
    ("face-name", &[("name", Value)]),
    ("face-release", &[("subject", Value)]),
    ("face-reroot", &[("to", Value)]),
    ("face-origin", &[("from", Value)]),
    ("face-joined", &[("root", Value), ("to", Value)]),
    ("auto-anchor", &[("auto", Value)]),
    ("audit-every", &[("secs", Value)]),
    ("zone-set", &[("zone", Value)]),
    ("proxy-set", &[("way", Value)]),
    ("endpoints-set", &[("endpoint", Value)]),
    ("cli-path", &[("open", Value)]),
    ("key-new", &[("mnemonic-out", Out), ("label", Value), ("role", Value)]),
    ("key-import", &[("mnemonic-file", Place), ("keystore", Place), ("keystore-passphrase-file", Place), ("role", Value), ("label", Value)]),
    ("key-list", &[("role", Value)]),
    ("key-label", &[("id", Value), ("label", Value)]),
    ("identity-switch", &[("id", Value)]),
    ("role-switch", &[("role", Value)]),
    ("vault-backup-peek", &[("file", File), ("backup-password-file", Place)]),
    ("network-choose", &[("name", Value)]),
    ("home-measure", &[]),
    ("home-cap", &[("bytes", Value)]),
    ("take-writer", &[]),
    ("ledger-fetch", &[("file", File), ("backup-password-file", Place), ("on-conflict", Value)]),
    ("adopt", &[("dir", Place)]),
    ("mirror-export", &[("out", Out)]),
    ("home-change", &[("dir", Place)]),
    ("home-move", &[("dir", Place)]),
    ("queue-entry", &[("entry", Value)]),
    ("anchor-estimate", &[]),
    ("anchor-resume", &[]),
    ("anchor-bump", &[("tx", Value), ("cap", Value)]),
    ("reconcile", &[]),
    ("tail-check", &[]),
    ("self-check", &[]),
    ("chain-list", &[]),
    ("chain-test", &CHAIN_CELLS),
    ("chain-add", &CHAIN_CELLS),
    ("chain-remove", &[("chain", Value)]),
    ("chain-move", &[("chain", Value)]),
    ("chain-bridge", &[("amount", Value), ("to-chain", Value), ("estimate", Value)]),
    ("chain-bridge-list", &[("scan", Value), ("tx", Value), ("chain", Value)]),
    ("rest-add", &[("chain", Value), ("base", Value), ("rest-key-file", Place)]),
    ("rest-remove", &[("chain", Value), ("base", Value)]),
    ("log-index-add", &[("chain", Value), ("url", Value)]),
    ("log-index-remove", &[("chain", Value), ("url", Value)]),
    ("rest-mode", &[("state", Value)]),
    ("log-asks", &[("asks", Value)]),
    ("face-consent", &[("identity", Value), ("role", Value)]),
    ("publish-set", &[("url", Value)]),
    ("publish-check", &[("kit", Place)]),
    ("kit-copies", &[]),
    ("kit-link", &[("copy", Value), ("url", Value)]),
    ("kit-drop", &[("copy", Value)]),
    ("repo-add", &[("dir", Place)]),
    ("repo-check", &[]),
    ("recheck", &[]),
    ("migrate", &[("estimate", Value)]),
    ("grants-migrate", &[]),
    ("held-import", &[("file", Place), ("dir", Place)]),
    ("held-list", &[]),
    ("held-review", &[]),
    ("held-upstream", &[("grant", Value), ("dir", Place)]),
    ("held-note", &[("grant", Value), ("note", Value), ("issuer-note", Value)]),
    ("review-every", &[("secs", Value)]),
    ("book-read", &[("address", Value), ("dir", Place)]),
    ("address-remember", &[("address", Value)]),
    ("address-forget", &[("address", Value)]),
    ("diligence", &[("address", Value), ("dir", Place), ("work", Value), ("window-from", Value), ("window-to", Value), ("snapshot", Out)]),
    ("face-reseat", &[("entry", Value)]),
];

const CHAIN_CELLS: [(&str, Flag); 9] = [("preset", Value), ("chain", Value), ("name", Value), ("from-block", Value), ("endpoint", Value), ("rest", Value), ("registry", Value), ("revocations", Value), ("book-address", Value)];

pub fn names(row: &[(&'static str, Flag)]) -> Vec<&'static str> {
    row.iter().map(|(f, _)| *f).collect()
}

pub const ADDRESSED: [(&str, &str); 1] = [("kit-verify", "kit")];

pub fn is_address(typed: &str) -> bool {
    match typed.trim().split_once("://") {
        Some((scheme, _)) => {
            let mut c = scheme.chars();
            c.next().is_some_and(|f| f.is_ascii_alphabetic()) && c.all(|x| x.is_ascii_alphanumeric() || matches!(x, '+' | '-' | '.'))
        }
        None => false,
    }
}

pub fn takes_address(verb: &str, flag: &str, value: &str) -> bool {
    ADDRESSED.contains(&(verb, flag)) && is_address(value)
}

pub fn kind(verb: &str, flag: &str) -> Option<Flag> {
    HOME.iter().find(|(v, _)| *v == verb).and_then(|(_, fl)| fl.iter().find(|(f, _)| *f == flag)).map(|(_, k)| *k)
}
