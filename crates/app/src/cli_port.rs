use crate::action::{Action, Applied};
use crate::fault::{Fault, Known};
use crate::shell::Shell;
use crate::task::{Kind, Outcome};
use zikaron_cli::codes::{Key, Reason};
use zikaron_cli::deskport::{Misuse, Port};
use zikaron_cli::out::{self, Answer, Said};
use zikaron_glue::door::Reply;

fn tell_asks(w: &crate::lang::Words) {
    zikaron_cli::out::tell_later(&zikaron_cli::out::pick(w.zh.clone(), w.en.clone()));
}

pub fn install() {
    crate::own::tell_asks_later(tell_asks);
    crate::own::asks_out();
    static DESK: Desk = Desk;
    zikaron_cli::deskport::install(&DESK);
}

struct Desk;

impl Port for Desk {
    fn check(&self, verb: &str, args: &[(String, String)]) -> Result<(), Misuse> {
        if verb == STATUS {
            return Ok(());
        }
        if verb == BUILD {
            return crate::cli_local::build_of(args).map(|_| ());
        }
        crate::cli_local::action_of(verb, args).map(|_| ())
    }

    fn run(&self, verb: &str, args: &[(String, String)], data: Option<&str>) -> Answer {
        run(verb, args, data)
    }
}

const STATUS: &str = "vault-status";

const PEEK: &str = "vault-backup-peek";

const BUILD: &str = zikaron_cli::verbs_own::BUILD;

fn opened(now: u64) -> Result<crate::keybox::Opened, zikaron_seal::Trouble> {
    match zikaron_cli::sealed::passcode() {
        Some(pin) => crate::keybox::open_with_passcode(pin),
        None => zikaron_cli::sealed::by_credential(now, crate::keybox::open_with_credential),
    }
}

fn machine_of(data: &str) -> std::path::PathBuf {
    let dir = match std::fs::canonicalize(data) {
        Ok(p) if p.is_dir() => p,
        _ => out::misuse(Reason::Unreadable, out::typed(data), Said::Unreadable),
    };
    let vaults: Vec<String> = std::fs::read_dir(&dir)
        .map(|d| d.flatten().filter(|e| e.path().is_file()).filter_map(|e| e.file_name().to_str().and_then(crate::places::keybox_file_account).map(str::to_string)).collect())
        .unwrap_or_default();
    let account = match zikaron_seal::credential::find(&dir) {
        Ok(a) if vaults.contains(&a) => a,
        _ if vaults.iter().any(|a| a == crate::places::ACCOUNT) => crate::places::ACCOUNT.to_string(),
        _ => match vaults.first() {
            Some(a) => a.clone(),
            None => out::misuse(Reason::Args, out::Subject::flag(zikaron_cli::verbs_own::DATA), Said::NotAMachine),
        },
    };
    let want = crate::places::Places { key_account: account, machine_dir: Some(dir.clone()), user_home: None };
    if !crate::places::set(want) && !crate::home::machine_dir().is_ok_and(|m| zikaron_os::same_folder(&m, &dir)) {
        out::misuse(Reason::Args, out::Subject::flag(zikaron_cli::verbs_own::DATA), Said::NotAMachine);
    }
    dir
}

fn acted(verb: &str, args: &[(String, String)]) -> Action {
    match crate::cli_local::action_of(verb, args) {
        Ok(a) => a,
        Err((flag, reason, said)) => out::misuse(reason, out::Subject::flag(flag), said),
    }
}

fn run(verb: &str, args: &[(String, String)], data: Option<&str>) -> Answer {
    crate::lock::as_command_line();
    if verb == BUILD {
        return built(args);
    }
    let machine = data.map(machine_of);
    if verb == PEEK {
        return peeked(verb, args);
    }
    if machine.is_none() {
        out::misuse(Reason::Args, out::Subject::flag(zikaron_cli::verbs_own::DATA), Said::Missing);
    }
    let now = crate::lastread::now_secs();
    if verb == STATUS {
        return status(now);
    }
    let opened = match opened(now) {
        Ok(o) => o,
        Err(t) => return zikaron_cli::sealed::refused(&t),
    };
    let act = acted(verb, args);
    let mut shell = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
    crate::action::start(&mut shell);
    let booted = settle(&mut shell);
    let act = match crate::cli_local::filled(&shell, act).and_then(|a| open_here(&shell, args).map(|()| a)) {
        Ok(a) => a,
        Err(f) => return zikaron_cli::desk::answer_of(crate::door::refused(&f), verb, ""),
    };
    if crate::action::audit_first(&shell, &act) {
        if let Applied::Started(k) = crate::action::apply(&mut shell, Action::Audit) {
            if let Some(Err(f)) = settle_kind(&mut shell, k).into_iter().rev().find(|o| o.kind == k).map(|o| o.result) {
                return zikaron_cli::desk::answer_of(crate::door::refused(&f), verb, "");
            }
        }
    }
    if crate::action::face_first(&act) {
        if let Applied::Started(k) = crate::action::apply(&mut shell, Action::FaceReread) {
            let _ = settle_kind(&mut shell, k);
        }
    }
    let reply = match crate::cli_local::met_at_boot(&act, &booted) {
        Some(r) => r,
        None => {
            if act.takes_turn() {
                match shell.take_turn() {
                    Ok(()) => {}
                    Err(f) if f.which() == Some(Known::CliWriting) => return zikaron_cli::sealed::refused(&desktop_writes(&shell)),
                    Err(f) => return zikaron_cli::desk::answer_of(crate::door::refused(&f), verb, ""),
                }
            } else if crate::cli_local::writes_home(verb) {
                if let Err(t) = writer_here(&mut shell) {
                    return zikaron_cli::sealed::refused(&t);
                }
            }
            if act == Action::Upgrade {
                shell.opened = Some(opened);
                walk(&mut shell)
            } else {
                applied(&mut shell, act, opened, verb, args)
            }
        }
    };
    let _ = settle_kind(&mut shell, Kind::Keep);
    let home = shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default();
    let answer = zikaron_cli::desk::answer_of(reply, verb, &home);
    if answer.exit == zikaron_cli::codes::Exit::Affirmed && crate::cli_local::names_home(verb) && !home.is_empty() {
        return answer.with(vec![(Key::Path, out::s(&home))]);
    }
    answer
}

fn built(args: &[(String, String)]) -> Answer {
    let b = match crate::cli_local::build_of(args) {
        Ok(b) => b,
        Err((flag, reason, said)) => out::misuse(reason, out::Subject::flag(flag), said),
    };
    let Some(pin) = zikaron_cli::sealed::passcode().map(crate::secret::Secret::of) else {
        out::misuse(Reason::Args, out::Subject::flag(zikaron_cli::verbs_own::PASSCODE_FILE), Said::Missing)
    };
    let data = match zikaron_cli::sealed::machine_here() {
        Ok(m) => m,
        Err(a) => return a,
    };
    let refused = |f: &Fault| zikaron_cli::desk::answer_of(crate::door::refused(f), BUILD, "");
    let fresh = match crate::keybox::state() {
        Ok(crate::keybox::State::Absent) => true,
        Ok(_) => false,
        Err(f) => return refused(&f),
    };
    if fresh {
        if b.words.is_none() {
            out::misuse(Reason::Args, out::Subject::Flags(WORDS.to_vec()), Said::OneOf);
        }
        if let Some(t) = crate::keybox::pin_trouble(pin.expose()) {
            return refused(&Fault::known(Known::PinShape, t.as_str().to_string()));
        }
    } else {
        if let Err(t) = crate::keybox::open_with_passcode(pin.expose()) {
            return zikaron_cli::sealed::refused(&t);
        }
        if first_run_done() {
            return refused(&Fault::known(Known::PinSet, data.display().to_string()));
        }
    }
    if let Some(crate::cli_local::Words::Given(w)) = &b.words {
        if let Err(f) = crate::identity::from_words(w.expose()) {
            return refused(&f);
        }
    }
    let mut shell = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
    crate::action::start(&mut shell);
    let _ = settle(&mut shell);
    let seated = |shell: &Shell| shell.identities.as_ref().and_then(crate::identity::now_row).map(|(r, _)| r);
    if !fresh {
        let given: Vec<&'static str> = CONTINUE_REFUSES.iter().copied().filter(|f| args.iter().any(|(k, _)| k == f)).collect();
        if seated(&shell).is_some() && !given.is_empty() {
            out::misuse(Reason::Args, out::Subject::Flags(given), Said::BuildContinues);
        }
    } else {
        match step(&mut shell, Action::SetPin { pin: pin.clone(), again: pin }) {
            Applied::Unlocked => {}
            other => return zikaron_cli::desk::answer_of(said(&shell, BUILD, args, &other), BUILD, ""),
        }
    }
    if seated(&shell).is_none() {
        let identity = match b.words {
            Some(crate::cli_local::Words::Given(w)) => Action::ImportIdentity { form: crate::action::ImportForm::Words(w), seat: crate::roles::Role::Author, label: b.label, network: b.network.clone() },
            Some(crate::cli_local::Words::Out(out)) => Action::MakeIdentity { label: b.label, role: None, out },
            None => out::misuse(Reason::Args, out::Subject::Flags(WORDS.to_vec()), Said::OneOf),
        };
        let made = step(&mut shell, identity);
        if !matches!(made, Applied::IdentityMade { .. }) {
            return zikaron_cli::desk::answer_of(said(&shell, BUILD, args, &made), BUILD, "");
        }
    }
    if shell.machine.network.is_none() {
        let chosen = step(&mut shell, Action::ChooseNetwork { name: b.network.clone() });
        if !matches!(chosen, Applied::NetworkChosen { .. }) {
            return zikaron_cli::desk::answer_of(said(&shell, BUILD, args, &chosen), BUILD, "");
        }
    }
    if shell.unfetched.is_some() {
        let _ = step(&mut shell, Action::CheckTail { every: true });
    }
    let entry = if shell.unfetched.is_some() || shell.rooted {
        None
    } else {
        match step(&mut shell, Action::Genesis { statement: b.statement }) {
            Applied::Genesised { id, .. } => Some(id),
            other => return zikaron_cli::desk::answer_of(said(&shell, BUILD, args, &other), BUILD, ""),
        }
    };
    let _ = settle_kind(&mut shell, Kind::Keep);
    let Some(row) = seated(&shell) else { return refused(&Fault::known(Known::NoIdentity, String::new())) };
    let seats: Vec<(crate::roles::Role, crate::key::Address)> = row.seats().into_iter().filter_map(|s| row.address(s).map(|a| (s, a))).collect();
    let network = shell.machine.network.clone().unwrap_or(b.network);
    let left = crate::cli_local::build_left(shell.unfetched.as_ref());
    let answer = zikaron_cli::desk::answer_of(crate::cli_local::built(&shell, &row.id, &seats, &network, entry.as_deref(), left, &data), BUILD, "");
    match left {
        crate::cli_local::BuildLeft::Rooted => answer,
        crate::cli_local::BuildLeft::TailUnchecked => answer.telling(Said::TailUnchecked.text().to_string()),
        crate::cli_local::BuildLeft::NewerElsewhere => answer.telling(Said::LedgerElsewhere.text().to_string()),
    }
}

fn first_run_done() -> bool {
    let Some((row, seat)) = crate::register::view().ok().and_then(|r| crate::identity::now_row(&r)) else { return false };
    let Some(home) = row.home(seat).and_then(|d| crate::home::Home::open(&d).ok()) else { return false };
    crate::ledgerx::rooted(&home) && matches!(crate::restorex::read(&home), Ok(None))
}

const WORDS: [&str; 2] = ["mnemonic-file", "mnemonic-out"];

const CONTINUE_REFUSES: [&str; 4] = ["mnemonic-file", "mnemonic-out", "label", "name"];

fn step(shell: &mut Shell, act: Action) -> Applied {
    let got = crate::action::apply(shell, act);
    let Applied::Started(mut kind) = got else { return got };
    loop {
        let landed = settle_kind(shell, kind);
        let back = if crate::cli_local::back_said(kind) {
            shell.said.remove(&kind)
        } else if crate::cli_local::back_vault(kind) {
            shell.vault_said.take()
        } else if crate::cli_local::back_gate(kind) {
            shell.gate_said.take()
        } else {
            None
        };
        match back {
            Some(Applied::Started(k)) if shell.tasks.in_flight(k) => kind = k,
            Some(a) => return a,
            None => {
                return match landed.iter().rev().find(|o| o.kind == kind && !o.stale).map(|o| &o.result) {
                    Some(Err(f)) => Applied::Trouble(f.clone()),
                    _ => Applied::Trouble(Fault::known(Known::OutcomeLost, kind.as_str().to_string())),
                }
            }
        }
    }
}

fn peeked(verb: &str, args: &[(String, String)]) -> Answer {
    let reply = match acted(verb, args) {
        Action::PeekBackup { path, password } => {
            let got = crate::backup::peek(std::path::Path::new(&path), password.expose()).map(|summary| crate::task::Done::BackupSeen { path, summary });
            crate::cli_local::landed(&got).unwrap_or_else(|| lost(Kind::Backup))
        }
        _ => lost(Kind::Backup),
    };
    zikaron_cli::desk::answer_of(reply, verb, "")
}

fn status(now: u64) -> Answer {
    let read = crate::keybox::state().and_then(|s| crate::keybox::tries_left().map(|t| (s, t)));
    let (state, left) = match read {
        Ok(x) => x,
        Err(f) => return zikaron_cli::desk::answer_of(crate::door::refused(&f), STATUS, ""),
    };
    let locked = matches!(state, crate::keybox::State::LockedOut);
    let wrong = crate::keybox::WRONG_LIMIT.saturating_sub(left);
    let tried = opened(now);
    if let (Some(_), Err(t)) = (zikaron_cli::sealed::passcode(), &tried) {
        return zikaron_cli::sealed::refused(t);
    }
    let listed = tried.ok().and_then(|_| crate::register::view().ok()).map(|view| {
        let primary = crate::keybox::primary().ok().flatten().map(|(p, _)| p);
        crate::cli_local::keys(&view, primary.as_deref(), None)
    });
    zikaron_cli::desk::answer_of(crate::cli_local::status(locked, wrong, listed), STATUS, "")
}

fn open_here(shell: &Shell, args: &[(String, String)]) -> Result<(), Fault> {
    let Some(given) = args.iter().find(|(k, _)| k == "ledger").map(|(_, v)| std::path::Path::new(v)) else { return Ok(()) };
    match shell.home.as_ref() {
        Some(h) if crate::home::same_place(h.root(), given) || crate::home::same_place(&h.dir(crate::home::Slot::Ledger), given) => Ok(()),
        _ => Err(Fault::known(Known::HomeNotOpen, given.display().to_string())),
    }
}

fn desktop_writes(shell: &Shell) -> zikaron_seal::Trouble {
    zikaron_seal::Trouble::new(zikaron_seal::Code::HomeHeld, shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default())
}

fn writer_here(shell: &mut Shell) -> Result<(), zikaron_seal::Trouble> {
    let held = desktop_writes(shell);
    let (Some(home), Some(lock)) = (shell.home.as_ref(), shell.lock.as_mut()) else { return Ok(()) };
    if lock.mode() == crate::lock::Mode::OtherMachine || lock.held() {
        return Ok(());
    }
    match lock.regain(home) {
        Ok(true) => Ok(()),
        Ok(false) if lock.mode() == crate::lock::Mode::OtherMachine => Ok(()),
        _ => Err(held),
    }
}

fn running(shell: &Shell) -> Vec<Kind> {
    shell.tasks.flying().into_iter().filter(|k| *k != Kind::Regain).collect()
}

fn settle(shell: &mut Shell) -> Vec<Outcome> {
    let mut landed = Vec::new();
    loop {
        landed.extend(shell.drain());
        if running(shell).is_empty() {
            return landed;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn lost(k: Kind) -> Reply {
    crate::door::refused(&Fault::known(Known::OutcomeLost, k.as_str().to_string()))
}

fn walk(shell: &mut Shell) -> Reply {
    for k in crate::upgradex::WALKED {
        shell.failed.remove(&k);
    }
    let mut walked = crate::action::Walked::default();
    loop {
        match crate::action::upgrade_turn(shell, &mut walked) {
            crate::action::UpTurn::Answer(got) => return said(shell, "migrate", &[], &got),
            crate::action::UpTurn::Wait(k) => {
                let _ = settle_kind(shell, k);
            }
            crate::action::UpTurn::Act(a) => match crate::action::apply(shell, a) {
                Applied::Started(k) | Applied::Refused(k) => {
                    let _ = settle_kind(shell, k);
                }
                Applied::Trouble(f) if f.which() != Some(Known::TooEarly) => return crate::door::refused(&f),
                _ => {}
            },
        }
    }
}

fn applied(shell: &mut Shell, act: Action, opened: crate::keybox::Opened, verb: &str, args: &[(String, String)]) -> Reply {
    let reads = act.reads_only();
    let then_to = match &act {
        Action::VerifyWork { then_to, .. } => then_to.trim().to_string(),
        _ => String::new(),
    };
    let got = crate::cli_local::resumed(crate::action::apply_opened(shell, act, opened));
    let got = match got {
        Applied::Refused(k) if reads && shell.tasks.in_flight(k) => Applied::Started(k),
        other => other,
    };
    let Applied::Started(mut kind) = got else { return said(shell, verb, args, &got) };
    loop {
        let landed = settle_kind(shell, kind);
        let own = landed.iter().rev().find(|o| o.kind == kind && !o.stale);
        let back = if crate::cli_local::back_said(kind) {
            Some(shell.said.remove(&kind))
        } else if crate::cli_local::back_vault(kind) {
            Some(shell.vault_said.take())
        } else if crate::cli_local::back_gate(kind) {
            Some(shell.gate_said.take())
        } else {
            None
        };
        if let Some(back) = back {
            match back {
                Some(Applied::Started(k)) if shell.tasks.in_flight(k) => {
                    kind = k;
                    continue;
                }
                Some(a) => return said(shell, verb, args, &a),
                None => {
                    return match own.map(|o| &o.result) {
                        Some(Err(f)) => crate::door::refused(f),
                        _ => lost(kind),
                    }
                }
            }
        }
        let reply = match own {
            Some(o) => crate::cli_local::landed_here(shell, &o.result).unwrap_or_else(|| lost(kind)),
            None => lost(kind),
        };
        if let (Reply::Verified { .. } | Reply::Entries { .. }, Some(crate::task::Done::Verified(v)), false) = (&reply, own.and_then(|o| o.result.as_ref().ok()), then_to.is_empty()) {
            let take = Action::ExtractOriginals { kit: v.path.clone(), to: then_to };
            return match crate::action::apply(shell, take) {
                Applied::Started(k) => {
                    let landed = settle_kind(shell, k);
                    match landed.iter().rev().find(|o| o.kind == k && !o.stale) {
                        Some(o) => crate::door::extracted_reply(&o.result, reply),
                        None => lost(k),
                    }
                }
                other => said(shell, verb, args, &other),
            };
        }
        return reply;
    }
}

fn settle_kind(shell: &mut Shell, kind: Kind) -> Vec<Outcome> {
    let mut landed = Vec::new();
    loop {
        landed.extend(shell.drain());
        if !shell.tasks.flying().contains(&kind) {
            landed.extend(shell.drain());
            return landed;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn said(shell: &Shell, verb: &str, args: &[(String, String)], got: &Applied) -> Reply {
    match got {
        Applied::Trouble(f) => crate::door::refused(f),
        Applied::Refused(k) => crate::door::refused(&Fault::known(Known::InFlight, k.as_str().to_string())),
        other => crate::cli_local::reply(shell, Some(verb), args, other).unwrap_or_else(|| crate::door::refused(&Fault::known(Known::OutcomeLost, format!("{other:?}")))),
    }
}
