use crate::args::Args;
use crate::codes::{Door, Key, Reason};
use crate::out::{self, s, Answer, Said};
use crate::verbs;
use zikaron_glue::door::{Reply, Request};

pub fn ask(a: &Args) -> Answer {
    let home = whole_dir(&a.need(verbs::HOME_FLAG));
    a.meets(&verbs::homed_needs(a.verb()));
    if let Some(refused) = crate::deskport::through_desk(a) {
        return refused;
    }
    if a.verb() == "annotate" {
        if let Some(x) = a.one("subject").filter(|x| x.trim().is_empty()) {
            let token = zikaron_glue::retraction::annotation::Invalid::Shape.token();
            return verbs::rule_refused(zikaron_glue::door::Rule::Annotation, Some(token), Some(&x), None);
        }
    }
    let req = Request { verb: a.verb().to_string(), home: home.display().to_string(), args: read_args(a) };
    let machine = match machine_of(&home) {
        Ok(m) => m,
        Err(_) => return absent(Door::NoMachine, Said::NoMachine),
    };
    let place = zikaron_glue::door::place(&machine, &home);
    let mut door = match zikaron_os::door::connect(&place) {
        Ok(d) => d,
        Err(e) => {
            return match e.kind() {
                std::io::ErrorKind::NotFound if writes_alone(&machine) => absent(Door::Alone, Said::DoorAlone),
                std::io::ErrorKind::NotFound => match crate::sealed::this_machines(&home, &machine) {
                    Err(t) => crate::sealed::refused(&t),
                    Ok(()) => absent(Door::NotOpen, Said::DesktopLocked),
                },
                std::io::ErrorKind::InvalidInput => absent(Door::PathTooLong, Said::DoorPathLong),
                std::io::ErrorKind::PermissionDenied => absent(Door::NotYou, Said::DoorNotYou),
                _ => absent(Door::Broken, Said::DoorBroken),
            };
        }
    };
    if zikaron_glue::door::put(&mut door, &req.to_bytes()).is_err() {
        return absent(Door::Broken, Said::DoorBroken);
    }
    match zikaron_glue::door::take(&mut door).ok().and_then(|b| Reply::of_bytes(&b)) {
        Some(r) => answer_of(r, a.verb(), &home.display().to_string()),
        None => absent(Door::Broken, Said::DoorBroken),
    }
}

pub fn machine_of(home: &std::path::Path) -> Result<std::path::PathBuf, zikaron_os::machine::Unread> {
    let at = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    match at.ancestors().find(|a| a.join(zikaron_seal::writer::MACHINE_FILE).is_file()) {
        Some(m) => Ok(m.to_path_buf()),
        None => zikaron_os::machine::here().map(|(m, _)| m),
    }
}

pub(crate) fn writes_alone(machine: &std::path::Path) -> bool {
    !matches!(zikaron_seal::credential::find(machine), Err(t) if t.code == zikaron_seal::Code::CredentialMissing)
}

pub fn on_desktop() -> Answer {
    out::denied(Reason::OnDesktop, vec![]).telling(Said::OnDesktop.text().to_string())
}

pub(crate) fn read_args(a: &Args) -> Vec<(String, String)> {
    use zikaron_glue::doorverbs::Flag;
    if a.verb() == "kit-export" {
        let _ = verbs::seal_to(a);
        let _ = verbs::originals_wanted(a);
        let _ = verbs::form_of(a);
    }
    let own = verbs::accepts(a.verb(), true).unwrap_or_default();
    let mut out = Vec::new();
    for flag in own.into_iter().filter(|f| *f != verbs::HOME_FLAG) {
        let values: Vec<String> = match zikaron_glue::doorverbs::kind(a.verb(), flag).unwrap_or(Flag::Value) {
            Flag::File if verbs::repeated(a.verb(), flag) => a.many(flag).iter().map(|p| whole_file(p)).collect(),
            Flag::File => a.one(flag).map(|p| whole_file(&p)).into_iter().collect(),
            Flag::Out => a.one(flag).map(|p| whole_place(&p)).into_iter().collect(),
            Flag::Place => a.one(flag).map(|p| if zikaron_glue::doorverbs::takes_address(a.verb(), flag, &p) { p } else { whole_place(&p) }).into_iter().collect(),
            Flag::Value => match (a.verb(), flag) {
                (_, "window-from" | "window-to" | "effective") | ("face-home", "chain") => a.within_ceiling(flag).map(|n| n.to_string()).into_iter().collect(),
                ("kit-export", "entry") => a.many(flag).iter().map(|x| verbs::entry_id_form(x)).collect(),
                ("kit-export", "leave-out") => a.many("leave-out").iter().map(|x| verbs::entry_id_form(x)).collect(),
                ("grant-package", "grant") => a.one(flag).map(|x| verbs::entry_id_form(&x)).into_iter().collect(),
                ("grant-package", "originals") => match a.one(flag).as_deref() {
                    None | Some("none") => Vec::new(),
                    Some(w) if w == crate::GRANT_ORIGINALS_ALL => vec![w.to_string()],
                    Some(_) => out::misuse(Reason::Args, out::Subject::flag("originals"), Said::PackageOriginalsWord),
                },
                ("grant-package", "to") => a.one(flag).map(|t| match zikaron_seal::identities::address(&t) {
                    Some(_) => t,
                    None => out::misuse(Reason::Args, out::Subject::flag("to"), Said::Not20),
                }).into_iter().collect(),
                ("clean", "yes") => crate::grantpack::yes_given(a).then(|| crate::CLEAN_YES.to_string()).into_iter().collect(),
                (verb, _) if verbs::repeated(verb, flag) => a.many(flag),
                _ => a.one(flag).into_iter().collect(),
            },
        };
        out.extend(values.into_iter().map(|v| (flag.to_string(), v)));
    }
    out
}

fn whole_dir(path: &str) -> std::path::PathBuf {
    match std::fs::canonicalize(path) {
        Ok(p) if p.is_dir() => p,
        _ => out::misuse(Reason::Unreadable, out::typed(path), Said::Unreadable),
    }
}

fn whole_file(path: &str) -> String {
    match std::fs::canonicalize(path) {
        Ok(p) if p.is_file() && std::fs::File::open(&p).is_ok() => p.display().to_string(),
        _ => out::misuse(Reason::Unreadable, out::typed(path), Said::Unreadable),
    }
}

fn whole_place(path: &str) -> String {
    match std::path::absolute(path) {
        Ok(p) => p.display().to_string(),
        Err(_) => out::misuse(Reason::Unreadable, out::typed(path), Said::Unreadable),
    }
}

fn done(answer: &str) -> Answer {
    answered(answer, None)
}

fn answered(answer: &str, refused: Option<Reason>) -> Answer {
    match zikaron::json::parse(answer.as_bytes()) {
        Ok(zikaron::json::Value::Obj(members)) => {
            let exit = if refused.is_some() { crate::codes::Exit::Unanswered } else { crate::codes::Exit::Affirmed };
            out::shaped(exit, refused, members)
        }
        _ => absent(Door::Broken, Said::DoorBroken),
    }
}

fn judged(answer: &str, code: &str, network: bool) -> Answer {
    let reason = crate::codes_own::desk_reason(code).map(|(r, _)| r).unwrap_or(Reason::Failed);
    match zikaron::json::parse(answer.as_bytes()) {
        Ok(zikaron::json::Value::Obj(members)) => {
            let exit = if network { crate::codes::Exit::Unanswered } else { crate::codes::Exit::Denied };
            out::shaped(exit, Some(reason), members)
        }
        _ => absent(Door::Broken, Said::DoorBroken),
    }
}

pub(crate) fn absent(why: Door, said: Said) -> Answer {
    out::unanswered(Reason::Desktop, vec![(Key::Detail, s(why.as_str()))]).telling(said.text().to_string())
}

pub fn reason_word(code: &str) -> &'static str {
    crate::codes_own::desk_reason(code).map(|(r, _)| r.as_str()).unwrap_or(Reason::Failed.as_str())
}

pub fn answer_of(r: Reply, verb: &str, home: &str) -> Answer {
    let next = match &r {
        Reply::Refused { next: Some((zh, en)), .. } => Some(out::pick(zh.clone(), en.clone())),
        _ => None,
    };
    let a = reply_answer(r, verb, home);
    match next {
        Some(line) => a.told_after(line),
        None => a,
    }
}

fn reply_answer(r: Reply, verb: &str, home: &str) -> Answer {
    match r {
        Reply::Wrote { entry_id, ledger, seq } => verbs::wrote(&entry_id, &ledger, seq, true),
        Reply::Noticed { entry_id, ledger, tx, notice, withdrawn } => crate::issuing::noticed_answer(&entry_id, &ledger, &tx, &notice, withdrawn),
        Reply::Anchored { tx, block } => verbs::anchored(&tx, Some(block)),
        Reply::Reverted { tx, status } => verbs::tx_failed(&tx, status),
        Reply::NotYet { tx, waited } => verbs::tx_not_yet(&tx, waited),
        Reply::Unheard { tx, detail } => verbs::tx_unheard(&tx, &detail),
        Reply::Voided { tx } => verbs::tx_void(&tx),
        Reply::OnChain { names, tx, block } => verbs::on_chain(&names, &tx, block),
        Reply::Beside { reply, held, owed } => crate::sealedsend::beside(answer_of(*reply, verb, home), &held, &owed),
        Reply::Kit { kit_id, path, entries, files, dropped, originals, left_out, companion } => {
            let a = verbs::kit_written(&dropped, entries, files, &kit_id, &path).with(vec![
                (Key::Originals, zikaron::json::Value::Arr(originals.iter().map(|x| s(x)).collect())),
                (Key::LeftOut, zikaron::json::Value::Arr(left_out.iter().map(|x| s(x)).collect())),
            ]);
            match companion {
                Some(c) => a.with(vec![(Key::Companion, s(&c))]),
                None => a,
            }
        }
        Reply::Verified { kit_id, entries, records, taken, unanswered, work } => {
            let a = verbs::records_answer(&kit_id, entries, &records, &unanswered);
            let a = match taken {
                Some(t) => verbs::with_taken(a, &t.names, &t.path),
                None => a,
            };
            with_work(a, work)
        }
        Reply::KitRefused { verdict, subject } => verbs::kit_refused(&verdict, subject.as_deref()),
        Reply::Entries { entries, rejected, records, unanswered, work } => with_work(verbs::entries_answer(entries, &rejected, &records, &unanswered), work),
        Reply::Queued { count } => verbs::queued(count),
        Reply::OnDesktop => on_desktop(),
        Reply::Refused { code, tail, network, zh, en, .. } if verb == "anchor" && code != zikaron_glue::door::OUTCOME_LOST => crate::sealedsend::send_refused(&code, &tail, network, out::pick(zh, en)),
        Reply::Refused { code, tail, network, own: Some(own), .. } => crate::named::of(own, &code, &tail, network, home),
        Reply::Refused { tail, zh, en, landing: Some(landing), .. } => out::denied(crate::codes_own::landing_reason(&landing), vec![(Key::Detail, s(&tail))]).telling(out::pick(zh, en)),
        Reply::Refused { code, tail, network, zh, en, .. } => match crate::codes_own::desk_reason(&code) {
            Some((reason, token)) => {
                let mut members = Vec::new();
                if let Some(t) = token {
                    members.push((Key::Token, s(t)));
                }
                members.push((Key::Detail, s(&tail)));
                let a = if network { out::unanswered(reason, members) } else { out::denied(reason, members) };
                a.telling(out::pick(zh, en))
            }
            None if crate::deskport::is_local(verb) => {
                let members = vec![(Key::Detail, s(&tail))];
                let a = if network { out::unanswered(Reason::Failed, members) } else { out::denied(Reason::Failed, members) };
                a.telling(out::pick(format!("未完成:{zh}"), format!("Not done: {en}")))
            }
            None => absent(Door::Broken, Said::DoorBroken),
        },
        Reply::RuleRefused { rule, token, entry_id, names, zh, en } => verbs::rule_refused(rule, token.as_deref(), entry_id.as_deref(), names.as_deref()).telling(out::pick(zh, en)),
        Reply::Closed => absent(Door::Closed, Said::DesktopClosed),
        Reply::GrantPackage { path, kit_id, files, originals, left_out, sealed } => crate::grantpack::package_written(&path, &kit_id, files, &originals, &left_out, sealed),
        Reply::Cleaned { done, removed, kept } => crate::grantpack::cleaned(done, &removed, &kept),
        Reply::Face { table, moment, omitted } => crate::faceverbs::table_answer(table.as_bytes(), moment, &omitted),
        Reply::Done { answer } => done(&answer),
        Reply::Unchecked { answer, unread } if verb == "publish-check" => answered(&answer, Some(Reason::Unchecked)).telling(out::pick(format!("有 {unread} 个文件缺失或不一致。"), format!("{unread} files missing or different."))),
        Reply::Unchecked { answer, unread } => answered(&answer, Some(Reason::Unchecked)).telling(out::pick(format!("有 {unread} 处核验未完成:请查看各行的 reason。"), format!("{unread} not checked: see each row's reason."))),
        Reply::Judged { answer, code, network, zh, en } => judged(&answer, &code, network).telling(out::pick(zh, en)),
        Reply::Joined { joined, read } => crate::faceverbs::joined_answer(joined, &read.iter().map(|r| (r.root.clone(), r.moment, r.omitted.clone())).collect::<Vec<_>>()),
    }
}

fn with_work(a: Answer, work: Option<zikaron_glue::door::WorkSeen>) -> Answer {
    match work {
        Some(w) => {
            let mut m = Vec::new();
            if let Some(found) = w.found {
                m.push((Key::WorkFound, zikaron::json::Value::Bool(found)));
            }
            if let Some(f) = &w.file {
                m.push((Key::FileFound, zikaron::json::Value::Bool(f.found)));
                m.push((Key::FileDigest, s(&f.digest)));
                if let Some(e) = &f.entry {
                    m.push((Key::FileEntryId, s(e)));
                }
            }
            m.push((Key::Mismatches, zikaron::json::Value::Arr(w.mismatches.iter().map(|x| s(x)).collect())));
            let failed = w.found == Some(false) || w.file.as_ref().is_some_and(|f| !f.found);
            let a = a.with(m);
            match (failed, a.value) {
                (true, zikaron::json::Value::Obj(ms)) => out::shaped(crate::codes::Exit::Denied, Some(Reason::Records), ms).telling(Said::WorkNotMatched.text().to_string()),
                (_, value) => out::Answer { value, ..a },
            }
        }
        None => a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_carries_the_machines_mark_is_its_own_machine_folder() {
        let at = std::env::temp_dir().join(format!("zk-cli-machine-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        let own = at.join("own");
        std::fs::create_dir_all(own.join("ledger")).expect("folders");
        let mark = |d: &std::path::Path| zikaron_glue::landing::land_bytes(&d.join(zikaron_seal::writer::MACHINE_FILE), "0".repeat(32).as_bytes()).expect("a mark");
        mark(&at);
        let of = |p: &std::path::Path| machine_of(p).expect("a machine folder");
        let real = |p: &std::path::Path| std::fs::canonicalize(p).expect("there");
        assert_eq!(of(&own), real(&at), "the one above, as before");
        mark(&own);
        assert_eq!((of(&own), of(&own.join("ledger"))), (real(&own), real(&own)), "victim: one who opened the window on a folder of their own and whose command line looked elsewhere for the credential");
        let _ = std::fs::remove_dir_all(&at);
    }
    use zikaron_glue::doorverbs::{kind, Flag, HOME};

    fn args(v: &[&str]) -> Args {
        Args::read(v.iter().map(std::ffi::OsString::from).collect())
    }

    #[test]
    fn every_path_flag_goes_whole_by_the_kind_its_row_declares() {
        let paths: Vec<(&str, &str, Flag)> = HOME.iter().flat_map(|(v, fl)| fl.iter().filter(|(_, k)| k.is_path()).map(move |(f, k)| (*v, *f, *k))).collect();
        assert_eq!(
            paths,
            vec![
                ("history", "file", Flag::File),
                ("history", "dir", Flag::Place),
                ("history", "repo", Flag::Place),
                ("grant", "terms-file", Flag::Place),
                ("kit-export", "out", Flag::Out),
                ("kit-verify", "kit", Flag::Place),
                ("kit-verify", "originals-to", Flag::Place),
                ("kit-verify", "file", Flag::Place),
                ("grant-package", "out", Flag::Out),
                ("key-new", "mnemonic-out", Flag::Out),
                ("key-import", "mnemonic-file", Flag::Place),
                ("key-import", "keystore", Flag::Place),
                ("key-import", "keystore-passphrase-file", Flag::Place),
                ("vault-backup-peek", "file", Flag::File),
                ("vault-backup-peek", "backup-password-file", Flag::Place),
                ("ledger-fetch", "file", Flag::File),
                ("ledger-fetch", "backup-password-file", Flag::Place),
                ("adopt", "dir", Flag::Place),
                ("mirror-export", "out", Flag::Out),
                ("home-change", "dir", Flag::Place),
                ("home-move", "dir", Flag::Place),
                ("rest-add", "rest-key-file", Flag::Place),
                ("publish-check", "kit", Flag::Place),
                ("repo-add", "dir", Flag::Place),
                ("held-import", "file", Flag::Place),
                ("held-import", "dir", Flag::Place),
                ("held-upstream", "dir", Flag::Place),
                ("book-read", "dir", Flag::Place),
                ("diligence", "dir", Flag::Place),
                ("diligence", "snapshot", Flag::Out),
            ],
            "the path flags and their kinds"
        );
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let roundabout = |name: &str| dir.join("src").join("..").join(name).display().to_string();
        let file = std::fs::canonicalize(dir.join("Cargo.toml")).expect("there").display().to_string();
        let place = |p: &str| std::path::absolute(p).expect("absolute").display().to_string();
        let got = |v: &[&str]| read_args(&args(v));
        let pick = |a: &[(String, String)], f: &str| a.iter().find(|(k, _)| k == f).map(|(_, v)| v.clone());
        let h = got(&["history", "--home", "/h", "--file", &roundabout("Cargo.toml"), "--note", "n"]);
        assert_eq!(pick(&h, "file"), Some(file), "history --file: the file it is");
        assert_eq!(pick(&h, "note"), Some("n".to_string()), "a value goes as given");
        let k = got(&["kit-export", "--home", "/h", "--out", "rel/out"]);
        assert_eq!(pick(&k, "out"), Some(place("rel/out")), "kit-export --out: absolute");
        let v = got(&["kit-verify", "--home", "/h", "--kit", "a.zkit", "--originals-to", "rel/o"]);
        assert_eq!((pick(&v, "kit"), pick(&v, "originals-to")), (Some(place("a.zkit")), Some(place("rel/o"))), "kit-verify: both absolute");
        let url = got(&["kit-verify", "--home", "/h", "--kit", "https://records.example.org/kit/"]);
        assert_eq!(pick(&url, "kit"), Some("https://records.example.org/kit/".to_string()), "kit-verify: an address goes as given, by the one judgment of what an address is");
        let two = got(&["history", "--home", "/h", "--file", &roundabout("Cargo.toml"), "--file", &roundabout("Cargo.toml")]);
        assert_eq!(two.iter().filter(|(k, _)| k == "file").count(), 2, "history --file: each one given goes");
        let none = got(&["kit-verify", "--home", "/h"]);
        assert!(none.is_empty(), "a place not given goes as nothing");
        let g = got(&["grant-package", "--home", "/h", "--out", "rel/p"]);
        assert_eq!(pick(&g, "out"), Some(place("rel/p")), "grant-package --out: absolute");
        let w = got(&["key-import", "--home", "/h", "--mnemonic-file", "rel/words"]);
        assert_eq!((pick(&w, "mnemonic-file"), pick(&w, "keystore")), (Some(place("rel/words")), None), "the secret file goes as its place, never its text; the one not given goes as nothing");
        let n = got(&["key-new", "--home", "/h", "--mnemonic-out", "rel/words"]);
        assert_eq!(pick(&n, "mnemonic-out"), Some(place("rel/words")), "key-new --mnemonic-out: absolute");
        assert_eq!(kind("kit-export", "note"), Some(Flag::Value));
        assert_eq!(kind("kit-export", "nope"), None);
    }
}
