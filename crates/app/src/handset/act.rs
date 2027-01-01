use zikaron::json::Value;

use super::files::Rooms;
use crate::action::{Action, ImportForm, KeyFileOut, Name, RestoreHow, RotateStep};
use crate::fault::Fault;
use crate::secret::Secret;
use crate::shell::Shell;

pub const NAME: &str = "do";

pub const E_NOT_TAKEN: &str = "E_APP_PHONE_NOT_TAKEN";

pub const E_NO_PIN: &str = "E_APP_PHONE_NO_PIN";

pub fn not_taken(what: &str) -> String {
    format!("{E_NOT_TAKEN} \u{b7} {what}")
}

fn text(st: &Value, key: &str) -> Result<String, String> {
    st.member(key).and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("{key} is missing or not text"))
}

fn text_or(st: &Value, key: &str) -> Result<String, String> {
    match st.member(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(_) => text(st, key),
    }
}

fn secret(st: &Value, key: &str) -> Result<Secret, String> {
    st.member(key).and_then(Value::as_str).map(Secret::of).ok_or_else(|| format!("{key} is missing or not text"))
}

fn whole(st: &Value, key: &str) -> Result<u64, String> {
    st.member(key).and_then(Value::as_int).ok_or_else(|| format!("{key} is missing or not a whole number"))
}

fn whole_or(st: &Value, key: &str) -> Result<Option<u64>, String> {
    match st.member(key) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => whole(st, key).map(Some),
    }
}

fn count(st: &Value, key: &str) -> Result<usize, String> {
    usize::try_from(whole(st, key)?).map_err(|_| format!("{key} is too large"))
}

fn written<T: std::str::FromStr>(st: &Value, key: &str) -> Result<T, String> {
    let said = match st.member(key) {
        Some(Value::Int(n)) => n.to_string(),
        Some(Value::Str(s)) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => s.clone(),
        _ => return Err(format!("{key} is missing or not a whole number written out")),
    };
    said.parse().map_err(|_| format!("{key} is too large"))
}

fn flag(st: &Value, key: &str) -> Result<bool, String> {
    match st.member(key) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(format!("{key} is missing or not true or false")),
    }
}

fn texts(st: &Value, key: &str) -> Result<Vec<String>, String> {
    let all = st.member(key).and_then(Value::as_arr).ok_or_else(|| format!("{key} is missing or not a list"))?;
    all.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(|| format!("{key} holds something that is not text"))).collect()
}

fn part<'a>(st: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match st.member(key) {
        None | Some(Value::Null) => Ok(None),
        Some(x) if x.is_obj() => Ok(Some(x)),
        Some(_) => Err(format!("{key} is not an object")),
    }
}

fn answers(st: &Value) -> Result<Vec<(usize, Secret)>, String> {
    let all = st.member("answers").and_then(Value::as_arr).ok_or_else(|| "answers is missing or not a list".to_string())?;
    all.iter()
        .map(|pair| match pair.as_arr().map(Vec::as_slice) {
            Some([Value::Int(at), Value::Str(word)]) => usize::try_from(*at).map(|at| (at, Secret::of(word))).map_err(|_| "each answer is [place, word]".to_string()),
            _ => Err("each answer is [place, word]".to_string()),
        })
        .collect()
}

fn role(st: &Value, key: &str) -> Result<crate::roles::Role, String> {
    let to = text(st, key)?;
    crate::roles::Role::ALL.into_iter().find(|r| r.as_str() == to).ok_or_else(|| format!("{key} is not a seat: {to}"))
}

fn restore_how(st: &Value) -> Result<RestoreHow, String> {
    match text(st, "how")?.as_str() {
        "first" => Ok(RestoreHow::FirstRun),
        "settings" => Ok(RestoreHow::Settings { pin: secret(st, "pin")? }),
        "locked" => Ok(RestoreHow::Locked { pin: secret(st, "pin")?, again: secret(st, "again")? }),
        other => Err(format!("how is first, settings or locked, not {other}")),
    }
}

fn import_form(st: &Value) -> Result<ImportForm, String> {
    if st.member("words").is_some() {
        return Ok(ImportForm::Words(secret(st, "words")?));
    }
    if st.member("key").is_some() {
        let keyfile = part(st, "keyfile")?.map(|k| Ok::<_, String>(KeyFileOut { password: secret(k, "password")?, again: secret(k, "again")?, dir: text(k, "dir")? })).transpose()?;
        return Ok(ImportForm::PrivateKey { key: secret(st, "key")?, keyfile });
    }
    Ok(ImportForm::Keystore { path: text(st, "path")?, password: secret(st, "password")? })
}

fn rotate_step(st: &Value) -> Result<RotateStep, String> {
    use crate::rotatex::Source;
    let chain = || whole(st, "chain");
    Ok(match text(st, "step")?.as_str() {
        "look" => RotateStep::Look,
        "vet" => RotateStep::Vet { to: text(st, "to")? },
        "hand" => RotateStep::Hand { to: text(st, "to")? },
        "begin" => RotateStep::Begin {
            source: match text(st, "source")?.as_str() {
                "same-words" => Source::SameWords,
                "new-words" => Source::NewWords,
                "drawn" => Source::Drawn,
                other => return Err(format!("source is same-words, new-words or drawn, not {other}")),
            },
            answers: if st.member("answers").is_some() { answers(st)? } else { Vec::new() },
        },
        "declare" => RotateStep::Declare { chain: chain()? },
        "write" => RotateStep::Write,
        "accede" => RotateStep::Accede { chain: chain()? },
        "sweep" => RotateStep::Sweep { chain: chain()?, value: written(st, "value")? },
        "leave" => RotateStep::Leave { chain: chain()? },
        "sweepTo" => RotateStep::SweepTo { to: text(st, "to")? },
        "cancel" => RotateStep::Cancel,
        "withdraw" => RotateStep::Withdraw { chain: chain()? },
        "enroll" => RotateStep::Enroll { chain: chain()? },
        other => return Err(format!("not a step of a key change: {other}")),
    })
}

fn peek_ask(st: &Value, shell: &Shell) -> Result<crate::peekx::Ask, String> {
    use crate::peekx::Ask;
    Ok(match text(st, "ask")?.as_str() {
        "kit" => {
            let home = shell.home.as_ref().ok_or_else(|| crate::fault::Known::NoHome.as_str().to_string())?;
            Ask::Kit { home: home.root().to_path_buf(), pick: crate::peekx::pick_input(&text(st, "from")?, &text(st, "to")?, &text(st, "ids")?), rows: shell.rows_gen }
        }
        "names" => Ask::Names { paths: texts(st, "paths")? },
        "grantFile" => Ask::GrantFile { path: text(st, "path")? },
        "size" => Ask::Size { path: text(st, "path")? },
        "landing" => Ask::Landing { dir: text(st, "dir")? },
        "files" => Ask::Files { id: text(st, "id")?, table: shell.rows_gen },
        other => return Err(format!("ask is kit, names, grantFile, size, landing or files, not {other}")),
    })
}

fn draft(st: &Value) -> Result<crate::grantx::Draft, String> {
    let d = part(st, "draft")?.ok_or_else(|| "draft is missing".to_string())?;
    Ok(crate::grantx::Draft {
        grantee: text(d, "grantee")?,
        work: text(d, "work")?,
        terms: text(d, "terms")?,
        history: text(d, "history")?,
        from: text(d, "from")?,
        to: text(d, "to")?,
        scope_md: text(d, "scope")?,
        upstream: text(d, "upstream")?,
        supersedes: text(d, "supersedes")?,
        ledger: String::new(),
        revocation: None,
    })
}

fn made_for(st: &Value) -> Result<Option<crate::anchorx::For>, String> {
    let Some(f) = part(st, "for")? else { return Ok(None) };
    crate::anchorx::For::from_fields(&text(f, "app")?, &text(f, "identity")?, &text(f, "ref")?, &text_or(f, "seat")?).map_err(|e| format!("{} \u{b7} {}", e.said(), e.tail()))
}

fn some_files(name: &str, files: Vec<String>) -> Result<Vec<String>, String> {
    if files.is_empty() { Err(not_taken(name)) } else { Ok(files) }
}

fn no_empty_pin(name: &str, a: Action) -> Result<Action, String> {
    match a.pin_asked() {
        Some(pin) if pin.is_empty() => Err(format!("{E_NO_PIN} \u{b7} {name}")),
        _ => Ok(a),
    }
}

pub const E_NOT_HANDED_IN: &str = "E_APP_PHONE_NOT_HANDED_IN";

fn handed_in(key: &str, path: String, rooms: &Rooms) -> Result<String, String> {
    if rooms.brings_in(&path) && !path.contains(['\n', '\r']) { Ok(path) } else { Err(format!("{E_NOT_HANDED_IN} \u{b7} {key}")) }
}

fn handed_in_or(st: &Value, key: &str, rooms: &Rooms) -> Result<String, String> {
    match text_or(st, key)? {
        path if path.is_empty() => Ok(path),
        path => handed_in(key, path, rooms),
    }
}

fn no_other_cell(st: &Value, name: &str, cells: &[&str]) -> Result<(), String> {
    match cells.iter().find(|k| st.member(k).is_some()) {
        Some(k) => Err(format!("{name} takes no {k} on a phone")),
        None => Ok(()),
    }
}

fn either<'a>(st: &Value, name: &str, text_key: &'a str) -> Result<(&'a str, String), String> {
    match (st.member(text_key).is_some(), st.member("path").is_some()) {
        (true, false) => text(st, text_key).map(|x| (text_key, x)),
        (false, true) => text(st, "path").map(|x| ("path", x)),
        _ => Err(format!("{name} takes {text_key} or path, one of the two")),
    }
}

fn code_or_path(st: &Value, name: &str, rooms: &Rooms) -> Result<String, String> {
    no_other_cell(st, name, &["typed"])?;
    match either(st, name, "code")? {
        ("code", code) => crate::payloadx::code_of(&code).map_err(|f| f.said().to_string()),
        (key, path) => handed_in(key, path, rooms),
    }
}

fn url_or_path(st: &Value, name: &str, rooms: &Rooms, here: &[String]) -> Result<String, String> {
    match either(st, name, "url")? {
        ("url", url) => crate::fetchx::base_of(&url).map(|b| b.as_str().to_string()).map_err(|f| f.said().to_string()),
        (_, path) if here.contains(&path) => Ok(path),
        (key, path) => handed_in(key, path, rooms),
    }
}

fn place(st: Option<&Value>, name: &str, rooms: &Rooms) -> Result<String, String> {
    match st {
        None | Some(Value::Null) => Ok(String::new()),
        Some(x) if x.is_obj() => url_or_path(x, name, rooms, &[]),
        Some(_) => Err(format!("{name}: a place is an object with url or path")),
    }
}

fn places(st: &Value, key: &str, name: &str, rooms: &Rooms) -> Result<String, String> {
    match st.member(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::Arr(all)) => Ok(all.iter().map(|x| place(Some(x), name, rooms)).collect::<Result<Vec<_>, _>>()?.join("\n")),
        Some(_) => Err(format!("{key} is not a list of places")),
    }
}

pub fn text_trouble(st: &Value) -> Option<Fault> {
    let text = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).map(str::to_string);
    let url = |v: Option<&Value>| crate::fetchx::base_of(&text(v?, "url")?).err();
    match Name::of(st.member(NAME)?.as_str()?)? {
        Name::CheckPayload => text(st, "code").and_then(|c| crate::payloadx::code_of(&c).err()).or_else(|| st.member("ledgers")?.as_arr()?.iter().find_map(|x| url(Some(x)))),
        Name::ImportGrant => crate::payloadx::code_of(&text(st, "code")?).err(),
        Name::VerifyWork => url(Some(st)),
        Name::ReadBook | Name::Diligence => url(st.member("place")),
        _ => None,
    }
}

pub fn of(st: &Value, shell: &Shell, rooms: &Rooms) -> Result<Action, String> {
    let name = text(st, NAME)?;
    let which = Name::of(&name).ok_or_else(|| format!("not an action: {name}"))?;
    let t = |key: &str| text(st, key);
    let a = match which {
        Name::Show
        | Name::Quit
        | Name::Resume
        | Name::CatchUp
        | Name::OpenHome
        | Name::ChangeHome
        | Name::MigrateHome
        | Name::TakeContent
        | Name::RegisterRepo
        | Name::CheckRepo
        | Name::PickKit
        | Name::ReadOther
        | Name::CheckDelivery
        | Name::ReadCliPath
        | Name::SetCliPath
        | Name::SetCliAnchor
        | Name::SetCliDesktop
        | Name::SetCliAlone
        | Name::CliAloneOff
        | Name::SendAsked
        | Name::CliPassAdd
        | Name::CliPassDrop
        | Name::FaceJoined
        | Name::TakeDropped
        | Name::MakeIdentity => return Err(not_taken(&name)),
        Name::CheckUpdate => Action::CheckUpdate,
        Name::FetchUpdate => Action::FetchUpdate,
        Name::CancelUpdate => Action::CancelUpdate,
        Name::OpenUpdate => Action::OpenUpdate,
        Name::SelfCheck => Action::SelfCheck,
        Name::Measure => Action::Measure,
        Name::SwitchRole => Action::SwitchRole { to: role(st, "to")? },
        Name::ReadIdentities => Action::ReadIdentities,
        Name::NewIdentity => Action::NewIdentity,
        Name::ConfirmIdentity => Action::ConfirmIdentity { answers: answers(st)?, label: text_or(st, "label")?, network: t("network")? },
        Name::DropFresh => Action::DropFresh,
        Name::ImportIdentity => Action::ImportIdentity { form: import_form(st)?, seat: role(st, "seat")?, label: text_or(st, "label")?, network: t("network")? },
        Name::SwitchIdentity => Action::SwitchIdentity { id: t("id")? },
        Name::DeleteIdentity => Action::DeleteIdentity { id: t("id")?, pin: secret(st, "pin")? },
        Name::NameIdentity => Action::NameIdentity { id: t("id")?, label: t("label")? },
        Name::SetPin => Action::SetPin { pin: secret(st, "pin")?, again: secret(st, "again")? },
        Name::Unlock => Action::Unlock { pin: secret(st, "pin")? },
        Name::Reseal => Action::Reseal { pin: secret(st, "pin")? },
        Name::ResetEmptyKeybox => Action::ResetEmptyKeybox,
        Name::SetMachineAside => Action::SetMachineAside,
        Name::Lock => Action::Lock,
        Name::ChangePin => Action::ChangePin { old: secret(st, "old")?, pin: secret(st, "pin")?, again: secret(st, "again")? },
        Name::RecoverWords => Action::RecoverWords { words: secret(st, "words")?, pin: secret(st, "pin")?, again: secret(st, "again")? },
        Name::RecoverKeystore => Action::RecoverKeystore { path: t("path")?, password: secret(st, "password")?, pin: secret(st, "pin")?, again: secret(st, "again")? },
        Name::RevealWords => Action::RevealWords { pin: secret(st, "pin")? },
        Name::HideWords => Action::HideWords,
        Name::BackupKey => Action::BackupKey { pin: secret(st, "pin")?, password: secret(st, "password")?, again: secret(st, "again")?, dir: t("dir")? },
        Name::SetAutoLock => Action::SetAutoLock { on: flag(st, "on")?, secs: whole(st, "secs")? },
        Name::SetPrimary => Action::SetPrimary { id: t("id")?, pin: secret(st, "pin")? },
        Name::ExportBackup => Action::ExportBackup { pin: secret(st, "pin")?, password: secret(st, "password")?, again: secret(st, "again")?, dir: t("dir")? },
        Name::PeekBackup => Action::PeekBackup { path: t("path")?, password: secret(st, "password")? },
        Name::RestoreBackup => Action::RestoreBackup { path: t("path")?, password: secret(st, "password")?, how: restore_how(st)? },
        Name::ChooseNetwork => Action::ChooseNetwork { name: t("name")? },
        Name::SetCap => Action::SetCap { bytes: whole(st, "bytes")? },
        Name::ExportMirror => Action::ExportMirror { to: t("to")? },
        Name::Reconcile => Action::Reconcile,
        Name::RecheckAll => Action::RecheckAll,
        Name::ReadChain => Action::ReadChain,
        Name::ReadChainTime => Action::ReadChainTime,
        Name::SetEndpoints => Action::SetEndpoints { specs: t("specs")? },
        Name::SetLogAsks => Action::SetLogAsks { n: whole(st, "n")? },
        Name::Genesis => Action::Genesis { statement: t("statement")? },
        Name::Adopt => Action::Adopt { dir: t("dir")? },
        Name::ReadLedger => Action::ReadLedger,
        Name::OpenEntry => Action::OpenEntry { id: t("id")? },
        Name::Annotate => Action::Annotate { subject: t("subject")?, note_md: t("note")? },
        Name::Retract => Action::Retract { subject: t("subject")?, note_md: t("note")? },
        Name::Audit => Action::Audit,
        Name::MoveChain => Action::MoveChain { chain: t("chain")? },
        Name::SetAuditEvery => Action::SetAuditEvery { secs: whole(st, "secs")? },
        Name::SetAutoAnchor => Action::SetAutoAnchor { on: flag(st, "on")? },
        Name::SetHideLocalDeletions => Action::SetHideLocalDeletions { on: flag(st, "on")? },
        Name::SetShowReleased => Action::SetShowReleased { on: flag(st, "on")? },
        Name::RecordWork => Action::RecordWork { note_md: t("note")?, files: some_files(&name, texts(st, "files")?)?, for_: made_for(st)? },
        Name::SetKitLink => Action::SetKitLink { path: t("path")?, link: t("link")? },
        Name::DropKitCopy => Action::DropKitCopy { path: t("path")? },
        Name::EstimateGas => Action::EstimateGas { count: count(st, "count")? },
        Name::SendBatch => Action::SendBatch { count: count(st, "count")? },
        Name::BumpFee => Action::BumpFee { tx: t("tx")?, cap: written(st, "cap")? },
        Name::ExportKit => Action::ExportKit {
            from: t("from")?,
            to: t("to")?,
            ids: t("ids")?,
            attach: t("attach")?,
            note: t("note")?,
            out: t("out")?,
            form: t("form")?,
            recipient: t("recipient")?,
            recipient_key: t("recipientKey")?,
            originals: t("originals")?,
            companion: flag(st, "companion")?,
            since: t("since")?,
            until: t("until")?,
            leave_out: texts(st, "leaveOut")?,
        },
        Name::VetAttachments => Action::VetAttachments { paths: texts(st, "paths")? },
        Name::Peek => Action::Peek { ask: peek_ask(st, shell)? },
        Name::DraftGrant => Action::DraftGrant { draft: Box::new(draft(st)?), exclusive: flag(st, "exclusive")?, terms_file: Some(text_or(st, "termsFile")?).filter(|f| !f.is_empty()) },
        Name::QueueEntry => Action::QueueEntry { id: t("id")? },
        Name::ReadGrants => Action::ReadGrants,
        Name::CheckClash => Action::CheckClash { work: t("work")?, from: t("from")?, to: t("to")? },
        Name::Revoke => Action::Revoke { grant: t("grant")?, case: t("case")? },
        Name::MigrateGrants => Action::MigrateGrants,
        Name::ReadStory => Action::ReadStory { grant: t("grant")? },
        Name::Upgrade => Action::Upgrade,
        Name::UpgradeCost => Action::UpgradeCost,
        Name::Rotate => Action::Rotate { step: rotate_step(st)? },
        Name::ReadBook => {
            no_other_cell(st, &name, &["dir"])?;
            Action::ReadBook { address: t("address")?, dir: place(st.member("place"), &name, rooms)? }
        }
        Name::RememberAddress => Action::RememberAddress { address: t("address")? },
        Name::ForgetAddress => Action::ForgetAddress { address: t("address")? },
        Name::Diligence => {
            no_other_cell(st, &name, &["dir"])?;
            let (from, to) = super::checks::span_secs(&t("from")?, &t("to")?);
            Action::Diligence { address: t("address")?, dir: place(st.member("place"), &name, rooms)?, work: t("work")?, from, to }
        }
        Name::SaveSnapshot => Action::SaveSnapshot { to: t("to")? },
        Name::VerifyWork => Action::VerifyWork { path: url_or_path(st, &name, rooms, &shell.kits_here().unwrap_or_default().into_iter().map(|r| r.path).collect::<Vec<_>>())?, work: t("work")?, file: handed_in_or(st, "file", rooms)?, then_to: t("thenTo")? },
        Name::SeeFile => Action::SeeFile { path: t("path")? },
        Name::ExtractOriginals => Action::ExtractOriginals { kit: t("kit")?, to: t("to")? },
        Name::CleanExports => Action::CleanExports { yes: t("yes")? },
        Name::CheckPayload => Action::CheckPayload {
            typed: code_or_path(st, &name, rooms)?,
            ledgers: places(st, "ledgers", &name, rooms)?,
            endpoints: super::checks::nodes_typed(shell, &t("endpoints")?),
            registry: t("registry")?,
            from_block: t("fromBlock")?,
            now: t("now")?,
            file: handed_in_or(st, "file", rooms)?,
            terms: handed_in_or(st, "terms", rooms)?,
        },
        Name::AuditCheck => Action::AuditCheck,
        Name::AuditOthers => Action::AuditOthers,
        Name::ImportGrant => Action::ImportGrant { typed: code_or_path(st, &name, rooms)? },
        Name::ImportGrantDir => Action::ImportGrantDir { dir: t("dir")? },
        Name::SetUpstream => Action::SetUpstream { grant: t("grant")?, dir: t("dir")? },
        Name::NoteHeld => Action::NoteHeld { grant: t("grant")?, note: t("note")?, issuer_note: t("issuerNote")? },
        Name::ReviewVault => Action::ReviewVault,
        Name::ListHeld => Action::ListHeld,
        Name::SetReviewEvery => Action::SetReviewEvery { secs: t("secs")? },
        Name::SetLang => Action::SetLang {
            lang: {
                let given = t("lang")?;
                crate::lang::Lang::ALL.into_iter().find(|l| l.as_str() == given).ok_or_else(|| format!("lang is zh or en, not {given}"))?
            },
        },
        Name::SetZone => Action::SetZone {
            zone: {
                let given = t("zone")?;
                crate::when::Zone::parse(&given).ok_or_else(|| format!("zone is not known: {given}"))?
            },
        },
        Name::SetAppearance => Action::SetAppearance { appearance: t("appearance")? },
        Name::ExportBadge => Action::ExportBadge { grant: t("grant")?, out: t("out")? },
        Name::CopyGrantCode => Action::CopyGrantCode { grant: t("grant")? },
        Name::ExportGrantFile => Action::ExportGrantFile { id: t("id")?, to: t("to")?, original: t("original")?, seal_to: t("sealTo")?, key: None },
        Name::SetPublish => Action::SetPublish { url: t("url")? },
        Name::CheckPublished => Action::CheckPublished { local: t("local")? },
        Name::FetchLedger => Action::FetchLedger { from: t("from")?, password: secret(st, "password")? },
        Name::FetchAside => Action::FetchAside { from: t("from")?, password: secret(st, "password")? },
        Name::CheckTail => Action::CheckTail { every: flag(st, "every")? },
        Name::ViewOldData => Action::ViewOldData { root: t("root")? },
        Name::LeaveOldData => Action::LeaveOldData,
        Name::TakeWriter => Action::TakeWriter,
        Name::AddChain => Action::AddChain {
            name: t("name")?,
            chain: t("chain")?,
            from_block: t("fromBlock")?,
            nodes: t("nodes")?,
            rest: t("rest")?,
            log_indexes: t("logIndexes")?,
            index_cleared: flag(st, "indexCleared")?,
            registry: t("registry")?.to_ascii_lowercase(),
            revocations: t("revocations")?.to_ascii_lowercase(),
            book: t("book")?.to_ascii_lowercase(),
        },
        Name::ChooseChain => Action::ChooseChain {
            name: t("name")?,
            chain: t("chain")?,
            from_block: t("fromBlock")?,
            nodes: t("nodes")?,
            rest: t("rest")?,
            log_indexes: t("logIndexes")?,
            index_cleared: flag(st, "indexCleared")?,
            registry: t("registry")?.to_ascii_lowercase(),
            revocations: t("revocations")?.to_ascii_lowercase(),
            book: t("book")?.to_ascii_lowercase(),
        },
        Name::CheckChain => Action::CheckChain {
            name: t("name")?,
            chain: t("chain")?,
            from_block: t("fromBlock")?,
            nodes: t("nodes")?,
            rest: t("rest")?,
            log_indexes: t("logIndexes")?,
            registry: t("registry")?,
            revocations: t("revocations")?,
            book: t("book")?,
        },
        Name::RemoveChain => Action::RemoveChain { chain: t("chain")? },
        Name::ReadChains => Action::ReadChains,
        Name::ReadChainGas => Action::ReadChainGas,
        Name::Bridge => Action::Bridge { from: whole_or(st, "from")?, to: whole_or(st, "to")?, amount: t("amount")?, estimate: flag(st, "estimate")? },
        Name::ReadBridges => Action::ReadBridges {
            scan: flag(st, "scan")?,
            find: match st.member("find") {
                None | Some(Value::Null) => None,
                Some(x) => match x.as_arr().map(Vec::as_slice) {
                    Some([Value::Int(chain), Value::Str(tx)]) => Some((*chain, tx.clone())),
                    _ => return Err("find is [chain, transaction]".to_string()),
                },
            },
        },
        Name::ListChains => Action::ListChains,
        Name::ListKits => Action::ListKits,
        Name::SetUpdateCheck => Action::SetUpdateCheck { on: flag(st, "on")? },
        Name::SetUpdateFetch => Action::SetUpdateFetch { on: flag(st, "on")? },
        Name::SetUpdateSmall => Action::SetUpdateSmall { on: flag(st, "on")? },
        Name::SetProxy => Action::SetProxy { choice: t("choice")? },
        Name::SetRestMode => Action::SetRestMode { on: flag(st, "on")? },
        Name::AddRest => Action::AddRest { chain: t("chain")?, base: t("base")?, key: secret(st, "key")? },
        Name::RemoveRest => Action::RemoveRest { chain: t("chain")?, base: t("base")? },
        Name::AddLogIndex => Action::AddLogIndex { chain: t("chain")?, url: t("url")? },
        Name::RemoveLogIndex => Action::RemoveLogIndex { chain: t("chain")?, url: t("url")? },
        Name::FaceReread => Action::FaceReread,
        Name::FaceHome => Action::FaceHome { chain: whole(st, "chain")? },
        Name::FaceAccount => Action::FaceAccount { platform: t("platform")?, handle: t("handle")?, note: t("note")? },
        Name::FaceKey => Action::FaceKey { address: t("address")?, role: t("role")?, note: t("note")?, consent: t("consent")?, sign_here: flag(st, "signHere")?, pin: secret(st, "pin")? },
        Name::FaceName => Action::FaceName { name: t("name")? },
        Name::FaceRelease => Action::FaceRelease { subject: t("subject")? },
        Name::FaceReseat => Action::FaceReseat { entry: t("entry")? },
        Name::FaceConsent => Action::FaceConsent { identity: t("identity")?, role: t("role")?, pin: secret(st, "pin")? },
        Name::FaceBooks => Action::FaceBooks,
        Name::FaceReroot => Action::FaceReroot { to: t("to")? },
        Name::FaceOrigin => Action::FaceOrigin { from: t("from")? },
        Name::FaceRerootMake => Action::FaceRerootMake { answers: answers(st)?, label: text_or(st, "label")?, chain: whole(st, "chain")? },
        Name::FaceRerootFee => Action::FaceRerootFee { go: flag(st, "go")? },
    };
    no_empty_pin(&name, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOT_TAKEN: [&str; 25] = [
        "Show", "Quit", "Resume", "CatchUp", "OpenHome", "ChangeHome", "MigrateHome", "TakeContent", "RegisterRepo", "CheckRepo", "PickKit", "ReadOther", "CheckDelivery", "ReadCliPath", "SetCliPath", "SetCliAnchor", "SetCliDesktop", "SetCliAlone", "CliAloneOff", "SendAsked", "CliPassAdd", "CliPassDrop", "FaceJoined", "TakeDropped", "MakeIdentity",
    ];

    const TEXTS: [&str; 69] = [
        "address", "amount", "appearance", "attach", "base", "book", "case", "chain", "choice", "consent", "dir", "endpoints", "entry", "file", "form", "from", "fromBlock", "grant", "handle", "id", "identity", "ids", "issuerNote", "kit", "label", "ledgers", "link", "local",
        "logIndexes", "name", "network", "nodes", "note", "now", "original", "originals", "out", "path", "platform", "recipient", "recipientKey", "registry", "rest", "revocations", "role", "root", "sealTo", "secs", "since", "specs", "statement", "subject", "terms", "termsFile", "thenTo",
        "to", "tx", "typed", "until", "url", "work", "yes", "grantee", "history", "scope", "upstream", "supersedes", "app", "ref",
    ];

    fn shell() -> Shell {
        Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() })
    }

    fn s(x: &str) -> Value {
        Value::Str(x.to_string())
    }

    fn put(all: &mut Vec<(String, Value)>, key: &str, v: Value) {
        all.retain(|(k, _)| k != key);
        all.push((key.to_string(), v));
    }

    fn sample(name: &str) -> Vec<(String, Value)> {
        let mut all: Vec<(String, Value)> = TEXTS.iter().map(|k| (k.to_string(), s(&format!("{k}-given")))).collect();
        for (k, v) in [("pin", "48261537"), ("again", "48261537"), ("old", "11112222"), ("password", "a long password"), ("words", "one two three")] {
            put(&mut all, k, s(v));
        }
        for k in ["on", "companion", "indexCleared", "exclusive", "every", "estimate", "scan", "signHere", "go"] {
            put(&mut all, k, Value::Bool(true));
        }
        for (k, n) in [("count", 3), ("bytes", 7), ("n", 9), ("cap", 11)] {
            put(&mut all, k, Value::Int(n));
        }
        put(&mut all, "answers", Value::Arr(vec![Value::Arr(vec![Value::Int(4), s("word")])]));
        for k in ["files", "paths", "leaveOut"] {
            put(&mut all, k, Value::Arr(vec![s(&format!("{k}-given"))]));
        }
        match name {
            "SwitchRole" => put(&mut all, "to", s("grantee")),
            "ImportIdentity" => put(&mut all, "seat", s("author")),
            "SetAutoLock" | "SetAuditEvery" => put(&mut all, "secs", Value::Int(60)),
            "RestoreBackup" => put(&mut all, "how", s("first")),
            "SetLang" => put(&mut all, "lang", s("en")),
            "SetZone" => put(&mut all, "zone", s("utc")),
            "Peek" => put(&mut all, "ask", s("size")),
            "Rotate" => put(&mut all, "step", s("look")),
            "Bridge" => {
                put(&mut all, "from", Value::Int(1));
                put(&mut all, "to", Value::Int(10));
            }
            "FaceHome" | "FaceRerootMake" => put(&mut all, "chain", Value::Int(10)),
            "FaceKey" => put(&mut all, "consent", s("")),
            "CheckPayload" | "ImportGrant" | "VerifyWork" => {
                all.retain(|(k, _)| k != "typed" && k != "ledgers" && k != "url");
                for k in ["path", "file", "terms"] {
                    put(&mut all, k, s(&under(&format!("inbox/pick/1/{k}"))));
                }
            }
            "ReadBook" | "Diligence" => {
                all.retain(|(k, _)| k != "dir");
                put(&mut all, "place", Value::Obj(vec![("path".into(), s(&under("inbox/pick/1/ledger")))]));
            }
            "AddRest" => put(&mut all, "key", s("rest-key")),
            "DraftGrant" => {
                let d = all.clone();
                put(&mut all, "draft", Value::Obj(d));
            }
            _ => {}
        }
        put(&mut all, NAME, s(name));
        all
    }

    const ROOT: &str = if cfg!(windows) { "C:/app" } else { "/app" };

    fn under(rest: &str) -> String {
        format!("{ROOT}/{rest}")
    }

    fn rooms() -> Rooms {
        Rooms::under(ROOT).expect("a place")
    }

    fn ask(all: Vec<(String, Value)>, shell: &Shell) -> Result<Action, String> {
        of(&Value::Obj(all), shell, &rooms())
    }

    fn camel(field: &str) -> String {
        let named = match field {
            "note_md" => "note",
            "scope_md" => "scope",
            other => other,
        };
        let mut out = String::new();
        let mut up = false;
        for c in named.chars() {
            match c {
                '_' => up = true,
                c if up => {
                    out.push(c.to_ascii_uppercase());
                    up = false;
                }
                c => out.push(c),
            }
        }
        out
    }

    #[test]
    fn every_action_there_is_is_taken_or_refused_by_its_own_name() {
        let shell = shell();
        assert_eq!((Action::NAMES.len(), Name::ALL.len()), (162, 162));
        let (mut taken, mut refused) = (0, 0);
        for name in Action::NAMES {
            let got = ask(sample(name), &shell);
            if NOT_TAKEN.contains(name) {
                refused += 1;
                assert_eq!(got.expect_err(name), format!("E_APP_PHONE_NOT_TAKEN \u{b7} {name}"));
                continue;
            }
            taken += 1;
            let a = got.unwrap_or_else(|e| panic!("{name} is taken on a phone: {e}"));
            assert_eq!(a.name(), *name, "victim: a tap that does something other than what it says");
            let shown = format!("{a:?}");
            for (at, _) in shown.match_indices(": \"") {
                let field = shown[..at].rsplit(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or_default();
                let value = shown[at + 3..].split('"').next().unwrap_or_default();
                if let Some(from) = value.strip_suffix("-given") {
                    assert_eq!(from, camel(field), "{name}.{field} was filled from another cell: {shown}");
                }
            }
        }
        assert_eq!((taken, refused), (137, 25));
        assert_eq!(ask(vec![(NAME.to_string(), s("NoSuchThing"))], &shell), Err("not an action: NoSuchThing".to_string()), "a name off the list is said apart from one a phone does not take");
        assert!(ask(Vec::new(), &shell).is_err());
    }

    #[test]
    fn text_that_was_scanned_or_pasted_never_reaches_a_file() {
        let shell = shell();
        let secret = std::env::temp_dir().join(format!("zm-act-secret-{}", std::process::id()));
        std::fs::write(&secret, "zikaron-grant:kept to myself").expect("written");
        let here = secret.display().to_string();
        let texts = [here.clone(), format!(" {here}"), format!("\u{200b}{here}"), format!("file://{here}"), format!("content://{here}"), "../../ledger".to_string(), "zikaron-grant:/etc/hosts".to_string(), " zikaron-grant:\n/etc/hosts".to_string(), String::new()];
        let cells = |name: &str, key: &str, x: &str| {
            let mut all = sample(name);
            all.retain(|(k, _)| k != "path" && k != "place");
            put(&mut all, key, s(x));
            Value::Obj(all)
        };
        let placed = |name: &str, x: Value| {
            let mut all = sample(name);
            put(&mut all, "place", x);
            Value::Obj(all)
        };
        for x in &texts {
            for (name, key) in [("CheckPayload", "code"), ("ImportGrant", "code"), ("VerifyWork", "url")] {
                let st = cells(name, key, x);
                let f = text_trouble(&st).unwrap_or_else(|| panic!("{name} {key} {x:?} is said by name"));
                assert!(!f.human().contains(&here) && f.which().is_some(), "victim: whoever scanned a stranger's code, and had their phone read the file it names: {f:?}");
                assert!(of(&st, &shell, &rooms()).is_err());
                let st = cells(name, "path", x);
                assert!(of(&st, &shell, &rooms()).is_err(), "{name} path {x:?}");
            }
            for name in ["ReadBook", "Diligence"] {
                let given = |k: &str| Value::Obj(vec![(k.into(), s(x))]);
                assert!(of(&placed(name, given("path")), &shell, &rooms()).is_err());
                assert!(of(&placed(name, given("url")), &shell, &rooms()).is_err() && text_trouble(&placed(name, given("url"))).is_some());
                assert!(of(&placed(name, s(x)), &shell, &rooms()).is_err());
            }
            let mut all = sample("CheckPayload");
            put(&mut all, "ledgers", Value::Arr(vec![Value::Null, Value::Obj(vec![("url".into(), s(x))])]));
            assert!(of(&Value::Obj(all.clone()), &shell, &rooms()).is_err() && text_trouble(&Value::Obj(all)).is_some());
        }
        for (name, old) in [("CheckPayload", "typed"), ("ImportGrant", "typed"), ("ReadBook", "dir"), ("Diligence", "dir")] {
            let mut all = sample(name);
            put(&mut all, old, s(&here));
            assert_eq!(ask(all, &shell), Err(format!("{name} takes no {old} on a phone")));
        }
        for path in ["kept/ledger", "inbox/pick/1/../../../home", "inbox/pick/1", "outbox/1/a", "inbox/pick/1/a\nb"].map(under) {
            for name in ["CheckPayload", "ImportGrant", "VerifyWork"] {
                let mut all = sample(name);
                put(&mut all, "path", s(&path));
                assert_eq!(ask(all, &shell), Err("E_APP_PHONE_NOT_HANDED_IN \u{b7} path".to_string()), "{name} {path}");
            }
        }
        let mut all = sample("VerifyWork");
        all.retain(|(k, _)| k != "path");
        put(&mut all, "url", s("https://records.example/zikaron"));
        assert!(matches!(ask(all, &shell), Ok(Action::VerifyWork { path, .. }) if path == "https://records.example/zikaron/"));
        let mut all = sample("CheckPayload");
        put(&mut all, "ledgers", Value::Arr(vec![Value::Null, Value::Obj(vec![("path".into(), s(&under("inbox/pick/2/ledger")))])]));
        assert!(matches!(ask(all, &shell), Ok(Action::CheckPayload { ledgers, .. }) if ledgers == format!("\n{}", under("inbox/pick/2/ledger"))), "each place stays on its own hop");
        let _ = std::fs::remove_file(&secret);
    }

    #[test]
    fn a_cell_missing_or_in_another_shape_is_refused_by_its_name() {
        let shell = shell();
        let without = |name: &str, key: &str| {
            let mut all = sample(name);
            all.retain(|(k, _)| k != key);
            ask(all, &shell)
        };
        let with = |name: &str, key: &str, v: Value| {
            let mut all = sample(name);
            put(&mut all, key, v);
            ask(all, &shell)
        };
        assert_eq!(without("ExportGrantFile", "sealTo"), Err("sealTo is missing or not text".to_string()), "victim: a grant file handed out unsealed because a cell was misspelled");
        assert_eq!(with("SendBatch", "count", s("3")), Err("count is missing or not a whole number".to_string()));
        assert_eq!(with("SetAutoAnchor", "on", s("yes")), Err("on is missing or not true or false".to_string()));
        assert_eq!(with("ConfirmIdentity", "answers", Value::Arr(vec![s("word")])), Err("each answer is [place, word]".to_string()));
        assert_eq!(with("SwitchRole", "to", s("buyer")), Err("to is not a seat: buyer".to_string()));
        assert_eq!(with("SetLang", "lang", s("fr")), Err("lang is zh or en, not fr".to_string()));
        assert!(without("ConfirmIdentity", "label").is_ok(), "a name is optional");
        assert!(matches!(without("DraftGrant", "termsFile"), Ok(Action::DraftGrant { terms_file: None, .. })));
    }

    #[test]
    fn a_figure_past_what_json_holds_is_read_from_its_digits() {
        let shell = shell();
        let sweep = |v: Value| {
            let mut all = sample("Rotate");
            put(&mut all, "step", s("sweep"));
            put(&mut all, "chain", Value::Int(10));
            put(&mut all, "value", v);
            ask(all, &shell)
        };
        let whole = "123456789012345678901234567890";
        assert_eq!(sweep(s(whole)), Ok(Action::Rotate { step: RotateStep::Sweep { chain: 10, value: 123_456_789_012_345_678_901_234_567_890 } }), "victim: a balance over 0.009 ETH that cannot be moved");
        assert_eq!(sweep(Value::Int(0)), Ok(Action::Rotate { step: RotateStep::Sweep { chain: 10, value: 0 } }));
        for bad in ["", "-1", "1.5", "0x10", "340282366920938463463374607431768211456"] {
            assert!(sweep(s(bad)).is_err(), "{bad:?}");
        }
        let mut bump = sample("BumpFee");
        put(&mut bump, "cap", s("18446744073709551615"));
        assert!(matches!(ask(bump, &shell), Ok(Action::BumpFee { cap: u64::MAX, .. })));
        let mut bump = sample("BumpFee");
        put(&mut bump, "cap", s("18446744073709551616"));
        assert_eq!(ask(bump, &shell), Err("cap is too large".to_string()));
    }

    #[test]
    fn an_action_that_asks_the_passcode_is_refused_with_none_given() {
        let shell = shell();
        for name in ["DeleteIdentity", "RevealWords", "BackupKey", "ExportBackup", "FaceKey", "FaceConsent"] {
            let mut all = sample(name);
            put(&mut all, "pin", s(""));
            assert_eq!(ask(all, &shell).expect_err(name), format!("E_APP_PHONE_NO_PIN \u{b7} {name}"), "victim: a consent signed by whoever holds an unlocked phone");
        }
        let mut handed = sample("FaceKey");
        put(&mut handed, "pin", s(""));
        put(&mut handed, "signHere", Value::Bool(false));
        assert!(ask(handed, &shell).is_ok(), "a key whose consent came with it is signed for by no passcode here");
    }

    #[test]
    fn a_record_of_no_file_is_refused_by_name() {
        let shell = shell();
        let mut all = sample("RecordWork");
        put(&mut all, "files", Value::Arr(Vec::new()));
        assert_eq!(ask(all, &shell), Err("E_APP_PHONE_NOT_TAKEN \u{b7} RecordWork".to_string()));
    }

    #[test]
    fn a_private_key_may_come_with_the_file_it_leaves_as() {
        let shell = shell();
        let mut all = sample("ImportIdentity");
        all.retain(|(k, _)| k != "words");
        put(&mut all, "key", s("0x11"));
        let form = |all: Vec<(String, Value)>| match ask(all, &shell) {
            Ok(Action::ImportIdentity { form, .. }) => form,
            other => panic!("{other:?}"),
        };
        assert!(matches!(form(all.clone()), ImportForm::PrivateKey { keyfile: None, .. }));
        put(&mut all, "keyfile", Value::Obj(vec![("password".into(), s("a long password")), ("again".into(), s("a long password")), ("dir".into(), s("/out"))]));
        assert!(matches!(form(all.clone()), ImportForm::PrivateKey { keyfile: Some(KeyFileOut { dir, .. }), .. } if dir == "/out"));
        put(&mut all, "keyfile", s("yes"));
        assert_eq!(ask(all.clone(), &shell), Err("keyfile is not an object".to_string()));
        all.retain(|(k, _)| k != "keyfile" && k != "key");
        assert!(matches!(form(all), ImportForm::Keystore { .. }));
    }
}
