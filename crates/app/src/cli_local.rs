use crate::action::{Action, Applied, ImportForm};
use crate::fault::{Fault, Known};
use crate::roles::Role;
use crate::shell::Shell;
use crate::task::{Done, Kind};
use zikaron::json::Value;
use zikaron_cli::codes::Reason;
use zikaron_cli::deskport::Misuse;
use zikaron_cli::out::Said;
use zikaron_cli::verbs_own::LOCAL;
use zikaron_glue::door::{Reply, Request};

pub const ON: &str = "on";
pub const OFF: &str = "off";

pub const SOURCE_WORDS: &str = "words";
pub const SOURCE_KEYSTORE: &str = "keystore";

mod key {
    pub const STATE: &str = "state";
    pub const SECS: &str = "secs";
    pub const WAY: &str = "way";
    pub const COUNT: &str = "count";
    pub const ROLE: &str = "role";
    pub const ID: &str = "id";
    pub const KEPT: &str = "kept";
    pub const KIND: &str = "kind";
    pub const WHY: &str = "why";
    pub const ADDRESS: &str = "address";
    pub const LABEL: &str = "label";
    pub const PATH: &str = "path";
    pub const SOURCE: &str = "source";
    pub const RESTORED: &str = "restored";
    pub const KEYS: &str = "keys";
    pub const PRIMARY: &str = "primary";
    pub const CURRENT: &str = "current";
    pub const DELETED: &str = "deleted";
    pub const LEDGER_KEPT: &str = "ledgerKept";
    pub const SUMMARY: &str = "summary";
    pub const CREATED: &str = "created";
    pub const IDENTITIES: &str = "identities";
    pub const ENTRIES: &str = "entries";
    pub const RECORDS: &str = "records";
    pub const HELD: &str = "held";
    pub const LOCKED: &str = "locked";
    pub const WRONG_COUNT: &str = "wrongCount";
    pub const NETWORK: &str = "network";
    pub const FILLED: &str = "filled";
    pub const MODE: &str = "mode";
    pub const BYTES: &str = "bytes";
    pub const LINKED: &str = "linked";
    pub const ADDED: &str = "added";
    pub const TOPPED_UP: &str = "toppedUp";
    pub const ENTRY_ID: &str = "entryId";
    pub const GAS: &str = "gas";
    pub const HOMES: &str = "homes";
    pub const ANCHORS: &str = "anchors";
    pub const MISSING: &str = "missing";
    pub const REASON: &str = "reason";
    pub const DETAIL: &str = "detail";
    pub const FACES: &str = "faces";
    pub const FILE: &str = "file";
    pub const PLACE: &str = "place";
    pub const SINK: &str = "sink";
    pub const TRACE_LINES: &str = "traceLines";
    pub const MARKS: &str = "marks";
    pub const CHAINS: &str = "chains";
    pub const CHAIN: &str = "chain";
    pub const NAME: &str = "name";
    pub const STANDING: &str = "standing";
    pub const REGISTRY: &str = "registry";
    pub const NODES: &str = "nodes";
    pub const LOG_INDEXES: &str = "logIndexes";
    pub const LOG_INDEXES_IDLE: &str = "logIndexesIdle";
    pub const QUEUED: &str = "queued";
    pub const BASE: &str = "base";
    pub const LEFT: &str = "left";
    pub const ASKS: &str = "asks";
    pub const CONSENT: &str = "consent";
    pub const URL: &str = "url";
    pub const RELINKED: &str = "relinked";
    pub const KITS: &str = "kits";
    pub const LINK: &str = "link";
    pub const SEALED: &str = "sealed";
    pub const REMOVED: &str = "removed";
    pub const HEAD: &str = "head";
    pub const GREW: &str = "grew";
    pub const CLEARED: &str = "cleared";
    pub const TOTAL: &str = "total";
    pub const DIFFER: &str = "differ";
    pub const ASIDE: &str = "aside";
    pub const CONTRACTS: &str = "contracts";
    pub const CONTRACT: &str = "contract";
    pub const VERDICT: &str = "verdict";
    pub const SERVED: &str = "served";
    pub const GRANT: &str = "grant";
    pub const RENEWED: &str = "renewed";
    pub const REFUSED: &str = "refused";
    pub const CARDS: &str = "cards";
    pub const NOW: &str = "now";
    pub const SAID: &str = "said";
    pub const FAILED: &str = "failed";
    pub const DATA: &str = "data";
    pub const REJECTED: &str = "rejected";
    pub const FROM: &str = "from";
    pub const LEVEL: &str = "level";
    pub const FILES: &str = "files";
    pub const MISSES: &str = "misses";
    pub const AUDIT: &str = "audit";
    pub const SNAPSHOT: &str = "snapshot";
    pub const STAGE: &str = "stage";
    pub const WAIT: &str = "wait";
    pub const TXS: &str = "txs";
    pub const FEE_WEI: &str = "feeWei";
    pub const REWRITTEN: &str = "rewritten";
    pub const ISSUER: &str = "issuer";
    pub const GRANTEE: &str = "grantee";
    pub const WORK: &str = "work";
    pub const WINDOW: &str = "window";
    pub const LEDGER: &str = "ledger";
    pub const STOPPED: &str = "stopped";
    pub const INDEX: &str = "index";
    pub const SEQ: &str = "seq";
    pub const CHAIN_UNREAD: &str = "chainUnread";
}

pub const TAIL_PASS: &str = "pass";
pub const TAIL_NEWER: &str = "newerElsewhere";

fn args_one<'a>(args: &'a [(String, String)], f: &str) -> Option<&'a str> {
    args.iter().find(|(k, _)| k == f).map(|(_, v)| v.as_str())
}

fn role_of(word: &str) -> Option<Role> {
    Role::ALL.into_iter().find(|r| r.as_str() == word)
}

fn whole(path: &str) -> String {
    std::path::absolute(path).map(|p| p.display().to_string()).unwrap_or_else(|_| path.to_string())
}

fn secret_of(args: &[(String, String)], f: &'static str) -> Result<crate::secret::Secret, Misuse> {
    let path = args_one(args, f).ok_or((f, Reason::Args, Said::Missing))?;
    zikaron_cli::secretfile::read(std::path::Path::new(path)).map(|s| crate::secret::Secret::of(s.expose())).map_err(|why| {
        let (reason, said) = why.reason();
        (f, reason, said)
    })
}

fn network_named(name: &str) -> Result<String, Misuse> {
    match action_of("network-choose", &[("name".to_string(), name.to_string())])? {
        Action::ChooseNetwork { name } => Ok(name),
        _ => Err(("name", Reason::Args, Said::NetworkWord)),
    }
}

pub enum Words {
    Given(crate::secret::Secret),
    Out(String),
}

pub struct Build {
    pub words: Option<Words>,
    pub label: String,
    pub network: String,
    pub statement: String,
}

pub fn build_of(args: &[(String, String)]) -> Result<Build, Misuse> {
    let one = |f: &'static str| args_one(args, f);
    let words = match (one("mnemonic-out"), one("mnemonic-file")) {
        (Some(out), None) => {
            let out = whole(out);
            if std::fs::symlink_metadata(&out).is_ok() {
                return Err(("mnemonic-out", Reason::Args, Said::SecretExists));
            }
            Some(Words::Out(out))
        }
        (None, Some(_)) => Some(Words::Given(secret_of(args, "mnemonic-file")?)),
        (None, None) => None,
        (Some(_), Some(_)) => return Err(("mnemonic-file", Reason::Args, Said::OneOf)),
    };
    let network = network_named(one("name").unwrap_or(crate::deploy::DEFAULT))?;
    Ok(Build { words, label: one("label").unwrap_or_default().to_string(), network, statement: one("statement").unwrap_or_default().to_string() })
}

pub fn action_of(verb: &str, args: &[(String, String)]) -> Result<Action, Misuse> {
    let one = |f: &'static str| args_one(args, f);
    let need = |f: &'static str| one(f).ok_or((f, Reason::Args, Said::Missing));
    let on_off = |f: &'static str| match need(f)? {
        ON => Ok(true),
        OFF => Ok(false),
        _ => Err((f, Reason::Args, Said::OnOff)),
    };
    let role = |f: &'static str| need(f).and_then(|w| role_of(w).ok_or((f, Reason::Args, Said::RoleWord)));
    let secret = |f: &'static str| -> Result<crate::secret::Secret, Misuse> {
        match zikaron_cli::secretfile::read(std::path::Path::new(need(f)?)) {
            Ok(s) => Ok(crate::secret::Secret::of(s.expose())),
            Err(why) => {
                let (reason, said) = why.reason();
                Err((f, reason, said))
            }
        }
    };
    let label = || one("label").unwrap_or_default().to_string();
    let hex32 = |f: &'static str, said: Said| -> Result<String, Misuse> {
        let raw = need(f)?;
        let bare = raw.strip_prefix("0x").unwrap_or(raw);
        if bare.len() == 64 && bare.bytes().all(|b| b.is_ascii_hexdigit()) {
            Ok(format!("0x{}", bare.to_ascii_lowercase()))
        } else {
            Err((f, Reason::Args, said))
        }
    };
    let count = |f: &'static str| -> Result<u64, Misuse> {
        let raw = need(f)?;
        let digits = raw.strip_prefix('+').unwrap_or(raw);
        match raw.parse::<u64>() {
            Ok(n) if n <= zikaron::json::MAX_INT => Ok(n),
            Ok(_) => Err((f, Reason::Args, Said::PastIntCeiling)),
            Err(_) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => Err((f, Reason::Args, Said::PastIntCeiling)),
            Err(_) => Err((f, Reason::Args, Said::NotInt)),
        }
    };
    Ok(match verb {
        "auto-anchor" => Action::SetAutoAnchor { on: on_off("auto")? },
        "audit-every" => Action::SetAuditEvery { secs: count("secs")? },
        "zone-set" => Action::SetZone { zone: crate::when::Zone::parse(need("zone")?).ok_or(("zone", Reason::Args, Said::ZoneWord))? },
        "proxy-set" => Action::SetProxy { choice: need("way")?.to_string() },
        "endpoints-set" => Action::SetEndpoints { specs: args.iter().filter(|(k, _)| k == "endpoint").map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(" ") },
        "cli-path" => match one("open") {
            None => Action::ReadCliPath,
            Some(_) => Action::SetCliPath { on: on_off("open")? },
        },
        "key-new" => {
            let out = whole(need("mnemonic-out")?);
            if std::fs::symlink_metadata(&out).is_ok() {
                return Err(("mnemonic-out", Reason::Args, Said::SecretExists));
            }
            let lands = match one("role") {
                Some(_) => Some(role("role")?),
                None => None,
            };
            Action::MakeIdentity { label: label(), role: lands, out }
        }
        "key-import" => {
            let (form, seat) = match (one("mnemonic-file"), one("keystore")) {
                (Some(_), None) => {
                    for f in ["role", "keystore-passphrase-file"] {
                        if one(f).is_some() {
                            return Err((f, Reason::Args, Said::OnlyWithKeystore));
                        }
                    }
                    (ImportForm::Words(secret("mnemonic-file")?), Role::Author)
                }
                (None, Some(path)) => (ImportForm::Keystore { path: whole(path), password: secret("keystore-passphrase-file")? }, role("role")?),
                _ => return Err(("mnemonic-file", Reason::Args, Said::OneOf)),
            };
            Action::ImportIdentity { form, seat, label: label(), network: crate::deploy::UNDECIDED.to_string() }
        }
        "key-list" => {
            if one("role").is_some() {
                role("role")?;
            }
            Action::ReadIdentities
        }
        "key-label" => Action::NameIdentity { id: need("id")?.to_string(), label: label() },
        "identity-switch" => Action::SwitchIdentity { id: need("id")?.to_string() },
        "role-switch" => Action::SwitchRole { to: role("role")? },
        "key-export" => {
            let password = secret("keystore-passphrase-file")?;
            Action::BackupKey { pin: crate::secret::Secret::default(), again: password.clone(), password, dir: whole(need("dir")?) }
        }
        "key-delete" => Action::DeleteIdentity { id: need("id")?.to_string(), pin: crate::secret::Secret::default() },
        "vault-backup-peek" => Action::PeekBackup { path: whole(need("file")?), password: secret("backup-password-file")? },
        "vault-backup" => {
            let password = secret("backup-password-file")?;
            Action::ExportBackup { pin: crate::secret::Secret::default(), again: password.clone(), password, dir: whole(need("dir")?) }
        }
        "vault-reset" => Action::ResetEmptyKeybox,
        "network-choose" => {
            let name = need("name")?;
            if name != crate::deploy::CUSTOM && crate::deploy::named(name).is_none() {
                return Err(("name", Reason::Args, Said::NetworkWord));
            }
            Action::ChooseNetwork { name: name.to_string() }
        }
        "home-change" => Action::ChangeHome { root: whole(need("dir")?) },
        "home-move" => Action::MigrateHome { to: whole(need("dir")?) },
        "home-measure" => Action::Measure,
        "home-cap" => Action::SetCap { bytes: count("bytes")? },
        "take-writer" => Action::TakeWriter,
        "ledger-fetch" => match one("on-conflict") {
            None => Action::FetchLedger { from: whole(need("file")?), password: secret("backup-password-file")? },
            Some(ASIDE) => Action::FetchAside { from: whole(need("file")?), password: secret("backup-password-file")? },
            Some(_) => return Err(("on-conflict", Reason::Args, Said::ConflictWord)),
        },
        "adopt" => Action::Adopt { dir: whole(need("dir")?) },
        "mirror-export" => Action::ExportMirror { to: whole(need("out")?) },
        "queue-entry" => Action::QueueEntry { id: hex32("entry", Said::EntryNotId)? },
        "anchor-estimate" => Action::EstimateGas { count: 0 },
        "anchor-resume" => Action::Resume,
        "anchor-bump" => {
            let tx = hex32("tx", Said::Not32)?;
            Action::BumpFee { tx, cap: count("cap")? }
        }
        "reconcile" => Action::Reconcile,
        "tail-check" => Action::CheckTail { every: true },
        "self-check" => Action::SelfCheck,
        "chain-list" => Action::ListChains,
        "chain-test" | "chain-add" => {
            let c = chain_cells(args)?;
            let at = |i: usize| c.get(i).cloned().unwrap_or_default();
            let k = crate::chainpages::CONTRACTS;
            let (name, chain, from_block, nodes, rest, log_indexes, registry, revocations, book) = (at(crate::chainpages::NAME), at(crate::chainpages::CHAIN), at(crate::chainpages::FROM), at(crate::chainpages::NODES), at(crate::chainpages::REST), at(crate::chainpages::INDEXES), at(k), at(k + 1), at(k + 2));
            if verb == "chain-test" {
                Action::CheckChain { name, chain, from_block, nodes, rest, log_indexes, registry, revocations, book }
            } else {
                Action::AddChain { name, chain, from_block, nodes, rest, log_indexes, index_cleared: false, registry, revocations, book }
            }
        }
        "chain-remove" => Action::RemoveChain { chain: need("chain")?.to_string() },
        "chain-move" => Action::MoveChain { chain: need("chain")?.to_string() },
        "chain-bridge" => Action::Bridge {
            from: None,
            to: match one("to-chain") {
                Some(_) => Some(count("to-chain")?),
                None => None,
            },
            amount: need("amount")?.to_string(),
            estimate: match one("estimate") {
                Some(_) => on_off("estimate")?,
                None => false,
            },
        },
        "chain-bridge-list" => Action::ReadBridges {
            scan: match one("scan") {
                Some(_) => on_off("scan")?,
                None => false,
            },
            find: match one("tx") {
                Some(_) => Some((count("chain")?, hex32("tx", Said::Not32)?)),
                None => None,
            },
        },
        "rest-add" => Action::AddRest {
            chain: need("chain")?.to_string(),
            base: need("base")?.to_string(),
            key: match one("rest-key-file") {
                Some(_) => secret("rest-key-file")?,
                None => crate::secret::Secret::default(),
            },
        },
        "rest-remove" => Action::RemoveRest { chain: need("chain")?.to_string(), base: need("base")?.to_string() },
        "log-index-add" => Action::AddLogIndex { chain: need("chain")?.to_string(), url: need("url")?.to_string() },
        "log-index-remove" => Action::RemoveLogIndex { chain: need("chain")?.to_string(), url: need("url")?.to_string() },
        "rest-mode" => Action::SetRestMode { on: on_off("state")? },
        "log-asks" => Action::SetLogAsks { n: count("asks")? },
        "face-consent" => Action::FaceConsent { identity: need("identity")?.trim().to_string(), role: need("role")?.trim().to_string(), pin: crate::secret::Secret::default() },
        "publish-set" => Action::SetPublish { url: need("url")?.to_string() },
        "publish-check" => Action::CheckPublished { local: one("kit").map(whole).unwrap_or_default() },
        "kit-copies" => Action::ListKits,
        "kit-link" => Action::SetKitLink { path: need("copy")?.to_string(), link: need("url")?.to_string() },
        "kit-drop" => Action::DropKitCopy { path: need("copy")?.to_string() },
        "repo-add" => Action::RegisterRepo { path: whole(need("dir")?) },
        "repo-check" => Action::CheckRepo,
        "recheck" => Action::RecheckAll,
        "history" => {
            let files: Vec<String> = args.iter().filter(|(k, _)| k == "file").map(|(_, v)| v.clone()).collect();
            let files = match (files.is_empty(), one("dir"), one("repo")) {
                (false, None, None) => files,
                (true, Some(d), None) => match crate::action::dropped_source(d) {
                    Ok((crate::anchorx::Source::Git, _)) => return Err(("dir", Reason::Args, Said::DirIsRepo)),
                    Ok((crate::anchorx::Source::Dir, _)) => vec![d.to_string()],
                    _ => return Err(("dir", Reason::Unreadable, Said::Unreadable)),
                },
                (true, None, Some(r)) => match crate::action::dropped_source(r) {
                    Ok((crate::anchorx::Source::Git, _)) => vec![r.to_string()],
                    Ok(_) => return Err(("repo", Reason::Args, Said::NotRepo)),
                    Err(_) => return Err(("repo", Reason::Unreadable, Said::Unreadable)),
                },
                (true, None, None) => return Err(("file", Reason::Args, Said::Missing)),
                _ => return Err(("file", Reason::Args, Said::OneOf)),
            };
            let cell = |f: &'static str| one(f).unwrap_or_default();
            let for_ = crate::anchorx::For::from_fields(cell("for-app"), cell("for-identity"), cell("for-ref"), cell("for-seat")).map_err(|f| for_misuse(&f, |flag| cell(flag).to_string()))?;
            Action::RecordWork { note_md: one("note").unwrap_or_default().to_string(), files, for_ }
        }
        "grant" => {
            let v = |f: &'static str| one(f).unwrap_or_default().to_string();
            Action::DraftGrant {
                draft: Box::new(crate::grantx::Draft {
                    grantee: v("grantee"),
                    work: v("work"),
                    terms: v("terms"),
                    history: v(crate::entryx::HISTORY),
                    from: v("window-from"),
                    to: v("window-to"),
                    scope_md: v("scope"),
                    upstream: v("upstream"),
                    ledger: String::new(),
                    supersedes: v("supersedes"),
                    ..Default::default()
                }),
                exclusive: match one("exclusive") {
                    None => false,
                    Some(_) => on_off("exclusive")?,
                },
                terms_file: one("terms-file").map(str::to_string),
            }
        }
        "kit-export" => {
            let (since, until) = (one("since").unwrap_or_default().trim().to_string(), one("until").unwrap_or_default().trim().to_string());
            for (f, d) in [("since", &since), ("until", &until)] {
                if !d.is_empty() && !crate::kitx::day_form(d) {
                    return Err((f, Reason::Args, Said::DayShape));
                }
            }
            if !since.is_empty() && !until.is_empty() && since > until {
                return Err(("since", Reason::Args, Said::DaysBackwards));
            }
            let leave_out: Vec<String> = args.iter().filter(|(k, _)| k == "leave-out").map(|(_, v)| v.clone()).collect();
            if !leave_out.is_empty() && one("originals").is_some_and(|o| o.trim() == "none") {
                return Err(("leave-out", Reason::Args, Said::OneOf));
            }
            let v = |f: &'static str| one(f).unwrap_or_default().to_string();
            Action::ExportKit {
                from: String::new(),
                to: String::new(),
                ids: args.iter().filter(|(k, _)| k == "entry").map(|(_, v)| v.as_str()).collect::<Vec<_>>().join("\n"),
                attach: String::new(),
                note: v("note"),
                out: v("out"),
                form: v("as"),
                recipient: v("to"),
                recipient_key: v("to-key"),
                originals: v("originals"),
                companion: match one("companion") {
                    None => crate::action::COMPANION_BY_DEFAULT,
                    Some(_) => on_off("companion")?,
                },
                since,
                until,
                leave_out,
            }
        }
        "kit-verify" => {
            let kit = one("kit").unwrap_or_default().to_string();
            let then_to = one("originals-to").unwrap_or_default().to_string();
            if zikaron_glue::doorverbs::is_address(&kit) && !then_to.trim().is_empty() {
                return Err(("originals-to", Reason::Args, Said::AddressNoOriginals));
            }
            if zikaron_glue::recordcheck::loose_at(&kit) && !then_to.trim().is_empty() {
                return Err(("originals-to", Reason::Args, Said::LooseNoOriginals));
            }
            Action::VerifyWork { path: kit, work: one("work").unwrap_or_default().to_string(), file: one("file").unwrap_or_default().to_string(), then_to }
        }
        "migrate" => match one("estimate") {
            None => Action::Upgrade,
            Some(_) if on_off("estimate")? => Action::UpgradeCost,
            Some(_) => Action::Upgrade,
        },
        "grants-migrate" => Action::MigrateGrants,
        "held-import" => match (one("file"), one("dir")) {
            (Some(f), None) => Action::ImportGrant { typed: whole(f) },
            (None, Some(d)) => Action::ImportGrantDir { dir: whole(d) },
            _ => return Err(("file", Reason::Args, Said::OneOf)),
        },
        "held-list" => Action::ListHeld,
        "held-review" => Action::ReviewVault,
        "held-upstream" => Action::SetUpstream { grant: need("grant")?.to_string(), dir: one("dir").map(whole).unwrap_or_default() },
        "held-note" => Action::NoteHeld { grant: need("grant")?.to_string(), note: one("note").unwrap_or_default().to_string(), issuer_note: one("issuer-note").unwrap_or_default().to_string() },
        "review-every" => Action::SetReviewEvery { secs: count("secs")?.to_string() },
        "book-read" | "diligence" => Action::ReadOther {
            address: need("address")?.trim().to_string(),
            dir: one("dir").map(whole).unwrap_or_default(),
            diligence: verb == "diligence",
            work: one("work").unwrap_or_default().to_string(),
            from: one("window-from").unwrap_or_default().to_string(),
            to: one("window-to").unwrap_or_default().to_string(),
            snapshot: one("snapshot").map(whole).unwrap_or_default(),
        },
        "address-remember" => Action::RememberAddress { address: need("address")?.trim().to_string() },
        "address-forget" => Action::ForgetAddress { address: need("address")?.trim().to_string() },
        "face-reseat" => Action::FaceReseat { entry: hex32("entry", Said::EntryNotId)? },
        _ => return Err(("", Reason::Args, Said::NotAVerb)),
    })
}

fn for_misuse(f: &Fault, value: impl Fn(&'static str) -> String) -> Misuse {
    let cell = |c: &str| match c {
        "app" => "for-app",
        "ref" => "for-ref",
        "seat" => "for-seat",
        _ => "for-identity",
    };
    match f.which() {
        Some(Known::ForCell) => {
            let flag = cell(f.place().unwrap_or_default());
            (flag, Reason::Args, Said::ForChar(zikaron::v2::entry::token_breaks(&value(flag)).unwrap_or(' ')))
        }
        Some(Known::FieldMissing) => (cell(f.place().unwrap_or_default()), Reason::Args, Said::Missing),
        _ => ("for-identity", Reason::Args, Said::Not20),
    }
}

pub fn recorded(ids: &[String], seqs: &[Option<u64>], ledger: &str, stopped: Option<&(usize, String, Fault)>) -> Reply {
    let rows = ids.iter().zip(seqs.iter()).map(|(id, seq)| obj(vec![(key::ENTRY_ID, word(id)), (key::SEQ, seq.map(Value::Int).unwrap_or(Value::Null))])).collect();
    let mut m = vec![(key::ENTRIES, Value::Arr(rows)), (key::LEDGER, word(ledger))];
    let Some((at, file, f)) = stopped else { return done(m) };
    m.push((key::STOPPED, obj(vec![(key::INDEX, Value::Int(*at as u64)), (key::FILE, word(file))])));
    match crate::door::refused(f) {
        Reply::Refused { code, tail, network, zh, en, .. } => {
            m.push((key::DETAIL, word(&tail)));
            Reply::Judged { answer: String::from_utf8_lossy(&zikaron::json::canon_bytes(&obj(m))).into_owned(), code, network, zh, en }
        }
        other => other,
    }
}

pub const ASIDE: &str = "aside";

fn chain_cells(args: &[(String, String)]) -> Result<Vec<String>, Misuse> {
    let one = |f: &str| args_one(args, f);
    let many = |f: &str| args.iter().filter(|(k, _)| k == f).map(|(_, v)| v.trim().to_string()).collect::<Vec<_>>();
    let mut cells = match one("preset") {
        Some(p) => match crate::deploy::of_kind(crate::deploy::Kind::Preset).find(|d| d.name == p) {
            Some(d) => crate::own::preset_cells(d),
            None => return Err(("preset", Reason::Args, Said::PresetWord)),
        },
        None => {
            let typed = one("chain").unwrap_or_default().trim().to_string();
            let mut c = vec![String::new(); crate::chainpages::CONTRACTS];
            c[crate::chainpages::CHAIN] = typed.clone();
            c.extend(crate::own::Contract::ALL.iter().map(|k| crate::own::prefilled(*k, &typed)));
            c
        }
    };
    let chain = cells[crate::chainpages::CHAIN].clone();
    let mut nodes = Vec::new();
    for e in many("endpoint") {
        let bare = match e.split_once('=') {
            Some((prefix, rest)) if !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_digit()) => {
                if prefix != chain {
                    return Err(("endpoint", Reason::Args, Said::EndpointOtherChain));
                }
                rest.to_string()
            }
            _ => e,
        };
        nodes.push(bare);
    }
    let rest = many("rest");
    let mut put = |i: usize, v: Option<String>| {
        if let Some(v) = v {
            cells[i] = v;
        }
    };
    put(crate::chainpages::NAME, one("name").map(str::to_string));
    put(crate::chainpages::FROM, one("from-block").map(str::to_string));
    put(crate::chainpages::NODES, (!nodes.is_empty()).then(|| nodes.join(" ")));
    put(crate::chainpages::REST, (!rest.is_empty()).then(|| rest.join(" ")));
    for (i, f) in ["registry", "revocations", "book-address"].into_iter().enumerate() {
        put(crate::chainpages::CONTRACTS + i, one(f).map(str::to_string));
    }
    cells[crate::chainpages::INDEXES] = crate::own::index_prefilled(&cells);
    Ok(cells)
}

pub fn row(verb: &str, shell: &Shell, q: &Request) -> Result<Action, Fault> {
    let act = action_of(verb, &q.args).map_err(|(flag, _, _)| Fault::known(Known::DoorUnread, format!("{verb} --{flag}")))?;
    filled(shell, act)
}

pub fn identity_named(shell: &Shell, given: &str) -> Result<String, Fault> {
    let g = given.trim();
    let rows = shell.identities.as_ref().map(|r| r.rows.as_slice()).unwrap_or(&[]);
    let at = |a: Option<crate::key::Address>| a.is_some_and(|a| a.hex().eq_ignore_ascii_case(g));
    let hits: Vec<&crate::identity::Row> = rows
        .iter()
        .filter(|r| r.id.eq_ignore_ascii_case(g) || (!r.label.is_empty() && r.label == g) || r.seats().into_iter().any(|s| at(r.address(s)) || at(r.current(s))))
        .collect();
    match hits.as_slice() {
        [one] => Ok(one.id.clone()),
        [] => Err(Fault::known(Known::NoIdentity, g.to_string()).worded(Some(crate::lang::Key::FaultWhatNoSuchIdentity), None)),
        many => Err(Fault::known(Known::IdentityAmbiguous, format!("{g}: {}", many.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" ")))),
    }
}

pub fn filled(shell: &Shell, act: Action) -> Result<Action, Fault> {
    Ok(match act {
        Action::EstimateGas { .. } => Action::EstimateGas { count: shell.sendable_here() },
        Action::QueueEntry { id } if shell.queue.has(&id) => return Err(Fault::known(Known::AlreadyQueued, id)),
        Action::SelfCheck if shell.home.is_none() => return Err(Fault::known(Known::NoHome, String::new())),
        Action::NameIdentity { id, label } => Action::NameIdentity { id: identity_named(shell, &id)?, label },
        Action::SwitchIdentity { id } => Action::SwitchIdentity { id: identity_named(shell, &id)? },
        Action::DeleteIdentity { id, pin } => Action::DeleteIdentity { id: identity_named(shell, &id)?, pin },
        other => other,
    })
}

pub fn writes_home(verb: &str) -> bool {
    matches!(
        verb,
        "auto-anchor"
            | "audit-every"
            | "zone-set"
            | "endpoints-set"
            | "key-new"
            | "key-import"
            | "key-label"
            | "identity-switch"
            | "role-switch"
            | "key-export"
            | "key-delete"
            | "vault-backup"
            | "vault-reset"
            | "network-choose"
            | "home-change"
            | "home-move"
            | "home-cap"
            | "take-writer"
            | "ledger-fetch"
            | "adopt"
            | "mirror-export"
            | "queue-entry"
            | "tail-check"
            | "chain-add"
            | "chain-remove"
            | "chain-bridge"
            | "chain-bridge-list"
            | "rest-add"
            | "rest-remove"
            | "log-index-add"
            | "log-index-remove"
            | "rest-mode"
            | "log-asks"
            | "publish-set"
            | "repo-add"
            | "held-import"
            | "held-upstream"
            | "held-note"
            | "review-every"
            | "address-remember"
            | "address-forget"
    )
}

pub fn names_home(verb: &str) -> bool {
    matches!(verb, "auto-anchor" | "audit-every" | "zone-set" | "endpoints-set" | "identity-switch" | "role-switch")
}

pub fn answers_first(a: &Action) -> bool {
    a.verb().is_some_and(|v| LOCAL.contains(&v))
}

fn cli_state(s: &zikaron_os::cli_path::State) -> &'static str {
    use zikaron_os::cli_path::State;
    match s {
        State::On => ON,
        State::Off => OFF,
        State::Taken(_) => "taken",
        State::Provided => "provided",
        State::InstalledWithoutPath | State::Unsupported(_) => "unsupported",
    }
}

fn obj(members: Vec<(&str, Value)>) -> Value {
    Value::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn canon(v: &Value) -> Reply {
    Reply::Done { answer: String::from_utf8_lossy(&zikaron::json::canon_bytes(v)).into_owned() }
}

fn done(members: Vec<(&str, Value)>) -> Reply {
    Reply::Done { answer: String::from_utf8_lossy(&zikaron::json::canon_bytes(&obj(members))).into_owned() }
}

fn word(x: &str) -> Value {
    Value::Str(x.to_string())
}

fn id_now(shell: &Shell) -> String {
    shell.identities.as_ref().and_then(crate::identity::now_row).map(|(r, _)| r.id).unwrap_or_default()
}

fn home_now(shell: &Shell) -> String {
    shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default()
}

pub fn keys(view: &crate::identity::Registry, primary: Option<&str>, only: Option<Role>) -> Value {
    let mut rows = Vec::new();
    for r in &view.rows {
        for seat in r.seats().into_iter().filter(|s| only.is_none_or(|o| o == *s)) {
            let current = view.current.as_ref().is_some_and(|(id, s)| *id == r.id && *s == seat);
            rows.push(obj(vec![
                (key::ADDRESS, word(&r.current(seat).map(|a| a.hex()).unwrap_or_default())),
                (key::ID, word(&r.id)),
                (key::LABEL, word(&r.label)),
                (key::ROLE, word(seat.as_str())),
                (key::PRIMARY, Value::Bool(primary.is_some_and(|p| p.eq_ignore_ascii_case(&r.id)))),
                (key::CURRENT, Value::Bool(current)),
            ]));
        }
    }
    Value::Arr(rows)
}

pub fn status(locked: bool, wrong: u64, listed: Option<Value>) -> Reply {
    let mut m = vec![(key::LOCKED, Value::Bool(locked)), (key::WRONG_COUNT, Value::Int(wrong))];
    if let Some(v) = listed {
        m.push((key::IDENTITIES, v));
    }
    done(m)
}

pub const AWAITS_TAIL: &str = "awaitsTailCheck";

pub const ROOTED: &str = "rooted";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildLeft {
    Rooted,
    TailUnchecked,
    NewerElsewhere,
}

pub fn build_left(unfetched: Option<&crate::restorex::State>) -> BuildLeft {
    match unfetched {
        None => BuildLeft::Rooted,
        Some(crate::restorex::State::Unfetched) => BuildLeft::TailUnchecked,
        Some(crate::restorex::State::NewerElsewhere { .. }) => BuildLeft::NewerElsewhere,
    }
}

pub fn built(shell: &Shell, id: &str, seats: &[(Role, crate::key::Address)], network: &str, entry: Option<&str>, left: BuildLeft, data: &std::path::Path) -> Reply {
    let mut m = made_members(shell, zikaron_cli::verbs_own::BUILD, id, seats, false);
    m.push((key::NETWORK, word(network)));
    if let Some(e) = entry {
        m.push((key::ENTRY_ID, word(e)));
    }
    let state = match left {
        BuildLeft::Rooted => ROOTED,
        BuildLeft::TailUnchecked => AWAITS_TAIL,
        BuildLeft::NewerElsewhere => TAIL_NEWER,
    };
    m.push((key::STATE, word(state)));
    m.push((key::DATA, word(&data.display().to_string())));
    done(m)
}

fn made(shell: &Shell, verb: &str, id: &str, seats: &[(Role, crate::key::Address)], restored: bool) -> Reply {
    done(made_members(shell, verb, id, seats, restored))
}

fn made_members(shell: &Shell, verb: &str, id: &str, seats: &[(Role, crate::key::Address)], restored: bool) -> Vec<(&'static str, Value)> {
    let role = shell.settings.role;
    let row = shell.identities.as_ref().and_then(|r| r.find(id));
    let address = seats.iter().find(|(s, _)| *s == role).or(seats.first()).map(|(_, a)| a.hex()).unwrap_or_default();
    let mut m = vec![
        (key::ID, word(id)),
        (key::ADDRESS, word(&address)),
        (key::ROLE, word(role.as_str())),
        (key::LABEL, word(row.map(|r| r.label.as_str()).unwrap_or_default())),
        (key::PATH, word(&home_now(shell))),
    ];
    if verb == "key-import" {
        let source = match row.map(|r| r.kind()) {
            Some(crate::identity::Kind::Words) => SOURCE_WORDS,
            _ => SOURCE_KEYSTORE,
        };
        m.push((key::SOURCE, word(source)));
        m.push((key::RESTORED, Value::Bool(restored)));
    }
    m
}

pub fn reply(shell: &Shell, verb: Option<&str>, args: &[(String, String)], got: &Applied) -> Option<Reply> {
    let verb = verb.unwrap_or_default();
    let switched = |id: &str, kept: bool| done(vec![(key::ID, word(id)), (key::ROLE, word(shell.settings.role.as_str())), (key::KEPT, Value::Bool(kept))]);
    let seated = |role: Role, kept: bool| done(vec![(key::ROLE, word(role.as_str())), (key::ID, word(&id_now(shell))), (key::KEPT, Value::Bool(kept))]);
    Some(match got {
        Applied::AutoAnchor(on) => done(vec![(key::STATE, word(if *on { ON } else { OFF }))]),
        Applied::Every(secs) => done(vec![(key::SECS, Value::Int(*secs))]),
        Applied::Zoned(z) => done(vec![(key::STATE, word(z.as_str()))]),
        Applied::ProxySet(way) => done(vec![(key::WAY, word(way))]),
        Applied::Endpoints(n) => done(vec![(key::COUNT, Value::Int(*n as u64))]),
        Applied::CliPathRead(s) => done(vec![(key::STATE, word(cli_state(s)))]),
        Applied::Seated(role) => seated(*role, false),
        Applied::SeatKept(role) => seated(*role, true),
        Applied::IdentitySwitched { id } => switched(id, false),
        Applied::IdentityKept { id } => switched(id, true),
        Applied::IdentityMade { id, seats, restored } if matches!(verb, "key-new" | "key-import") => made(shell, verb, id, seats, *restored),
        Applied::Identities(_) if verb == "key-list" => {
            let only = args_one(args, "role").and_then(role_of);
            let primary = shell.primary.as_ref().map(|(p, _)| p.as_str());
            let none = crate::identity::Registry::default();
            done(vec![(key::KEYS, keys(shell.identities.as_ref().unwrap_or(&none), primary, only))])
        }
        Applied::IdentityNamed { id, label } => done(vec![(key::ID, word(id)), (key::LABEL, word(label))]),
        Applied::IdentityDeleted { id } => {
            let kept = shell.identities.as_ref().is_some_and(|r| r.left.iter().any(|(i, _, _)| i.eq_ignore_ascii_case(id)));
            done(vec![(key::ID, word(id)), (key::DELETED, Value::Bool(true)), (key::LEDGER_KEPT, Value::Bool(kept))])
        }
        Applied::KeyboxReset => done(Vec::new()),
        Applied::NetworkChosen { name, filled } => done(vec![(key::NETWORK, word(name)), (key::FILLED, Value::Bool(*filled))]),
        Applied::Homed { root, mode } => {
            let now = home_now(shell);
            done(vec![(key::PATH, word(if now.is_empty() { root } else { &now })), (key::MODE, word(mode.as_str()))])
        }
        Applied::Migrated { root } => done(vec![(key::PATH, word(root))]),
        Applied::Capped(bytes) => done(vec![(key::BYTES, Value::Int(*bytes))]),
        Applied::AdoptedInPlace { entries, linked, label } => done(vec![(key::ENTRIES, Value::Int(*entries as u64)), (key::LINKED, Value::Int(*linked as u64)), (key::STATE, word(label))]),
        Applied::Queued { id, queued, .. } if verb == "queue-entry" => done(vec![(key::ENTRY_ID, word(id)), (key::COUNT, Value::Int(*queued as u64))]),
        Applied::Gas { count, gas, .. } if verb == "anchor-estimate" => done(vec![(key::COUNT, Value::Int(*count as u64)), (key::GAS, Value::Int(*gas))]),
        Applied::Mirrored { path, entries, added, topped_up } => done(vec![
            (key::PATH, word(path)),
            (key::ENTRIES, Value::Int(*entries as u64)),
            (key::ADDED, Value::Int(*added as u64)),
            (key::TOPPED_UP, Value::Bool(*topped_up)),
        ]),
        Applied::ChainsListed(_) => done(vec![(key::CHAINS, chains(&shell.settings))]),
        Applied::ChainRemoved { chain } => done(vec![(key::CHAIN, Value::Int(*chain))]),
        Applied::Moved { queued } => done(vec![(key::CHAIN, chain_given(args)), (key::QUEUED, Value::Int(*queued as u64))]),
        Applied::RestAdded { base } => done(vec![(key::CHAIN, chain_given(args)), (key::BASE, word(base)), (key::ADDED, Value::Bool(true))]),
        Applied::RestKeyed { base } => done(vec![(key::CHAIN, chain_given(args)), (key::BASE, word(base)), (key::ADDED, Value::Bool(false))]),
        Applied::RestRemoved { left } => done(vec![(key::CHAIN, chain_given(args)), (key::BASE, word(args_one(args, "base").unwrap_or_default())), (key::LEFT, Value::Int(*left as u64))]),
        Applied::LogIndexAdded { url, added } => done(vec![(key::CHAIN, chain_given(args)), (key::URL, word(&zikaron_net::sayable(url))), (key::ADDED, Value::Bool(*added))]),
        Applied::LogIndexRemoved { left } => done(vec![(key::CHAIN, chain_given(args)), (key::LEFT, Value::Int(*left as u64))]),
        Applied::RestMode(on) => done(vec![(key::STATE, word(if *on { ON } else { OFF }))]),
        Applied::LogAsks(n) => done(vec![(key::ASKS, Value::Int(*n))]),
        Applied::Consented { text } => done(vec![(key::CONSENT, word(text))]),
        Applied::PublishSet { url, relinked } => done(vec![(key::URL, url.as_deref().map(word).unwrap_or(Value::Null)), (key::RELINKED, Value::Int(*relinked as u64))]),
        Applied::KitsListed(_) => done(vec![(key::KITS, kits(&shell.kits_here().unwrap_or_default()))]),
        Applied::KitLinked { path, link } => done(vec![(key::PATH, word(path)), (key::LINK, link.as_deref().map(word).unwrap_or(Value::Null))]),
        Applied::KitDropped { id, dir_removed, kept } => {
            let mut ms = vec![(key::PATH, word(args_one(args, "copy").unwrap_or_default())), (key::ID, word(id)), (key::REMOVED, Value::Bool(*dir_removed))];
            if !kept.is_empty() {
                ms.push((key::KEPT, Value::Arr(kept.iter().map(|(p, why)| obj(vec![(key::KIND, word(zikaron_seal::exports::Kind::Proofs.word())), (key::PATH, word(p)), (key::WHY, word(why))])).collect())));
            }
            done(ms)
        },
        Applied::Registered { path } => done(vec![(key::PATH, word(path))]),
        Applied::Since { head, grew } => done(vec![
            (key::PATH, word(shell.settings.repo.as_ref().map(|r| r.path.as_str()).unwrap_or_default())),
            (key::HEAD, word(head)),
            (key::GREW, grew.map(|n| Value::Int(n as u64)).unwrap_or(Value::Null)),
        ]),
        Applied::FactsForgotten { had } => done(vec![(key::CLEARED, Value::Bool(*had))]),
        Applied::GrantsMigrated { count, queued, .. } => done(vec![(key::COUNT, Value::Int(*count as u64)), (key::QUEUED, Value::Int(*queued as u64))]),
        Applied::Held { ids, grant, renewed } => done(vec![(key::HELD, Value::Arr(ids.iter().map(|x| word(x)).collect())), (key::GRANT, word(grant)), (key::RENEWED, Value::Int(*renewed as u64))]),
        Applied::HeldRenewed { grant } => done(vec![(key::HELD, Value::Arr(Vec::new())), (key::GRANT, word(grant)), (key::RENEWED, Value::Int(1))]),
        Applied::HeldPartly { ids, renewed, left, .. } => held_partly(ids, *renewed, left),
        Applied::Upstream { grant } => done(vec![(key::GRANT, word(grant))]),
        Applied::HeldNoted { grant } => done(vec![(key::GRANT, word(grant))]),
        Applied::ReviewEvery(secs) => done(vec![(key::SECS, Value::Int(*secs))]),
        Applied::Booked { address, on } => done(vec![(key::ADDRESS, word(address)), (key::KEPT, Value::Bool(*on))]),
        Applied::Queued { id, queued, .. } if verb == "face-reseat" => reseated(id, args_one(args, "entry").unwrap_or_default(), *queued),
        Applied::UpgradeWalked { stage, queued, wait } => done(vec![(key::STAGE, word(stage)), (key::QUEUED, Value::Int(*queued as u64)), (key::WAIT, Value::Bool(*wait))]),
        Applied::Upgraded { stage, queued, .. } => done(vec![(key::STAGE, word(stage)), (key::QUEUED, Value::Int(*queued as u64)), (key::WAIT, Value::Bool(false))]),
        Applied::RecordedBatch { ids, stopped, .. } => shell.recorded_reply(ids, stopped.as_ref()),
        Applied::Granted { id, .. } | Applied::Recorded { id, .. } => shell.door_wrote(id),
        _ => return None,
    })
}

pub fn held_partly(ids: &[String], renewed: usize, left: &[(String, Fault)]) -> Reply {
    let rows = left
        .iter()
        .map(|(file, f)| {
            let (code, tail) = match crate::door::refused(f) {
                Reply::Refused { code, tail, .. } => (code, tail),
                other => (String::new(), format!("{other:?}")),
            };
            obj(vec![(key::FILE, word(file)), (key::REASON, word(zikaron_cli::desk::reason_word(&code))), (key::DETAIL, word(&tail))])
        })
        .collect();
    let answer = String::from_utf8_lossy(&zikaron::json::canon_bytes(&obj(vec![(key::HELD, Value::Arr(ids.iter().map(|x| word(x)).collect())), (key::RENEWED, Value::Int(renewed as u64)), (key::REFUSED, Value::Arr(rows))]))).into_owned();
    Reply::Unchecked { answer, unread: left.len() as u64 }
}

pub fn reseated(id: &str, from: &str, queued: usize) -> Reply {
    done(vec![(key::ENTRY_ID, word(id)), (key::FROM, word(from)), (key::REWRITTEN, Value::Bool(!id.eq_ignore_ascii_case(from))), (key::QUEUED, Value::Int(queued as u64))])
}

pub(crate) fn held_rows(held: &[crate::vaultx::Held], rejected: &[crate::verifyx::Rejected]) -> Reply {
    let window = |w: Option<(u64, u64)>| w.map(|(a, b)| Value::Arr(vec![Value::Int(a), Value::Int(b)])).unwrap_or(Value::Null);
    let rows = held
        .iter()
        .map(|h| obj(vec![(key::GRANT, word(&h.id)), (key::ISSUER, word(&h.author)), (key::GRANTEE, word(&h.grantee)), (key::WORK, word(&h.work)), (key::WINDOW, window(h.window))]))
        .collect();
    let bad = rejected.iter().map(|r| obj(vec![(key::FILE, word(&r.file)), (key::DETAIL, word(&r.why))])).collect();
    done(vec![(key::HELD, Value::Arr(rows)), (key::REJECTED, Value::Arr(bad))])
}

fn cards(cards: &[crate::vaultx::Card], now: Option<u64>) -> Reply {
    let rows = cards
        .iter()
        .map(|c| {
            obj(vec![
                (key::GRANT, word(&c.id)),
                (key::ISSUER, word(&c.author)),
                (key::VERDICT, word(&c.verdict)),
                (key::FAILED, Value::Arr(c.failed.iter().map(|x| word(x)).collect())),
                (key::SAID, word(&c.said)),
                (key::CHAIN_UNREAD, Value::Bool(c.chain_unread)),
            ])
        })
        .collect();
    done(vec![(key::CARDS, Value::Arr(rows)), (key::NOW, now.map(Value::Int).unwrap_or(Value::Null))])
}

fn others(r: &crate::action::OthersRead) -> Reply {
    let from = r.from.as_ref().map(|(l, p)| obj(vec![(key::LEVEL, word(l.as_str())), (key::PLACE, word(p))])).unwrap_or(Value::Null);
    let misses = r
        .misses
        .iter()
        .map(|(l, f)| {
            let (code, tail) = match crate::door::refused(f) {
                Reply::Refused { code, tail, .. } => (code, tail),
                other => (String::new(), format!("{other:?}")),
            };
            obj(vec![(key::LEVEL, word(l.as_str())), (key::REASON, word(zikaron_cli::desk::reason_word(&code))), (key::DETAIL, word(&tail))])
        })
        .collect();
    let mut m = vec![
        (key::ADDRESS, word(&r.address)),
        (key::FROM, from),
        (key::FILES, r.files.map(|n| Value::Int(n as u64)).unwrap_or(Value::Null)),
        (key::MISSES, Value::Arr(misses)),
        (key::ENTRIES, Value::Int(r.audit.entries as u64)),
        (key::LABEL, word(&r.audit.label)),
        (key::AUDIT, r.audit.value.clone()),
    ];
    if let Some((path, bytes)) = &r.snapshot {
        m.push((key::SNAPSHOT, obj(vec![(key::PATH, word(path)), (key::BYTES, Value::Int(*bytes as u64))])));
    }
    done(m)
}

fn chain_given(args: &[(String, String)]) -> Value {
    match args_one(args, "chain").map(str::trim).and_then(|c| c.parse::<u64>().ok()) {
        Some(n) => Value::Int(n),
        None => Value::Null,
    }
}

pub(crate) fn chains(settings: &crate::settings::Settings) -> Value {
    Value::Arr(
        settings
            .chains
            .iter()
            .map(|c| {
                let called = crate::readnets::called(c.chain_id, c.name.as_deref());
                obj(vec![
                    (key::CHAIN, Value::Int(c.chain_id)),
                    (key::NAME, called.name.map(Value::Str).unwrap_or(Value::Null)),
                    (key::STANDING, word(c.standing.word())),
                    (key::REGISTRY, word(&zikaron::hexfmt::encode(&c.registry))),
                    (key::NODES, Value::Int(c.nodes.len() as u64)),
                    (key::LOG_INDEXES, Value::Arr(c.log_indexes.iter().map(|u| word(&zikaron_net::sayable(u))).collect())),
                    (key::LOG_INDEXES_IDLE, Value::Arr(c.log_indexes.iter().filter(|u| !crate::chainx::log_index_in_use(c, u)).map(|u| word(&zikaron_net::sayable(u))).collect())),
                ])
            })
            .collect(),
    )
}

pub(crate) fn kits(rows: &[crate::kitsindex::Row]) -> Value {
    Value::Arr(
        rows.iter()
            .map(|r| {
                obj(vec![
                    (key::PATH, word(&r.path)),
                    (key::ID, word(&r.id)),
                    (key::CREATED, Value::Int(r.created)),
                    (key::LINK, r.link.as_deref().map(word).unwrap_or(Value::Null)),
                    (key::SEALED, Value::Bool(r.one_time.is_some())),
                ])
            })
            .collect(),
    )
}

fn verdicts(v: &crate::own::Verdicts) -> Value {
    Value::Arr(
        v.iter()
            .map(|(k, x)| {
                let mut m = vec![(key::CONTRACT, word(k.word())), (key::VERDICT, word(crate::own::verdict_kind(x)))];
                if let Some(c) = crate::own::served_chain(x) {
                    m.push((key::SERVED, Value::Int(c)));
                }
                obj(m)
            })
            .collect(),
    )
}

fn judged(shell: &Shell, record: &zikaron_seal::ground::Chain, v: &crate::own::Verdicts, then: crate::action::Then) -> Reply {
    let mut m = vec![(key::CHAIN, Value::Int(record.chain_id)), (key::CONTRACTS, verdicts(v))];
    if let Some(f) = crate::own::check_said(v) {
        return match crate::door::refused(&f) {
            Reply::Refused { code, tail, network, zh, en, .. } => {
                m.push((key::DETAIL, word(&tail)));
                Reply::Judged { answer: String::from_utf8_lossy(&zikaron::json::canon_bytes(&obj(m))).into_owned(), code, network, zh, en }
            }
            other => other,
        };
    }
    if then != crate::action::Then::Test {
        match &shell.chain_saved {
            Some(Ok(())) => {}
            Some(Err(f)) => return crate::door::refused(f),
            None => return crate::door::refused(&Fault::known(Known::OutcomeLost, Kind::ChainCheck.as_str().to_string())),
        }
        let called = crate::readnets::called(record.chain_id, record.name.as_deref());
        m.push((key::NAME, called.name.map(Value::Str).unwrap_or(Value::Null)));
        let kept = shell.settings.chain(record.chain_id).map(|c| c.log_indexes.as_slice()).unwrap_or_default();
        m.push((key::LOG_INDEXES, Value::Arr(kept.iter().map(|u| word(&zikaron_net::sayable(u))).collect())));
    }
    done(m)
}

fn summary(s: &crate::backup::Summary) -> Value {
    obj(vec![
        (key::CREATED, Value::Int(s.created)),
        (key::IDENTITIES, Value::Int(s.identities as u64)),
        (key::ENTRIES, Value::Int(s.entries as u64)),
        (key::RECORDS, Value::Int(s.records as u64)),
        (key::HELD, Value::Int(s.held as u64)),
    ])
}

pub fn landed(got: &Result<Done, Fault>) -> Option<Reply> {
    match got {
        Ok(Done::CliPath(s)) => Some(done(vec![(key::STATE, word(cli_state(s)))])),
        Ok(Done::Keystore(crate::task::Keystore::BackedUp { path, address, id, seat })) => Some(done(vec![
            (key::ADDRESS, word(&address.hex())),
            (key::ID, word(id.as_deref().unwrap_or_default())),
            (key::ROLE, word(seat.as_str())),
            (key::PATH, word(path)),
        ])),
        Ok(Done::BackupSeen { path, summary: s } | Done::BackupMade { path, summary: s }) => Some(done(vec![(key::PATH, word(path)), (key::SUMMARY, summary(s))])),
        Ok(Done::Archive { bytes, items, records, .. }) => Some(done(vec![(key::BYTES, Value::Int(*bytes)), (key::ENTRIES, Value::Int(*items as u64)), (key::RECORDS, Value::Int(*records as u64))])),
        Ok(Done::Fetched { root, entries, .. }) => Some(done(vec![(key::ENTRIES, Value::Int(*entries as u64)), (key::PATH, word(&root.display().to_string()))])),
        Ok(Done::FetchConflict { offline, fetched, .. }) => Some(crate::door::refused(&Fault::known(Known::FetchConflict, format!("here {offline} fetched {fetched}")))),
        Ok(Done::FetchedAside { aside, fetched }) => match &**fetched {
            Done::Fetched { root, entries, .. } => Some(done(vec![(key::ENTRIES, Value::Int(*entries as u64)), (key::PATH, word(&root.display().to_string())), (key::ASIDE, word(&aside.display().to_string()))])),
            _ => None,
        },
        Ok(Done::Published { url, read }) => {
            let answer = done(vec![
                (key::URL, word(url)),
                (key::TOTAL, Value::Int(read.total as u64)),
                (key::MISSING, Value::Arr(read.missing.iter().map(|m| word(m)).collect())),
                (key::DIFFER, Value::Arr(read.differ.iter().map(|m| word(m)).collect())),
            ]);
            Some(match answer {
                Reply::Done { answer } if !read.complete() => Reply::Unchecked { answer, unread: (read.missing.len() + read.differ.len()) as u64 },
                other => other,
            })
        }
        Ok(Done::Submitted { .. } | Done::Anchored { .. }) => crate::door::sent_reply(got),
        Ok(Done::BridgeTried(trial)) => Some(done(trial.face())),
        Ok(Done::Bridged(sent)) => Some(canon(&sent.face())),
        Ok(Done::Bridges { shown, found, scanned }) => {
            let (answer, unread) = crate::bridge::listed(shown, found.as_deref(), scanned);
            Some(match canon(&answer) {
                Reply::Done { answer } if unread => Reply::Unchecked { answer, unread: 1 },
                other => other,
            })
        }
        Ok(Done::Held { held, rejected }) => Some(held_rows(held, rejected)),
        Ok(Done::Reviewed { cards: c, now }) => Some(cards(c, *now)),
        Ok(Done::Others(r)) => Some(others(r)),
        Ok(Done::UpgradeCost { stage, txs, wei }) => Some(done(vec![(key::STAGE, word(stage.as_str())), (key::TXS, Value::Int(*txs as u64)), (key::FEE_WEI, word(&wei.to_string()))])),
        Ok(Done::Kit { .. }) => crate::door::kit_reply(got),
        Ok(Done::Verified(v)) => Some(crate::door::verified_reply(v)),
        Ok(Done::Reconciled { label, entries, .. }) => Some(done(vec![(key::STATE, word(label)), (key::ENTRIES, Value::Int(*entries as u64))])),
        Ok(Done::Check(r)) => Some(done(vec![
            (
                key::FACES,
                Value::Arr(r.faces.iter().map(|f| obj(vec![(key::ROLE, word(f.role)), (key::FILE, word(f.file)), (key::BYTES, Value::Int(f.bytes)), (key::PLACE, word(f.place))])).collect()),
            ),
            (key::MISSING, Value::Arr(r.missing.iter().map(|m| word(m)).collect())),
            (key::SINK, word(&r.sink)),
            (key::TRACE_LINES, r.trace_lines.map(|n| Value::Int(n as u64)).unwrap_or(Value::Null)),
            (key::MARKS, Value::Int(r.marks as u64)),
        ])),
        Ok(_) => None,
        Err(f) => Some(crate::door::refused(f)),
    }
}

pub fn landed_here(shell: &Shell, got: &Result<Done, Fault>) -> Option<Reply> {
    if let Ok(Done::ChainChecked { record, verdicts, then, .. }) = got {
        return Some(judged(shell, record, verdicts, *then));
    }
    let Ok(Done::TailChecked { checked, .. }) = got else { return landed(got) };
    let row = shell.identities.as_ref().and_then(crate::identity::now_row).map(|(r, _)| r);
    let seat_of = |root: &std::path::Path| row.as_ref().and_then(|r| r.seats().into_iter().find(|s| r.home(*s).is_some_and(|h| crate::home::same_place(&h, root)))).map(|s| s.as_str()).unwrap_or_default();
    Some(tails(checked, seat_of))
}

type Checked = (std::path::PathBuf, Result<crate::restorex::Tail, Fault>, Option<crate::restorex::On>);

pub fn tails(checked: &[Checked], seat_of: impl Fn(&std::path::Path) -> &'static str) -> Reply {
    let homes = checked
        .iter()
        .map(|(root, tail, _)| {
            let mut m = vec![(key::ROLE, word(seat_of(root))), (key::PATH, word(&root.display().to_string()))];
            match tail {
                Ok(crate::restorex::Tail::Pass { anchors }) => m.extend([(key::STATE, word(TAIL_PASS)), (key::ANCHORS, Value::Int(*anchors as u64)), (key::MISSING, Value::Int(0))]),
                Ok(crate::restorex::Tail::NewerElsewhere { missing, anchors, .. }) => m.extend([(key::STATE, word(TAIL_NEWER)), (key::ANCHORS, Value::Int(*anchors as u64)), (key::MISSING, Value::Int(*missing as u64))]),
                Err(f) => {
                    let (code, tail) = match crate::door::refused(f) {
                        Reply::Refused { code, tail, .. } => (code, tail),
                        other => (String::new(), format!("{other:?}")),
                    };
                    m.extend([(key::REASON, word(zikaron_cli::desk::reason_word(&code))), (key::DETAIL, word(&tail))]);
                }
            }
            obj(m)
        })
        .collect();
    let unread = checked.iter().filter(|(_, tail, _)| tail.is_err()).count() as u64;
    match done(vec![(key::HOMES, Value::Arr(homes))]) {
        Reply::Done { answer } if unread > 0 => Reply::Unchecked { answer, unread },
        other => other,
    }
}

pub fn offered(got: &Result<Done, Fault>) -> bool {
    matches!(got, Ok(Done::Anchored { stuck: Some(_), confirmed: false, voided: false, .. }))
}

pub fn met_at_boot(act: &Action, booted: &[crate::task::Outcome]) -> Option<Reply> {
    let o = booted.iter().rev().find(|o| o.kind == Kind::Anchor && !o.stale)?;
    match act {
        Action::Resume => crate::door::sent_reply(&o.result),
        Action::BumpFee { .. } if !offered(&o.result) => crate::door::sent_reply(&o.result),
        _ => None,
    }
}

pub fn resumed(got: Applied) -> Applied {
    match got {
        Applied::Resumed(Ok(())) => Applied::Started(Kind::Anchor),
        Applied::Resumed(Err(f)) => Applied::Trouble(f),
        other => other,
    }
}

pub fn back_said(k: Kind) -> bool {
    crate::landing::goes_back(k, crate::landing::Back::Said)
}

pub fn back_vault(k: Kind) -> bool {
    crate::landing::goes_back(k, crate::landing::Back::Vault)
}

pub fn back_gate(k: Kind) -> bool {
    crate::landing::goes_back(k, crate::landing::Back::Gate)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("zk-cli-local-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        d
    }

    fn secret_at(dir: &std::path::Path, name: &str, text: &str) -> String {
        let p = dir.join(name);
        zikaron_cli::secretfile::put_after(&p, || Ok::<_, ()>(((), text.as_bytes().to_vec()))).expect("owner-only");
        p.display().to_string()
    }

    #[test]
    fn every_local_verb_is_its_action_or_answered_on_the_command_line() {
        let d = scratch("verbs");
        let pass = secret_at(&d, "pass", "a long backup password\n");
        let words = secret_at(&d, "words", "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about\n");
        let out = d.join("words-out").display().to_string();
        let dir = d.display().to_string();
        let samples: Vec<(&str, Vec<(String, String)>)> = vec![
            ("auto-anchor", a(&[("auto", "on")])),
            ("audit-every", a(&[("secs", "60")])),
            ("zone-set", a(&[("zone", "utc")])),
            ("proxy-set", a(&[("way", "none")])),
            ("endpoints-set", a(&[("endpoint", "1=http://127.0.0.1:1")])),
            ("cli-path", a(&[])),
            ("key-new", a(&[("mnemonic-out", &out)])),
            ("key-import", a(&[("mnemonic-file", &words)])),
            ("key-list", a(&[])),
            ("key-label", a(&[("id", "x"), ("label", "y")])),
            ("identity-switch", a(&[("id", "x")])),
            ("role-switch", a(&[("role", "grantee")])),
            ("key-export", a(&[("keystore-passphrase-file", &pass), ("dir", &dir)])),
            ("key-delete", a(&[("id", "x")])),
            ("vault-backup-peek", a(&[("file", &out), ("backup-password-file", &pass)])),
            ("vault-backup", a(&[("backup-password-file", &pass), ("dir", &dir)])),
            ("vault-reset", a(&[])),
            ("network-choose", a(&[("name", "custom")])),
            ("home-measure", a(&[])),
            ("home-cap", a(&[("bytes", "1")])),
            ("take-writer", a(&[])),
            ("ledger-fetch", a(&[("file", &out), ("backup-password-file", &pass)])),
            ("adopt", a(&[("dir", &dir)])),
            ("mirror-export", a(&[("out", &dir)])),
            ("home-change", a(&[("dir", &dir)])),
            ("home-move", a(&[("dir", &dir)])),
            ("queue-entry", a(&[("entry", &format!("0x{}", "ab".repeat(32)))])),
            ("anchor-estimate", a(&[])),
            ("anchor-resume", a(&[])),
            ("anchor-bump", a(&[("tx", &format!("0x{}", "cd".repeat(32))), ("cap", "1")])),
            ("reconcile", a(&[])),
            ("tail-check", a(&[])),
            ("self-check", a(&[])),
            ("chain-list", a(&[])),
            ("chain-test", a(&[("chain", "31338"), ("endpoint", "http://127.0.0.1:1")])),
            ("chain-add", a(&[("preset", "op-mainnet")])),
            ("chain-remove", a(&[("chain", "10")])),
            ("chain-move", a(&[("chain", "10")])),
            ("chain-bridge", a(&[("amount", "0.1")])),
            ("chain-bridge-list", a(&[])),
            ("rest-add", a(&[("chain", "10"), ("base", "https://api.example.org/v2/api"), ("rest-key-file", &pass)])),
            ("rest-remove", a(&[("chain", "10"), ("base", "https://api.example.org/v2/api")])),
            ("log-index-add", a(&[("chain", "10"), ("url", "https://logs.example.org/optimism")])),
            ("log-index-remove", a(&[("chain", "10"), ("url", "https://logs.example.org/optimism")])),
            ("rest-mode", a(&[("state", "on")])),
            ("log-asks", a(&[("asks", "3")])),
            ("face-consent", a(&[("identity", "0xabababababababababababababababababababab"), ("role", "reviewer")])),
            ("publish-set", a(&[("url", "https://records.example.org/")])),
            ("publish-check", a(&[])),
            ("kit-copies", a(&[])),
            ("kit-link", a(&[("copy", "/k"), ("url", "")])),
            ("kit-drop", a(&[("copy", "/k")])),
            ("repo-add", a(&[("dir", &dir)])),
            ("repo-check", a(&[])),
            ("recheck", a(&[])),
            ("grants-migrate", a(&[])),
            ("held-import", a(&[("dir", &dir)])),
            ("held-list", a(&[])),
            ("held-review", a(&[])),
            ("held-upstream", a(&[("grant", &format!("0x{}", "AB".repeat(32)))])),
            ("held-note", a(&[("grant", &format!("0x{}", "ab".repeat(32))), ("note", "n")])),
            ("review-every", a(&[("secs", "60")])),
            ("book-read", a(&[("address", "0xabababababababababababababababababababab")])),
            ("address-remember", a(&[("address", "0xabababababababababababababababababababab")])),
            ("address-forget", a(&[("address", "0xabababababababababababababababababababab")])),
            ("diligence", a(&[("address", "0xabababababababababababababababababababab")])),
            ("face-reseat", a(&[("entry", &format!("0x{}", "ab".repeat(32)))])),
        ];
        let named: Vec<&str> = samples.iter().map(|(v, _)| *v).collect();
        let unacted: Vec<&str> = LOCAL.iter().copied().filter(|v| !named.contains(v)).collect();
        assert_eq!(unacted, ["key-words", "key-primary", "vault-status", "vault-reseal"], "the verbs the command line answers itself");
        for (v, args) in samples {
            let act = action_of(v, &args).unwrap_or_else(|m| panic!("{v}: {m:?}"));
            assert_eq!(act.verb(), Some(v), "{v} names the action whose verb it is");
            assert_eq!(act.writes_ledger(), matches!(v, "anchor-bump" | "grants-migrate" | "face-reseat"), "{v}: only a resend and the two that re-sign what the ledger holds write, as the desktop's own do");
            assert!(answers_first(&act));
        }
        for v in ["key-words", "key-primary", "vault-reseal", "vault-status"] {
            assert_eq!(action_of(v, &[]).err().map(|(_, _, s)| s), Some(Said::NotAVerb), "{v}: no action is made for it");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn each_flag_is_read_by_its_one_rule_and_the_rest_left_to_the_action() {
        let bad = |v: &str, xs: &[(&str, &str)]| action_of(v, &a(xs)).err();
        assert_eq!(action_of("auto-anchor", &a(&[("auto", "off")])), Ok(Action::SetAutoAnchor { on: false }));
        assert_eq!(bad("auto-anchor", &[("auto", "yes")]), Some(("auto", Reason::Args, Said::OnOff)));
        assert_eq!(bad("auto-anchor", &[]), Some(("auto", Reason::Args, Said::Missing)));
        assert_eq!(action_of("audit-every", &a(&[("secs", "0")])), Ok(Action::SetAuditEvery { secs: 0 }));
        assert_eq!(action_of("audit-every", &a(&[("secs", "9007199254740991")])), Ok(Action::SetAuditEvery { secs: zikaron::json::MAX_INT }));
        assert_eq!(bad("audit-every", &[("secs", "9007199254740992")]), Some(("secs", Reason::Args, Said::PastIntCeiling)));
        assert_eq!(bad("audit-every", &[("secs", "18446744073709551616")]), Some(("secs", Reason::Args, Said::PastIntCeiling)));
        assert_eq!(bad("audit-every", &[("secs", "-1")]), Some(("secs", Reason::Args, Said::NotInt)));
        assert_eq!(bad("audit-every", &[("secs", "an hour")]), Some(("secs", Reason::Args, Said::NotInt)));
        assert_eq!(action_of("zone-set", &a(&[("zone", "system")])), Ok(Action::SetZone { zone: crate::when::Zone::System }));
        assert_eq!(bad("zone-set", &[("zone", "UTC")]), Some(("zone", Reason::Args, Said::ZoneWord)));
        assert_eq!(action_of("proxy-set", &a(&[("way", "not a proxy")])), Ok(Action::SetProxy { choice: "not a proxy".into() }), "the action judges the way");
        assert_eq!(
            action_of("endpoints-set", &a(&[("endpoint", "1=http://a"), ("endpoint", "1=http://b"), ("endpoint", "x")])),
            Ok(Action::SetEndpoints { specs: "1=http://a 1=http://b x".into() }),
            "the action judges each node"
        );
        assert_eq!(action_of("endpoints-set", &a(&[])), Ok(Action::SetEndpoints { specs: String::new() }));
        assert_eq!(action_of("cli-path", &a(&[("open", "on")])), Ok(Action::SetCliPath { on: true }));
        assert_eq!(bad("cli-path", &[("open", "maybe")]), Some(("open", Reason::Args, Said::OnOff)));
        assert_eq!(action_of("role-switch", &a(&[("role", "author")])), Ok(Action::SwitchRole { to: Role::Author }));
        assert_eq!(bad("role-switch", &[("role", "Author")]), Some(("role", Reason::Args, Said::RoleWord)));
        assert_eq!(bad("key-list", &[("role", "judge")]), Some(("role", Reason::Args, Said::RoleWord)));
        assert_eq!(bad("key-new", &[]), Some(("mnemonic-out", Reason::Args, Said::Missing)));
        assert_eq!(bad("key-new", &[("mnemonic-out", "/nowhere/zk-words"), ("role", "nobody")]), Some(("role", Reason::Args, Said::RoleWord)));
        assert_eq!(bad("key-import", &[]), Some(("mnemonic-file", Reason::Args, Said::OneOf)));
        assert_eq!(bad("key-import", &[("mnemonic-file", "/a"), ("keystore", "/b")]), Some(("mnemonic-file", Reason::Args, Said::OneOf)));
        assert_eq!(bad("key-import", &[("mnemonic-file", "/a"), ("role", "author")]), Some(("role", Reason::Args, Said::OnlyWithKeystore)));
        assert_eq!(bad("key-import", &[("mnemonic-file", "/a"), ("keystore-passphrase-file", "/p")]), Some(("keystore-passphrase-file", Reason::Args, Said::OnlyWithKeystore)));
        assert_eq!(bad("key-import", &[("keystore", "/k"), ("role", "author")]), Some(("keystore-passphrase-file", Reason::Args, Said::Missing)));
        assert_eq!(bad("key-import", &[("mnemonic-file", "/nowhere/words")]), Some(("mnemonic-file", Reason::Unreadable, Said::Unreadable)));
        assert_eq!(action_of("home-cap", &a(&[("bytes", "9007199254740991")])), Ok(Action::SetCap { bytes: zikaron::json::MAX_INT }));
        assert_eq!(action_of("home-cap", &a(&[("bytes", "0")])), Ok(Action::SetCap { bytes: 0 }), "the action judges zero");
        assert_eq!(bad("home-cap", &[("bytes", "9007199254740992")]), Some(("bytes", Reason::Args, Said::PastIntCeiling)));
        assert_eq!(bad("home-cap", &[("bytes", "1e6")]), Some(("bytes", Reason::Args, Said::NotInt)));
        assert_eq!(bad("home-cap", &[]), Some(("bytes", Reason::Args, Said::Missing)));
        assert_eq!(bad("network-choose", &[]), Some(("name", Reason::Args, Said::Missing)));
        assert_eq!(bad("network-choose", &[("name", "nowhere")]), Some(("name", Reason::Args, Said::NetworkWord)), "a name off the table and not custom is misuse");
        assert_eq!(action_of("network-choose", &a(&[("name", crate::deploy::CUSTOM)])), Ok(Action::ChooseNetwork { name: crate::deploy::CUSTOM.into() }));
        for d in crate::deploy::KNOWN {
            assert_eq!(action_of("network-choose", &a(&[("name", d.name)])), Ok(Action::ChooseNetwork { name: d.name.into() }), "{}", d.name);
        }
        let hex = |b: &str| format!("0x{}", b.repeat(32));
        assert_eq!(action_of("queue-entry", &a(&[("entry", &hex("AB"))])), Ok(Action::QueueEntry { id: hex("ab") }), "one spelling of an entry id");
        assert_eq!(action_of("queue-entry", &a(&[("entry", &"ab".repeat(32))])), Ok(Action::QueueEntry { id: hex("ab") }));
        assert_eq!(bad("queue-entry", &[("entry", "0x12")]), Some(("entry", Reason::Args, Said::EntryNotId)));
        assert_eq!(bad("queue-entry", &[]), Some(("entry", Reason::Args, Said::Missing)));
        assert_eq!(action_of("anchor-bump", &a(&[("tx", &hex("Ef")), ("cap", "9007199254740991")])), Ok(Action::BumpFee { tx: hex("ef"), cap: zikaron::json::MAX_INT }));
        assert_eq!(bad("anchor-bump", &[("tx", &hex("ef"))]), Some(("cap", Reason::Args, Said::Missing)));
        assert_eq!(bad("anchor-bump", &[("tx", &hex("ef")), ("cap", "9007199254740992")]), Some(("cap", Reason::Args, Said::PastIntCeiling)));
        assert_eq!(bad("anchor-bump", &[("tx", &hex("ef")), ("cap", "a lot")]), Some(("cap", Reason::Args, Said::NotInt)));
        assert_eq!(bad("anchor-bump", &[("tx", &format!("0x{}", "zz".repeat(32))), ("cap", "1")]), Some(("tx", Reason::Args, Said::Not32)));
        assert_eq!(bad("anchor-bump", &[("tx", "0xef"), ("cap", "1")]), Some(("tx", Reason::Args, Said::Not32)));
        assert_eq!(bad("anchor-bump", &[("cap", "1")]), Some(("tx", Reason::Args, Said::Missing)));
        assert_eq!(action_of("tail-check", &a(&[])), Ok(Action::CheckTail { every: true }), "every role's home, not only the ones marked");
        assert_eq!(bad("ledger-fetch", &[("file", "/b")]), Some(("backup-password-file", Reason::Args, Said::Missing)));
        assert_eq!(bad("ledger-fetch", &[("backup-password-file", "/p")]), Some(("file", Reason::Args, Said::Missing)));
        for v in ["home-change", "home-move", "adopt"] {
            assert_eq!(bad(v, &[]), Some(("dir", Reason::Args, Said::Missing)), "{v}");
        }
        assert_eq!(bad("mirror-export", &[]), Some(("out", Reason::Args, Said::Missing)));
        match action_of("home-move", &a(&[("dir", "rel")])) {
            Ok(Action::MigrateHome { to }) => assert!(std::path::Path::new(&to).is_absolute(), "{to}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(bad("key-nothing", &[]), Some(("", Reason::Args, Said::NotAVerb)), "not one of these verbs");
        let cells = |xs: &[(&str, &str)]| match action_of("chain-add", &a(xs)) {
            Ok(Action::AddChain { chain, nodes, rest, registry, from_block, .. }) => (chain, nodes, rest, registry, from_block),
            other => panic!("{other:?}"),
        };
        let op = crate::deploy::of_kind(crate::deploy::Kind::Preset).next().expect("a preset");
        let (chain, nodes, _, registry, from) = cells(&[("preset", op.name)]);
        assert_eq!((chain, nodes, from), (op.chain_id.to_string(), op.nodes.join("\n"), op.from_block.to_string()), "a preset fills its cells");
        assert_eq!(registry, crate::own::Contract::Registry.table(op.chain_id).map(|x| x.hex()).unwrap_or_default());
        let (_, nodes, _, _, _) = cells(&[("preset", op.name), ("endpoint", "http://127.0.0.1:1")]);
        assert_eq!(nodes, "http://127.0.0.1:1", "a node given takes the preset's place");
        let index = |xs: &[(&str, &str)]| match action_of("chain-add", &a(xs)) {
            Ok(Action::AddChain { log_indexes, .. }) => log_indexes,
            other => panic!("{other:?}"),
        };
        let given = op.log_indexes.join(" ");
        assert_eq!(index(&[("preset", op.name)]), given, "a preset brings its log index");
        assert_eq!(index(&[("preset", op.name), ("endpoint", "http://127.0.0.1:1")]), "", "none beside a node on this machine alone");
        assert_eq!(index(&[("chain", &op.chain_id.to_string()), ("endpoint", "https://own.example")]), given, "a known chain on the owner's own public node takes it");
        assert_eq!(index(&[("chain", "42"), ("endpoint", "https://own.example")]), "", "a chain off the table takes none");
        let (_, nodes, rest, _, _) = cells(&[("chain", "42"), ("endpoint", "42=http://a"), ("endpoint", "http://b"), ("rest", "https://r")]);
        assert_eq!((nodes.as_str(), rest.as_str()), ("http://a http://b", "https://r"), "this chain's own prefix, or none");
        assert_eq!(bad("chain-add", &[("chain", "42"), ("endpoint", "43=http://a")]), Some(("endpoint", Reason::Args, Said::EndpointOtherChain)));
        assert_eq!(bad("chain-test", &[("preset", "arbitrum-one")]), Some(("preset", Reason::Args, Said::PresetWord)), "a legacy row is no preset");
        for test in ["sepolia", "op-sepolia"] {
            assert_eq!(bad("chain-add", &[("preset", test)]), Some(("preset", Reason::Args, Said::PresetWord)), "{test}: a test row is no preset");
        }
        assert!(matches!(action_of("chain-bridge", &a(&[("amount", "0.1"), ("to-chain", "11155420"), ("estimate", "on")])), Ok(Action::Bridge { from: None, to: Some(11_155_420), estimate: true, ref amount }) if amount == "0.1"));
        assert_eq!(bad("chain-bridge", &[]), Some(("amount", Reason::Args, Said::Missing)));
        assert_eq!(bad("chain-bridge", &[("amount", "1"), ("estimate", "maybe")]), Some(("estimate", Reason::Args, Said::OnOff)));
        assert_eq!(bad("chain-bridge-list", &[("tx", &*format!("0x{}", "ab".repeat(32)))]), Some(("chain", Reason::Args, Said::Missing)), "a hash is found on a named chain");
        assert_eq!(bad("chain-bridge-list", &[("chain", "1"), ("tx", "0xab")]), Some(("tx", Reason::Args, Said::Not32)));
        assert!(matches!(action_of("chain-bridge-list", &a(&[("scan", "on")])), Ok(Action::ReadBridges { scan: true, find: None })));
        let (_, _, _, registry, _) = cells(&[("chain", "424242")]);
        assert_eq!(registry, crate::own::prefilled(crate::own::Contract::Registry, ""), "a chain off the table takes the addresses prefilled");
        assert_eq!(bad("rest-mode", &[("state", "yes")]), Some(("state", Reason::Args, Said::OnOff)));
        assert_eq!(bad("log-asks", &[("asks", "-1")]), Some(("asks", Reason::Args, Said::NotInt)));
        assert_eq!(bad("face-consent", &[("role", "reviewer")]), Some(("identity", Reason::Args, Said::Missing)));
        assert!(matches!(action_of("face-consent", &a(&[("identity", "x"), ("role", "r")])), Ok(Action::FaceConsent { pin, .. }) if pin.is_empty()), "the command line gives no passcode");
        assert!(matches!(action_of("ledger-fetch", &a(&[("file", "/b"), ("backup-password-file", "/nowhere/p"), ("on-conflict", "replace")])), Err(("on-conflict", Reason::Args, Said::ConflictWord))));
        match action_of("repo-add", &a(&[("dir", "rel")])) {
            Ok(Action::RegisterRepo { path }) => assert!(std::path::Path::new(&path).is_absolute(), "{path}"),
            other => panic!("{other:?}"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_secret_file_is_read_only_owner_only_and_a_words_file_already_there_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let d = scratch("secret");
        let open = secret_at(&d, "open", "hunter2-backup-password\n");
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o644)).expect("open to others");
        let got = action_of("vault-backup", &a(&[("backup-password-file", &open), ("dir", "/tmp")])).err();
        assert_eq!(got, Some(("backup-password-file", Reason::Key, Said::SecretFileOpen)));
        assert!(!format!("{got:?}").contains("hunter2"));
        let there = secret_at(&d, "there", "x");
        assert_eq!(action_of("key-new", &a(&[("mnemonic-out", &there)])).err(), Some(("mnemonic-out", Reason::Args, Said::SecretExists)));
        let pass = secret_at(&d, "pass", "hunter2-backup-password\n");
        match action_of("vault-backup", &a(&[("backup-password-file", &pass), ("dir", "rel")])) {
            Ok(Action::ExportBackup { password, again, dir, pin }) => {
                assert_eq!((password.expose(), again.expose()), ("hunter2-backup-password", "hunter2-backup-password"), "one line end off; typed once");
                assert!(std::path::Path::new(&dir).is_absolute() && pin.is_empty(), "{dir}");
            }
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn one_answer_for_each_landing() {
        let got = |r: Option<Reply>| match r {
            Some(Reply::Done { answer }) => answer,
            other => panic!("{other:?}"),
        };
        assert_eq!(got(landed(&Ok(Done::CliPath(zikaron_os::cli_path::State::On)))), r#"{"state":"on"}"#);
        assert!(matches!(landed(&Err(Fault::known(Known::CliPathTaken, "x".to_string()))), Some(Reply::Refused { code, .. }) if code == Known::CliPathTaken.as_str()));
        let s = crate::backup::Summary { created: 7, identities: 1, entries: 2, records: 3, held: 0 };
        let shape = r#"{"path":"/b","summary":{"created":7,"entries":2,"held":0,"identities":1,"records":3}}"#;
        assert_eq!(got(landed(&Ok(Done::BackupMade { path: "/b".into(), summary: s.clone() }))), shape);
        assert_eq!(got(landed(&Ok(Done::BackupSeen { path: "/b".into(), summary: s }))), shape);
        let address = crate::key::Address([0x11; 20]);
        let ks = Done::Keystore(crate::task::Keystore::BackedUp { path: "/k.json".into(), address, id: Some("i".into()), seat: Role::Grantee });
        assert_eq!(got(landed(&Ok(ks))), format!(r#"{{"address":"{}","id":"i","path":"/k.json","role":"grantee"}}"#, address.hex()));
        let fetched = Done::Fetched { root: "/h".into(), landed: 2, entries: 3, tail: crate::restorex::Tail::Pass { anchors: 0 }, from: None, on: None };
        assert_eq!(got(landed(&Ok(fetched))), r#"{"entries":3,"path":"/h"}"#);
        let clash = Done::FetchConflict { root: "/h".into(), offline: 1, fetched: 4, rows: Vec::new() };
        assert!(matches!(landed(&Ok(clash)), Some(Reply::Refused { code, tail, .. }) if code == Known::FetchConflict.as_str() && tail == "here 1 fetched 4"), "refused by name with the counts, never set aside");
        let published = |missing: Vec<String>, differ: Vec<String>| Done::Published { url: "https://r/".into(), read: crate::fetchx::Published { total: 3, missing, differ } };
        assert_eq!(got(landed(&Ok(published(Vec::new(), Vec::new())))), r#"{"differ":[],"missing":[],"total":3,"url":"https://r/"}"#);
        match landed(&Ok(published(vec!["a".into()], vec!["manifest.json".into()]))) {
            Some(Reply::Unchecked { answer, unread }) => {
                assert_eq!((answer.as_str(), unread), (r#"{"differ":["manifest.json"],"missing":["a"],"total":3,"url":"https://r/"}"#, 2));
                let a = zikaron_cli::desk::answer_of(Reply::Unchecked { answer, unread }, "publish-check", "");
                assert_eq!(a.exit, zikaron_cli::codes::Exit::Unanswered, "read, and not passed");
            }
            other => panic!("{other:?}"),
        }
        let aside = Done::FetchedAside { aside: "/m/aside-homes/1".into(), fetched: Box::new(Done::Fetched { root: "/h".into(), landed: 2, entries: 3, tail: crate::restorex::Tail::Pass { anchors: 0 }, from: None, on: None }) };
        assert_eq!(got(landed(&Ok(aside))), r#"{"aside":"/m/aside-homes/1","entries":3,"path":"/h"}"#);
        assert!(landed(&Ok(Done::Vault(crate::task::Vault::Opened))).is_none(), "not one of these landings");
        assert_eq!(keys(&crate::identity::Registry::default(), None, None), Value::Arr(Vec::new()));
        assert_eq!(got(Some(status(true, 5, None))), r#"{"locked":true,"wrongCount":5}"#);
        assert_eq!(got(landed(&Ok(Done::Reconciled { label: "COMPLETE".into(), complete: true, entries: 4 }))), r#"{"entries":4,"state":"COMPLETE"}"#);
        let tx = format!("0x{}", "01".repeat(32));
        let anchored = |state: &str, unbumped: Option<Fault>| Done::Anchored { tx: tx.clone(), chain: 31337, confirmed: false, state: state.into(), sent: 1, dropped: 0, queue: Vec::new(), gas: None, calldata: String::new(), stuck: None, voided: false, waited: 7, kept: None, whole: None, unbumped };
        assert_eq!(landed(&Ok(anchored("status 1 · block 64", None))), Some(Reply::Anchored { tx: tx.clone(), block: 64 }), "as anchor answers");
        assert_eq!(landed(&Ok(anchored("status 0 · block 64", None))), Some(Reply::Reverted { tx: tx.clone(), status: 0 }));
        assert_eq!(landed(&Ok(anchored("not yet in a block", None))), Some(Reply::NotYet { tx: tx.clone(), waited: 7 }));
        let below = Fault::known(Known::CapBelow, "c");
        assert!(matches!(landed(&Ok(anchored("not yet in a block", Some(below)))), Some(Reply::Refused { code, .. }) if code == Known::CapBelow.as_str()), "a resend not taken after the wait is refused by its name");
    }

    #[test]
    fn a_tail_check_with_a_row_not_read_is_no_success_and_keeps_every_row() {
        use zikaron_cli::codes::Exit;
        let pass = |p: &str| (std::path::PathBuf::from(p), Ok(crate::restorex::Tail::Pass { anchors: 2 }), None);
        let unread = |p: &str| (std::path::PathBuf::from(p), Err(Fault::known(Known::Unreachable, "http://127.0.0.1:1")), None);
        let seat = |p: &std::path::Path| if p.ends_with("a") { "author" } else { "grantee" };
        let homes = |a: &zikaron_cli::out::Answer| match a.value.member("homes") {
            Some(Value::Arr(rows)) => rows.clone(),
            other => panic!("{other:?}"),
        };
        let all = zikaron_cli::desk::answer_of(tails(&[pass("/h/a"), pass("/h/g")], seat), "tail-check", "");
        assert_eq!((all.exit, all.value.member("ok")), (Exit::Affirmed, Some(&Value::Bool(true))), "every row read");
        assert_eq!(homes(&all).len(), 2);
        for rows in [vec![unread("/h/a")], vec![pass("/h/a"), unread("/h/g")]] {
            let n = rows.len();
            let got = zikaron_cli::desk::answer_of(tails(&rows, seat), "tail-check", "");
            assert_eq!(got.exit, Exit::Unanswered, "a row not read: not answered as checked");
            assert_eq!((got.value.member("ok"), got.value.member("reason").and_then(|r| r.as_str())), (Some(&Value::Bool(false)), Some("E_UNCHECKED")));
            let kept = homes(&got);
            assert_eq!(kept.len(), n, "every row kept, read or not");
            assert!(kept.iter().any(|r| r.member("reason").is_some() && r.member("detail").and_then(|d| d.as_str()).is_some_and(|d| d.contains("127.0.0.1:1"))), "{kept:?}");
            assert_eq!(kept.iter().filter(|r| r.member("state").and_then(|x| x.as_str()) == Some(TAIL_PASS)).count(), n - 1, "the rows read say what they read");
        }
    }

    #[test]
    fn a_fault_with_no_code_is_a_named_refusal_for_a_local_verb_and_as_today_for_the_others() {
        use zikaron_cli::codes::Exit;
        for kind in [std::io::ErrorKind::StorageFull, std::io::ErrorKind::ReadOnlyFilesystem, std::io::ErrorKind::IsADirectory] {
            let t = <zikaron_seal::Trouble as zikaron_seal::OfDisk>::io(&std::io::Error::new(kind, "the disk said no"), "/h/settings/settings.json");
            let f = Fault::from(t);
            assert!(f.which().is_none(), "{kind:?}: no code of its own");
            for v in LOCAL {
                let got = zikaron_cli::desk::answer_of(crate::door::refused(&f), v, "/h");
                assert_eq!(got.exit, Exit::Denied, "{v}");
                assert_eq!(got.value.member("reason").and_then(|r| r.as_str()), Some("E_FAILED"), "{v}");
                let detail = got.value.member("detail").and_then(|r| r.as_str()).unwrap_or_default().to_string();
                assert!(detail.contains("/h/settings/settings.json") && detail.contains("the disk said no"), "{v}: the place and its own words: {detail}");
            }
            for v in ["history", "init", "kit-export", "face-name"] {
                let got = zikaron_cli::desk::answer_of(crate::door::refused(&f), v, "/h");
                assert_eq!((got.exit, got.value.member("reason").and_then(|r| r.as_str())), (Exit::Unanswered, Some("E_DESKTOP")), "{v}: as it answers today");
            }
        }
    }

    #[test]
    fn a_record_of_many_files_says_each_entry_and_where_it_stopped() {
        let ids = vec![format!("0x{}", "aa".repeat(32)), format!("0x{}", "bb".repeat(32))];
        let all = recorded(&ids, &[Some(3), Some(4)], "/h/ledger", None);
        let Reply::Done { answer } = &all else { panic!("{all:?}") };
        let v = zikaron::json::parse(answer.as_bytes()).expect("json");
        assert_eq!(v.member(key::ENTRIES).and_then(Value::as_arr).map(|a| a.len()), Some(2), "each entry written is named");
        assert!(v.member(key::STOPPED).is_none(), "none stopped");
        let f = Fault::known(Known::FileMissing, "/w/三号.txt".to_string());
        let part = recorded(&ids[..1], &[Some(3)], "/h/ledger", Some(&(1, "/w/三号.txt".to_string(), f)));
        let Reply::Judged { answer, code, network, .. } = &part else { panic!("a stop midway is not a success: {part:?}") };
        assert_eq!((code.as_str(), *network), ("FILE_MISSING", false));
        let v = zikaron::json::parse(answer.as_bytes()).expect("json");
        assert_eq!(v.member(key::ENTRIES).and_then(Value::as_arr).map(|a| a.len()), Some(1), "what was written before the stop is named");
        assert_eq!(v.member(key::STOPPED).and_then(|s| s.member(key::INDEX)).and_then(Value::as_int), Some(1), "the file it stopped at");
        let a = zikaron_cli::desk::answer_of(part, "history", "/h");
        assert_ne!(a.exit, zikaron_cli::codes::Exit::Affirmed, "the exit code is not success");
    }

    #[test]
    fn the_history_flags_are_judged_as_the_window_judges_a_dropped_path() {
        let d = scratch("history");
        let plain = d.join("文件夹");
        std::fs::create_dir_all(&plain).expect("dir");
        let repo = d.join("仓库");
        std::fs::create_dir_all(repo.join(".git")).expect("git");
        let p = |x: &std::path::Path| x.display().to_string();
        assert!(matches!(action_of("history", &a(&[("dir", &p(&plain))])), Ok(Action::RecordWork { files, .. }) if files == vec![p(&plain)]));
        assert_eq!(action_of("history", &a(&[("dir", &p(&repo))])).err().map(|(f, _, s)| (f, s)), Some(("dir", Said::DirIsRepo)), "a folder that is a repository is named as one");
        assert!(matches!(action_of("history", &a(&[("repo", &p(&repo))])), Ok(Action::RecordWork { .. })));
        assert_eq!(action_of("history", &a(&[("repo", &p(&plain))])).err().map(|(f, _, s)| (f, s)), Some(("repo", Said::NotRepo)));
        assert_eq!(action_of("history", &a(&[])).err().map(|(f, _, s)| (f, s)), Some(("file", Said::Missing)), "nothing to record: the file is missing, as before");
        assert_eq!(action_of("history", &a(&[("file", "/a"), ("dir", &p(&plain))])).err().map(|(f, _, s)| (f, s)), Some(("file", Said::OneOf)));
        let cells = |app: &str, id: &str| a(&[("file", "/a"), ("for-app", app), ("for-identity", id), ("for-ref", "r-1")]);
        let mixed = "0xAbCdEf0123456789aBcDeF0123456789AbCdEf01";
        match action_of("history", &cells("app-one", mixed)) {
            Ok(Action::RecordWork { for_: Some(f), .. }) => assert_eq!(f.identity, mixed.to_ascii_lowercase(), "the address is kept in the law's lower case"),
            other => panic!("{other:?}"),
        }
        assert_eq!(action_of("history", &cells("a b", mixed)).err().map(|(f, _, s)| (f, s)), Some(("for-app", Said::ForChar(' '))), "a space is refused before the entry is written");
        assert_eq!(action_of("history", &cells("使用方", mixed)).err().map(|(f, _, s)| (f, s)), Some(("for-app", Said::ForChar('使'))), "the first character the law does not take is named, not a space that is not there");
        assert_eq!(action_of("history", &cells("app-one", "0x12")).err().map(|(f, _, s)| (f, s)), Some(("for-identity", Said::Not20)));
        assert_eq!(action_of("history", &a(&[("file", "/a"), ("for-app", "app-one")])).err().map(|(f, _, s)| (f, s)), Some(("for-identity", Said::Missing)));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_dates_of_an_export_are_judged_before_the_action() {
        let k = |pairs: &[(&str, &str)]| action_of("kit-export", &a(pairs)).err().map(|(f, _, s)| (f, s));
        assert_eq!(k(&[("out", "/o"), ("since", "2026-1-1")]), Some(("since", Said::DayShape)));
        assert_eq!(k(&[("out", "/o"), ("since", "2026-02-01"), ("until", "2026-01-01")]), Some(("since", Said::DaysBackwards)), "a range turned around is named, not taken for an empty queue");
        assert_eq!(k(&[("out", "/o"), ("leave-out", "0x01"), ("originals", "none")]), Some(("leave-out", Said::OneOf)));
        assert!(matches!(action_of("kit-export", &a(&[("out", "/o")])), Ok(Action::ExportKit { companion: true, .. })), "the old law's companion goes as the window sends it");
        assert!(matches!(action_of("kit-export", &a(&[("out", "/o"), ("companion", "off")])), Ok(Action::ExportKit { companion: false, .. })));
        assert_eq!(action_of("kit-verify", &a(&[("kit", "https://records.example.org/k/"), ("originals-to", "/t")])).err().map(|(f, _, s)| (f, s)), Some(("originals-to", Said::AddressNoOriginals)));
        assert!(matches!(action_of("migrate", &a(&[("estimate", "on")])), Ok(Action::UpgradeCost)));
        assert!(matches!(action_of("migrate", &a(&[])), Ok(Action::Upgrade)));
    }

    #[test]
    fn a_for_cell_out_of_the_law_is_named_with_its_cell_not_as_a_content_hash() {
        let addr = "0xAbCdEf0123456789aBcDeF0123456789AbCdEf01";
        for (app, reference, seat, cell, flag, bad) in [("a b", "r-1", "", "app", "for-app", ' '), ("app-one", "r\u{7}1", "", "ref", "for-ref", '\u{7}'), ("app-one", "r-1", "使用方", "seat", "for-seat", '使')] {
            let f = crate::anchorx::For::from_fields(app, addr, reference, seat).expect_err("out of the law");
            assert_eq!(f.which(), Some(Known::ForCell), "{cell}: its own named refusal");
            assert_eq!(f.place(), Some(cell), "the refusal carries the cell");
            assert_ne!(crate::lang::both(Known::ForCell.what()), crate::lang::both(Known::ContentShape.what()), "never the content hash's words");
            let given = |c: &'static str| match c {
                "for-app" => app.to_string(),
                "for-ref" => reference.to_string(),
                _ => seat.to_string(),
            };
            assert_eq!(for_misuse(&f, given), (flag, Reason::Args, Said::ForChar(bad)), "the command line points at that flag and that character");
            let said = crate::lang::both_of(|| f.human().to_string());
            let shown = crate::action::shown_char(bad);
            assert!(said.zh.contains(&format!("「{shown}」")) && !said.zh.contains("删除空格"), "the window names the character from the law, not a space: {}", said.zh);
        }
        let f = crate::anchorx::For::from_fields("app-one", "", "r-1", "").expect_err("missing");
        assert_eq!((f.which(), for_misuse(&f, |_| String::new()).0), (Some(Known::FieldMissing), "for-identity"));
        let f = crate::anchorx::For::from_fields("app-one", "0x12", "r-1", "").expect_err("short");
        assert_eq!((f.which(), for_misuse(&f, |_| String::new()).0), (Some(Known::AddressShape), "for-identity"));
    }

    #[test]
    fn a_folder_imported_in_part_names_each_file_left_out() {
        let left = vec![("/g/一.zkgrant".to_string(), Fault::known(Known::Occupied, "0x01".to_string())), ("/g/二.txt".to_string(), Fault::known(Known::FileMissing, "/g/二.txt".to_string()))];
        let r = held_partly(&[format!("0x{}", "aa".repeat(32))], 0, &left);
        let Reply::Unchecked { answer, unread } = &r else { panic!("{r:?}") };
        assert_eq!(*unread, 2);
        let v = zikaron::json::parse(answer.as_bytes()).expect("json");
        let rows = v.member(key::REFUSED).and_then(Value::as_arr).cloned().unwrap_or_default();
        assert_eq!(rows.iter().map(|x| x.member(key::FILE).and_then(Value::as_str).unwrap_or_default().to_string()).collect::<Vec<_>>(), ["/g/一.zkgrant", "/g/二.txt"], "each file left out, by its path");
        assert!(rows.iter().all(|x| x.member(key::REASON).and_then(Value::as_str).is_some_and(|w| w.starts_with("E_")) && x.member(key::DETAIL).is_some()), "{rows:?}");
        let a = zikaron_cli::desk::answer_of(r, "held-import", "/h");
        assert_eq!((a.exit, a.value.member("reason").and_then(Value::as_str)), (zikaron_cli::codes::Exit::Unanswered, Some("E_UNCHECKED")), "exit 4, not a success");
    }

    #[test]
    fn a_reseat_says_whether_the_entry_went_back_or_was_written_again() {
        let old = format!("0x{}", "ab".repeat(32));
        let new = format!("0x{}", "cd".repeat(32));
        let read = |r: Reply| match r {
            Reply::Done { answer } => zikaron::json::parse(answer.as_bytes()).expect("json"),
            other => panic!("{other:?}"),
        };
        let back = read(reseated(&old.to_ascii_uppercase().replacen("0X", "0x", 1), &old, 3));
        assert_eq!(back.member(key::REWRITTEN), Some(&Value::Bool(false)), "the entry itself queued again");
        let again = read(reseated(&new, &old, 4));
        assert_eq!((again.member(key::REWRITTEN), again.member(key::FROM).and_then(Value::as_str)), (Some(&Value::Bool(true)), Some(old.as_str())), "a new entry written in its place");
    }
}
