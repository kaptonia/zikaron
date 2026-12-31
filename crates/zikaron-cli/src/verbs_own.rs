use crate::args::Args;
use crate::out::{self, Answer};
use crate::codes::Reason;
use crate::verbs::Need;

pub const PROGRAM: &str = "zikaron";

pub const WRITE: [&str; 5] = ["ledger", "key", "root", "seq", "prev"];

pub const KEYED_TOO: [&str; 1] = ["anchor"];

pub(crate) const ACCEPTS: [(&str, &[&str], &[&str], &[Need]); 104] = [
    ("keygen", &[], &[], &[]),
    ("init", &[], &["ledger", "key", "statement", "home"], &[Need::Flag("key"), Need::Flag("ledger")]),
    ("history", &WRITE, &["content", "mark", "toolchain", "note", "file", "dir", "repo", "for-app", "for-identity", "for-ref", "for-seat", "home"], &[Need::Flag("ledger")]),
    ("grant", &WRITE, &["grantee", "work", "terms", "history", "window-from", "window-to", "scope", "upstream", "supersedes", "exclusive", "terms-file", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("revoke", &WRITE, &["grant", "case", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("annotate", &WRITE, &["subject", "note", "home"], &[Need::Flag("ledger")]),
    ("retract", &WRITE, &["subject", "note", "home"], &[Need::Flag("ledger")]),
    ("migrate", &[], &["ledger", "key", "statement", "effective", "estimate", "home"], &[Need::Flag("ledger")]),
    ("anchor", &[], &["key", "endpoint", "form", "registry", "hash", "calldata", "wait-secs", "proxy", "rest-keys", "home", "ledger"], &[]),
    ("scan", &[], &["endpoint", "fixture", "basis", "proxy", "rest-keys", "ledger"], &[Need::AnyOf(&["ledger", "fixture", "endpoint"])]),
    ("audit", &[], &["ledger", "root", "input", "fragment", "out"], &[Need::AnyOf(&["ledger", "input"])]),
    ("check-grant", &[], &["ledger", "root", "input", "fragment", "now", "grant", "book", "notices", "endpoint", "proxy", "rest-keys"], &[Need::Flag("grant")]),
    ("chain-check", &[], &["ledger", "root", "hop", "now", "input", "fragment", "book", "notices", "endpoint", "proxy", "rest-keys"], &[]),
    ("badge", &[], &["encode", "decode"], &[Need::OneOf(&["encode", "decode"])]),
    ("kit-export", &[], &["ledger", "root", "note", "out", "entry", "file", "as", "home", "to", "to-key", "endpoint", "proxy", "rest-keys", "originals", "since", "until", "companion", "leave-out"], &[Need::Flag("ledger"), Need::Flag("out")]),
    ("kit-verify", &[], &["kit", "fragment", "originals-to", "work", "file", "home", "ledger", "key"], &[Need::Flag("kit")]),
    ("grant-package", &[], &["ledger", "home", "grant", "originals", "to", "out", "package", "originals-to", "key", "book", "fragment", "notices", "endpoint", "proxy", "rest-keys"], &[Need::OneOf(&["out", "package"])]),
    ("clean", &[], &["home", "ledger", "yes"], &[Need::OneOf(&["home", "ledger"])]),
    ("hand-over", &[], &["ledger", "out"], &[Need::Flag("ledger"), Need::Flag("out")]),
    ("take-over", &[], &["ledger", "handoff"], &[Need::Flag("ledger"), Need::Flag("handoff")]),
    ("show", &[], &["ledger", "entry", "path"], &[Need::OneOf(&["path", "entry"])]),
    ("contract", &[], &[], &[]),
    ("mcp", &[], &["rest-keys", "key-file", "endpoint", "proxy", PASSCODE_FILE], &[]),
    ("face-table", &[], &["root", "ledger", "home", "endpoint", "proxy", "rest-keys"], &[Need::OneOf(&["root", "ledger", "home"])]),
    ("face-home", &WRITE, &["chain", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-account", &WRITE, &["platform", "handle", "note", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-key", &WRITE, &["address", "role", "sig", "note", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-name", &WRITE, &["name", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-release", &WRITE, &["subject", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-reroot", &WRITE, &["to", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-origin", &WRITE, &["from", "endpoint", "proxy", "rest-keys", "home"], &[Need::Flag("ledger")]),
    ("face-joined", &[], &["root", "to", "ledger", "home", "endpoint", "proxy", "rest-keys"], &[Need::Flag("root"), Need::Flag("to")]),
    ("auto-anchor", &[], &["data", "auto", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("auto")]),
    ("audit-every", &[], &["data", "secs", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("secs")]),
    ("zone-set", &[], &["data", "zone", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("zone")]),
    ("proxy-set", &[], &["data", "way", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("way")]),
    ("endpoints-set", &[], &["data", "endpoint", "ledger", "home"], &[DATA_OR_HOME]),
    ("cli-path", &[], &["data", "open", "ledger", "home"], &[DATA_OR_HOME]),
    ("key-new", &[], &["data", "mnemonic-out", "label", "role", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("mnemonic-out")]),
    ("key-import", &[], &["data", "mnemonic-file", "keystore", "keystore-passphrase-file", "role", "label", "ledger", "home"], &[DATA_OR_HOME, Need::OneOf(&["mnemonic-file", "keystore"])]),
    ("key-list", &[], &["data", "role", "ledger", "home"], &[DATA_OR_HOME]),
    ("key-label", &[], &["data", "id", "label", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("id")]),
    ("identity-switch", &[], &["data", "id", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("id")]),
    ("role-switch", &[], &["data", "role", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("role")]),
    ("key-export", &[], &["data", "keystore-passphrase-file", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("keystore-passphrase-file"), Need::Flag("dir")]),
    ("key-delete", &[], &["data", "id", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("id")]),
    ("key-words", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("key-primary", &[], &["data", "id", "ledger", "home"], &[DATA_OR_HOME]),
    ("vault-backup-peek", &[], &["data", "file", "backup-password-file", "ledger", "home"], &[Need::Flag("file"), Need::Flag("backup-password-file")]),
    ("vault-status", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("vault-backup", &[], &["data", "backup-password-file", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("backup-password-file"), Need::Flag("dir")]),
    ("vault-reset", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("vault-reseal", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("network-choose", &[], &["data", "name", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("name")]),
    ("home-measure", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("home-cap", &[], &["data", "bytes", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("bytes")]),
    ("take-writer", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("ledger-fetch", &[], &["data", "file", "backup-password-file", "on-conflict", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("file"), Need::Flag("backup-password-file")]),
    ("adopt", &[], &["data", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("dir")]),
    ("mirror-export", &[], &["data", "out", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("out")]),
    ("home-change", &[], &["data", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("dir")]),
    ("home-move", &[], &["data", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("dir")]),
    ("queue-entry", &[], &["data", "entry", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("entry")]),
    ("anchor-estimate", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("anchor-resume", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("anchor-bump", &[], &["data", "tx", "cap", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("tx"), Need::Flag("cap")]),
    ("reconcile", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("tail-check", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("self-check", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("chain-list", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("chain-test", &[], &CHAIN_CELLS, &[DATA_OR_HOME, Need::OneOf(&["preset", "chain"])]),
    ("chain-add", &[], &CHAIN_CELLS, &[DATA_OR_HOME, Need::OneOf(&["preset", "chain"])]),
    ("chain-remove", &[], &["data", "chain", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("chain")]),
    ("chain-move", &[], &["data", "chain", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("chain")]),
    ("chain-bridge", &[], &["data", "amount", "to-chain", "estimate", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("amount")]),
    ("chain-bridge-list", &[], &["data", "scan", "tx", "chain", "ledger", "home"], &[DATA_OR_HOME]),
    ("rest-add", &[], &["data", "chain", "base", "rest-key-file", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("chain"), Need::Flag("base")]),
    ("rest-remove", &[], &["data", "chain", "base", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("chain"), Need::Flag("base")]),
    ("log-index-add", &[], &["data", "chain", "url", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("chain"), Need::Flag("url")]),
    ("log-index-remove", &[], &["data", "chain", "url", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("chain"), Need::Flag("url")]),
    ("rest-mode", &[], &["data", "state", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("state")]),
    ("log-asks", &[], &["data", "asks", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("asks")]),
    ("face-consent", &[], &["data", "identity", "role", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("identity"), Need::Flag("role")]),
    ("publish-set", &[], &["data", "url", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("url")]),
    ("publish-check", &[], &["data", "kit", "ledger", "home"], &[DATA_OR_HOME]),
    ("kit-copies", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("kit-link", &[], &["data", "copy", "url", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("copy"), Need::Flag("url")]),
    ("kit-drop", &[], &["data", "copy", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("copy")]),
    ("repo-add", &[], &["data", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("dir")]),
    ("repo-check", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("recheck", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("grants-migrate", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("held-import", &[], &["data", "file", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::OneOf(&["file", "dir"])]),
    ("held-list", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("held-review", &[], &["data", "ledger", "home"], &[DATA_OR_HOME]),
    ("held-upstream", &[], &["data", "grant", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("grant")]),
    ("held-note", &[], &["data", "grant", "note", "issuer-note", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("grant")]),
    ("review-every", &[], &["data", "secs", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("secs")]),
    ("book-read", &[], &["data", "address", "dir", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("address")]),
    ("address-remember", &[], &["data", "address", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("address")]),
    ("address-forget", &[], &["data", "address", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("address")]),
    ("diligence", &[], &["data", "address", "dir", "work", "window-from", "window-to", "snapshot", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("address")]),
    ("face-reseat", &[], &["data", "entry", "ledger", "home"], &[DATA_OR_HOME, Need::Flag("entry")]),
    (BUILD, &[], &[PASSCODE_FILE, "mnemonic-file", "mnemonic-out", "label", "name", "statement"], &[Need::Flag(PASSCODE_FILE)]),
];

pub const CHAIN_CELLS: [&str; 12] = ["data", "preset", "chain", "name", "from-block", "endpoint", "rest", "registry", "revocations", "book-address", "ledger", "home"];

pub const DATA: &str = "data";

pub const LOG_INDEX: &str = "log-index";

pub const PASSCODE_FILE: &str = "passcode-file";

pub const BUILD: &str = "vault-init";

const NO_VAULT: [&str; 2] = ["init", "vault-backup-peek"];

pub(crate) fn reads_through(flags: &[&str]) -> bool {
    flags.contains(&"endpoint") && !flags.contains(&DATA)
}

pub(crate) fn opens_vault(verb: &str, flags: &[&str]) -> bool {
    !NO_VAULT.contains(&verb) && flags.iter().any(|f| *f == "ledger" || *f == DATA) && !flags.contains(&PASSCODE_FILE)
}

const DATA_OR_HOME: Need = Need::OneOf(&[DATA, "home"]);

pub const LOCAL: [&str; 71] = [
    "auto-anchor",
    "audit-every",
    "zone-set",
    "proxy-set",
    "endpoints-set",
    "cli-path",
    "key-new",
    "key-import",
    "key-list",
    "key-label",
    "identity-switch",
    "role-switch",
    "key-export",
    "key-delete",
    "key-words",
    "key-primary",
    "vault-backup-peek",
    "vault-status",
    "vault-backup",
    "vault-reset",
    "vault-reseal",
    "network-choose",
    "home-measure",
    "home-cap",
    "take-writer",
    "ledger-fetch",
    "adopt",
    "mirror-export",
    "home-change",
    "home-move",
    "queue-entry",
    "anchor-estimate",
    "anchor-resume",
    "anchor-bump",
    "reconcile",
    "tail-check",
    "self-check",
    "chain-list",
    "chain-test",
    "chain-add",
    "chain-remove",
    "chain-move",
    "chain-bridge",
    "chain-bridge-list",
    "rest-add",
    "rest-remove",
    "log-index-add",
    "log-index-remove",
    "rest-mode",
    "log-asks",
    "face-consent",
    "publish-set",
    "publish-check",
    "kit-copies",
    "kit-link",
    "kit-drop",
    "repo-add",
    "repo-check",
    "recheck",
    "grants-migrate",
    "held-import",
    "held-list",
    "held-review",
    "held-upstream",
    "held-note",
    "review-every",
    "book-read",
    "address-remember",
    "address-forget",
    "diligence",
    "face-reseat",
];

pub const REPEATED: [(&str, &str); 36] = [
    ("anchor", "hash"),
    ("mcp", "endpoint"),
    ("grant", "endpoint"),
    ("revoke", "endpoint"),
    ("check-grant", "book"),
    ("chain-check", "book"),
    ("grant-package", "book"),
    ("check-grant", "notices"),
    ("chain-check", "notices"),
    ("grant-package", "notices"),
    ("check-grant", "endpoint"),
    ("chain-check", "endpoint"),
    ("grant-package", "endpoint"),
    ("scan", "fixture"),
    ("scan", "endpoint"),
    ("chain-check", "hop"),
    ("badge", "encode"),
    ("kit-export", "entry"),
    ("kit-export", "file"),
    ("kit-export", "endpoint"),
    ("face-table", "endpoint"),
    ("face-home", "endpoint"),
    ("face-account", "endpoint"),
    ("face-key", "endpoint"),
    ("face-name", "endpoint"),
    ("face-release", "endpoint"),
    ("face-reroot", "endpoint"),
    ("face-origin", "endpoint"),
    ("face-joined", "endpoint"),
    ("endpoints-set", "endpoint"),
    ("chain-test", "endpoint"),
    ("chain-test", "rest"),
    ("chain-add", "endpoint"),
    ("chain-add", "rest"),
    ("history", "file"),
    ("kit-export", "leave-out"),
];

pub const BY_HAND: [&str; 8] = ["key-export", "key-delete", "key-words", "key-primary", "vault-status", "vault-backup", "vault-reset", "vault-reseal"];

pub const AT_DESK: [&str; 4] = ["init", "key-words", "key-primary", "vault-reseal"];

pub const HOMED_NEEDS: [(&str, &[Need]); 3] = [("history", &[Need::OneOf(&["file", "dir", "repo"])]), ("kit-export", &[Need::Flag("out")]), ("grant-package", &[Need::Flag("out")])];

pub const ASKED: [(&str, &[Need]); 14] = [
    ("grant", &[Need::Flag("grantee"), Need::Flag("work"), Need::AnyOf(&["terms", "terms-file"])]),
    ("revoke", &[Need::Flag("grant")]),
    ("annotate", &[Need::Flag("note")]),
    ("retract", &[Need::Flag("subject")]),
    ("grant-package", &[Need::Flag("grant")]),
    ("chain-check", &[Need::Flag("hop")]),
    ("face-home", &[Need::Flag("chain")]),
    ("face-account", &[Need::Flag("platform"), Need::Flag("handle")]),
    ("face-key", &[Need::Flag("address")]),
    ("face-name", &[Need::Flag("name")]),
    ("face-release", &[Need::Flag("subject")]),
    ("face-reroot", &[Need::Flag("to")]),
    ("face-origin", &[Need::Flag("from")]),
    ("endpoints-set", &[Need::Flag("endpoint")]),
];

pub const THROUGH_HOME: [&str; 5] = ["history", "grant", "kit-export", "kit-verify", "migrate"];

pub const HOME_FLAGS: [(&str, &[&str]); 5] = [
    ("history", &["dir", "repo", "for-app", "for-identity", "for-ref", "for-seat"]),
    ("grant", &["exclusive", "terms-file"]),
    ("kit-export", &["since", "until", "companion", "leave-out"]),
    ("kit-verify", &["work", "file"]),
    ("migrate", &["estimate"]),
];

pub fn at_desk(verb: &str) -> bool {
    AT_DESK.contains(&verb)
}

pub(crate) const ALL_FLAGS: [&str; 29] = [
    "ledger", "key", "root", "seq", "prev", "statement", "content", "mark", "toolchain", "note",
    "grantee", "work", "terms", "history", "window-from", "window-to", "scope", "upstream",
    "grant", "case", "to", "effective",
    "subject", "endpoint", "form", "registry", "hash", "calldata", "wait-secs",
];

pub(crate) const MORE_FLAGS: [&str; 84] = [
    "fixture", "basis", "input", "fragment", "now", "hop", "entry",
    "path", "out", "file", "encode", "decode", "proxy", "rest-keys",
    "key-file", "home", "as", "kit", "handoff", "originals-to", "to-key", "originals",
    "package", "yes", "book", "notices", "supersedes",
    "chain", "platform", "handle", "address", "role", "sig", "name", "from",
    "data", "auto", "secs", "zone", "way", "open",
    "mnemonic-out", "label", "mnemonic-file", "keystore", "keystore-passphrase-file", "id", "dir", "backup-password-file",
    "bytes", "tx", "cap",
    "preset", "from-block", "rest", "revocations", "book-address", "base", "rest-key-file", "state", "asks", "identity", "url", "copy", "on-conflict",
    "repo", "for-app", "for-identity", "for-ref", "for-seat", "exclusive", "terms-file", "since", "until", "companion", "leave-out", "estimate", "issuer-note", "snapshot", "amount", "to-chain", "scan",
    PASSCODE_FILE, LOG_INDEX,
];

pub(crate) fn dispatch(a: &Args) -> Answer {
    match a.verb() {
        "keygen" => crate::verbs::keygen(a),
        "init" => crate::verbs::init(a),
        "history" => crate::verbs::history(a),
        "grant" => crate::verbs::grant(a),
        "revoke" => crate::verbs::revoke(a),
        "annotate" => crate::verbs::annotate(a),
        "retract" => crate::verbs::retract(a),
        "migrate" => crate::verbs::migrate(a),
        "anchor" => crate::verbs::anchor(a),
        "scan" => crate::verbs::scan(a),
        "audit" => crate::verbs::audit_verb(a),
        "check-grant" => crate::verbs::check_grant(a),
        "chain-check" => crate::verbs::chain_check(a),
        "badge" => crate::verbs::badge_verb(a),
        "kit-export" => crate::verbs::kit_export(a),
        "kit-verify" => crate::verbs::kit_verify(a),
        "grant-package" => crate::grantpack::grant_package(a),
        "clean" => crate::grantpack::clean(a),
        "hand-over" => crate::handoff::hand_over(a),
        "take-over" => crate::handoff::take_over(a),
        "show" => crate::verbs::show(a),
        "contract" => crate::verbs::contract(a),
        "mcp" => crate::mcp::serve(a, &crate::mcptools::TABLE),
        "face-table" => crate::faceverbs::face_table(a),
        "face-home" => crate::faceverbs::face_home(a),
        "face-account" => crate::faceverbs::face_account(a),
        "face-key" => crate::faceverbs::face_key(a),
        "face-name" => crate::faceverbs::face_name(a),
        "face-release" => crate::faceverbs::face_release(a),
        "face-reroot" => crate::faceverbs::face_reroot(a),
        "face-origin" => crate::faceverbs::face_origin(a),
        "face-joined" => crate::faceverbs::face_joined(a),
        "auto-anchor" => crate::deskport::by_data(a),
        "audit-every" => crate::deskport::by_data(a),
        "zone-set" => crate::deskport::by_data(a),
        "proxy-set" => crate::deskport::by_data(a),
        "endpoints-set" => crate::deskport::by_data(a),
        "cli-path" => crate::deskport::by_data(a),
        "key-new" => crate::deskport::by_data(a),
        "key-import" => crate::deskport::by_data(a),
        "key-list" => crate::deskport::by_data(a),
        "key-label" => crate::deskport::by_data(a),
        "identity-switch" => crate::deskport::by_data(a),
        "role-switch" => crate::deskport::by_data(a),
        "key-export" => crate::deskport::by_data(a),
        "key-delete" => crate::deskport::by_data(a),
        "vault-backup-peek" => crate::deskport::by_data(a),
        "vault-status" => crate::deskport::by_data(a),
        "vault-backup" => crate::deskport::by_data(a),
        "vault-reset" => crate::deskport::by_data(a),
        "network-choose" => crate::deskport::by_data(a),
        "home-measure" => crate::deskport::by_data(a),
        "home-cap" => crate::deskport::by_data(a),
        "take-writer" => crate::deskport::by_data(a),
        "ledger-fetch" => crate::deskport::by_data(a),
        "adopt" => crate::deskport::by_data(a),
        "mirror-export" => crate::deskport::by_data(a),
        "home-change" => crate::deskport::by_data(a),
        "home-move" => crate::deskport::by_data(a),
        "queue-entry" => crate::deskport::by_data(a),
        "anchor-estimate" => crate::deskport::by_data(a),
        "anchor-resume" => crate::deskport::by_data(a),
        "anchor-bump" => crate::deskport::by_data(a),
        "reconcile" => crate::deskport::by_data(a),
        "tail-check" => crate::deskport::by_data(a),
        "self-check" => crate::deskport::by_data(a),
        "chain-list" => crate::deskport::by_data(a),
        "chain-test" => crate::deskport::by_data(a),
        "chain-add" => crate::deskport::by_data(a),
        "chain-remove" => crate::deskport::by_data(a),
        "chain-move" => crate::deskport::by_data(a),
        "chain-bridge" => crate::deskport::by_data(a),
        "chain-bridge-list" => crate::deskport::by_data(a),
        "rest-add" => crate::deskport::by_data(a),
        "rest-remove" => crate::deskport::by_data(a),
        "log-index-add" => crate::deskport::by_data(a),
        "log-index-remove" => crate::deskport::by_data(a),
        "rest-mode" => crate::deskport::by_data(a),
        "log-asks" => crate::deskport::by_data(a),
        "face-consent" => crate::deskport::by_data(a),
        "publish-set" => crate::deskport::by_data(a),
        "publish-check" => crate::deskport::by_data(a),
        "kit-copies" => crate::deskport::by_data(a),
        "kit-link" => crate::deskport::by_data(a),
        "kit-drop" => crate::deskport::by_data(a),
        "repo-add" => crate::deskport::by_data(a),
        "repo-check" => crate::deskport::by_data(a),
        "recheck" => crate::deskport::by_data(a),
        "grants-migrate" => crate::deskport::by_data(a),
        "held-import" => crate::deskport::by_data(a),
        "held-list" => crate::deskport::by_data(a),
        "held-review" => crate::deskport::by_data(a),
        "held-upstream" => crate::deskport::by_data(a),
        "held-note" => crate::deskport::by_data(a),
        "review-every" => crate::deskport::by_data(a),
        "book-read" => crate::deskport::by_data(a),
        "address-remember" => crate::deskport::by_data(a),
        "address-forget" => crate::deskport::by_data(a),
        "diligence" => crate::deskport::by_data(a),
        "face-reseat" => crate::deskport::by_data(a),
        "vault-init" => crate::deskport::build(a),
        "key-words" => crate::desk::on_desktop(),
        "key-primary" => crate::desk::on_desktop(),
        "vault-reseal" => crate::desk::on_desktop(),
        other => out::misuse(Reason::Args, out::Subject::Placed { at: 1, bytes: other.len() }, out::Said::NotAVerb),
    }
}

#[cfg(test)]
mod log_index_tests {
    use super::*;

    #[test]
    fn every_verb_that_reads_the_chain_through_the_nodes_it_is_given_takes_a_log_index() {
        let mut reading = 0;
        for (verb, _, _, _) in ACCEPTS {
            let all = crate::verbs::accepts(verb, false).unwrap_or_default();
            let through = all.contains(&"endpoint") && !all.contains(&DATA);
            assert_eq!(all.contains(&LOG_INDEX), through, "{verb}: takes --log-index exactly when it reads the chain through the --endpoint nodes it is given");
            if through {
                reading += 1;
                assert!(crate::verbs::repeated(verb, LOG_INDEX), "{verb}: --log-index repeats, one a chain");
            }
        }
        assert!(reading >= 18, "the verbs reading through given nodes: {reading}");
    }
}
