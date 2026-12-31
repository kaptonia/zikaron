use crate::args::Args;
use crate::codes::Reason;
use crate::out::{self, Answer, Said, Subject};
use std::sync::OnceLock;

pub type Misuse = (&'static str, Reason, Said);

pub trait Port: Send + Sync {
    fn check(&self, verb: &str, args: &[(String, String)]) -> Result<(), Misuse>;

    fn run(&self, verb: &str, args: &[(String, String)], data: Option<&str>) -> Answer;
}

static PORT: OnceLock<&'static dyn Port> = OnceLock::new();

pub fn install(p: &'static dyn Port) {
    let _ = PORT.set(p);
}

pub fn is_local(verb: &str) -> bool {
    crate::verbs_own::LOCAL.contains(&verb)
}

pub fn no_desk() -> Answer {
    out::unanswered(Reason::NoDesk, vec![]).telling(Said::NoDesk.text().to_string())
}

fn port() -> Option<&'static dyn Port> {
    PORT.get().copied()
}

fn checked(p: &dyn Port, a: &Args) -> Vec<(String, String)> {
    let args = crate::desk::read_args(a);
    if let Err((flag, reason, said)) = p.check(a.verb(), &args) {
        out::misuse(reason, Subject::flag(flag), said);
    }
    args
}

pub(crate) fn through_desk(a: &Args) -> Option<Answer> {
    let local = is_local(a.verb());
    if !local && !crate::verbs_own::THROUGH_HOME.contains(&a.verb()) {
        return None;
    }
    match port() {
        Some(p) => {
            checked(p, a);
            None
        }
        None if local => Some(no_desk()),
        None => None,
    }
}

fn new_flags(a: &Args) -> Vec<&'static str> {
    let own = crate::verbs_own::HOME_FLAGS.iter().find(|(v, _)| *v == a.verb()).map(|(_, f)| *f).unwrap_or(&[]);
    let mut given: Vec<&'static str> = own.iter().copied().filter(|f| !a.many(f).is_empty()).collect();
    if a.verb() == "history" && a.many("file").len() > 1 {
        given.push("file");
    }
    if zikaron_glue::doorverbs::ADDRESSED.iter().any(|(v, f)| *v == a.verb() && a.many(f).iter().any(|x| zikaron_glue::doorverbs::is_address(x))) {
        given.push("kit");
    }
    given
}

pub(crate) fn home_or_refused(a: &Args) -> Option<Answer> {
    let given = new_flags(a);
    let home = a.many("ledger").first().is_some_and(|l| crate::sealed::is_home(l));
    match (given.first(), home) {
        (None, _) => None,
        (Some(_), true) => Some(by_home(a)),
        (Some(f), false) => out::misuse(Reason::Args, Subject::flag(f), if *f == "kit" { Said::AddressThroughHome } else { Said::FlagHomeOnly }),
    }
}

pub(crate) fn by_home(a: &Args) -> Answer {
    let Some(p) = port() else { return no_desk() };
    let homed = crate::verbs::accepts(a.verb(), true).unwrap_or_default();
    for f in crate::verbs::accepts(a.verb(), false).unwrap_or_default().into_iter().filter(|f| *f != "ledger" && *f != crate::verbs_own::PASSCODE_FILE && !homed.contains(f)).chain(std::iter::once(crate::args::KEY_FILE)) {
        if !a.many(f).is_empty() {
            out::misuse(Reason::Args, Subject::flag(f), if out::file_on_desktop(a.verb(), f) { Said::FileOnDesktop } else { Said::NotWithHomeFlags });
        }
    }
    let mut args = checked(p, a);
    args.push(("ledger".to_string(), a.need("ledger")));
    let ledger = a.need("ledger");
    let machine = match crate::desk::machine_of(zikaron_os::parent_dir(std::path::Path::new(&ledger))) {
        Ok(m) => m.display().to_string(),
        Err(_) => return crate::desk::absent(crate::codes::Door::NoMachine, Said::NoMachine),
    };
    p.run(a.verb(), &args, Some(&machine))
}

pub(crate) fn build(a: &Args) -> Answer {
    let Some(p) = port() else { return no_desk() };
    let args = checked(p, a);
    p.run(a.verb(), &args, None)
}

pub(crate) fn by_data(a: &Args) -> Answer {
    let Some(p) = port() else { return no_desk() };
    let mut args = checked(p, a);
    let homed = crate::verbs::accepts(a.verb(), true).unwrap_or_default();
    for f in crate::verbs::accepts(a.verb(), false).unwrap_or_default().into_iter().filter(|f| *f != crate::verbs_own::DATA && !homed.contains(f)) {
        args.extend(a.one(f).map(|v| (f.to_string(), v)));
    }
    let data = a.one(crate::verbs_own::DATA);
    p.run(a.verb(), &args, data.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_port_a_local_verb_is_refused_by_name() {
        assert!(port().is_none(), "this crate's own tests install none");
        let a = no_desk();
        assert_eq!(a.exit, crate::codes::Exit::Unanswered);
        assert_eq!(a.value.member("reason").and_then(|r| r.as_str()), Some("E_NO_DESK"));
        assert_eq!(a.value.member("ok"), Some(&zikaron::json::Value::Bool(false)));
        let args = Args::read(["auto-anchor", "--data", "/nowhere", "--auto", "on"].iter().map(std::ffi::OsString::from).collect());
        let got = by_data(&args);
        assert_eq!(got.value.member("reason").and_then(|r| r.as_str()), Some("E_NO_DESK"), "the credential road");
        let homed = Args::read(["auto-anchor", "--home", "/nowhere", "--auto", "on"].iter().map(std::ffi::OsString::from).collect());
        let got = through_desk(&homed).expect("refused before the door");
        assert_eq!(got.value.member("reason").and_then(|r| r.as_str()), Some("E_NO_DESK"), "the desktop road");
        let old = Args::read(["history", "--home", "/nowhere"].iter().map(std::ffi::OsString::from).collect());
        assert!(through_desk(&old).is_none(), "a verb of the 32 is not asked");
    }

    #[test]
    fn the_local_verbs_are_rows_of_the_verb_table_and_of_the_door() {
        for v in crate::verbs_own::LOCAL {
            assert!(crate::verbs::VERBS.contains(&v), "{v} in the verb table");
            let door = zikaron_glue::doorverbs::HOME.iter().any(|(h, _)| *h == v);
            assert_ne!(door, crate::verbs::BY_HAND.contains(&v), "{v} is either a row of the door or done by hand");
            let row = crate::verbs::accepts(v, false).expect("a row");
            assert!(row.contains(&crate::verbs_own::DATA) && row.contains(&crate::verbs::HOME_FLAG), "{v} takes --data and --home");
            assert!(!crate::verbs::accepts(v, true).expect("homed").contains(&crate::verbs_own::DATA), "{v} with --home takes no --data");
        }
    }
}
