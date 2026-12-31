use zikaron::json::Value;

use crate::action::{Action, Applied};
use crate::fault::{Fault, Known};
use crate::shell::Shell;
use crate::shown::said::{Line, Press, Voice};
use crate::shown::{b, list, obj, opt, s, text};
use crate::task::{Done, Kind, Outcome};
use zikaron_glue::door::Reply;

#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub verb: Option<&'static str>,
    pub args: Vec<(String, String)>,
    pub from: Option<Kind>,
    pub late: bool,
}

impl Asked {
    pub fn of(a: &Action, st: &Value) -> Asked {
        let args = [("chain", "chain"), ("base", "base"), ("entry", "entry"), ("path", "copy")]
            .into_iter()
            .filter_map(|(key, flag)| {
                let given = match st.member(key)? {
                    Value::Str(x) => x.clone(),
                    Value::Int(n) => n.to_string(),
                    _ => return None,
                };
                Some((flag.to_string(), given))
            })
            .collect();
        let verb = match a {
            Action::ConfirmIdentity { .. } => Some("key-new"),
            _ => a.verb(),
        };
        Asked { verb, args, from: None, late: false }
    }
}

pub fn applied_name(a: &Applied) -> String {
    let shown = format!("{a:?}");
    shown.split(['(', ' ', '{']).next().unwrap_or_default().to_string()
}

fn goes(f: &Fault) -> Option<&'static str> {
    match f.which()? {
        Known::InsufficientFunds => Some("copy"),
        Known::NewerElsewhere => Some("data"),
        Known::NoEndpoint | Known::NoChainId | Known::NoRegistry | Known::NoNoticeVenue | Known::NoticeContract | Known::BookCode | Known::RegistryCode => Some("net"),
        Known::RootNotInBook => Some("identity"),
        Known::NotAcceded | Known::OfficeElsewhere | Known::OfficeIsContract | Known::KeychainMissing => Some("idkeys"),
        Known::TermsMismatch => Some("terms"),
        _ => None,
    }
}

fn out_as(f: &Fault, next: &str, with: Option<&str>) -> Value {
    let next = if f.which() == Some(Known::HandedOff) { crate::lang::t(crate::lang::Key::HandNextHere) } else { next };
    obj(vec![
        ("code", s(f.which().map(|k| k.as_str().to_string()).unwrap_or_default())),
        ("detail", s(f.shown())),
        ("go", text(goes(f))),
        ("human", s(f.human())),
        ("next", s(next)),
        ("tail", s(f.tail())),
        ("with", text(with)),
    ])
}

pub fn fault_out(f: &Fault) -> Value {
    out_as(f, &f.next(), None)
}

pub fn fault_here(shell: &Shell, f: &Fault) -> Value {
    let l = crate::shown::said::fault(shell, f, false);
    let with = l.keys.iter().find_map(|(_, p)| match p {
        Press::Copy(x) => Some(x.as_str()),
        _ => None,
    });
    out_as(f, &l.next, with)
}

fn answered(r: Option<Reply>) -> Value {
    match r {
        Some(Reply::Done { answer } | Reply::Unchecked { answer, .. } | Reply::Judged { answer, .. }) => zikaron::json::parse(answer.as_bytes()).unwrap_or(Value::Null),
        Some(Reply::Wrote { entry_id, seq, .. }) => obj(vec![("entryId", s(entry_id)), ("seq", crate::shown::n(seq))]),
        _ => Value::Null,
    }
}

pub fn went_well(a: &Applied) -> bool {
    !matches!(a, Applied::Trouble(_) | Applied::Refused(_))
}

pub fn applied_out(shell: &Shell, a: &Applied, asked: &Asked) -> Value {
    let kind = match a {
        Applied::Started(k) | Applied::Refused(k) => Some(k.as_str()),
        _ => None,
    };
    let fault = match a {
        Applied::Trouble(f) => Some(f),
        _ => None,
    };
    let path = match a {
        Applied::Mirrored { path, .. } | Applied::GrantFileExported { path, .. } | Applied::Snapshot { path, .. } => Some(path.as_str()),
        _ => None,
    };
    let answer = match a {
        Applied::GrantCode { text } => obj(vec![("code", s(text))]),
        other => answered(crate::cli_local::reply(shell, asked.verb, &asked.args, other)),
    };
    let left = match a {
        Applied::HeldPartly { left, .. } => list(left, |(file, f)| obj(vec![("name", s(crate::shown::width::file_name(file))), ("why", s(f.human()))])),
        _ => Value::Null,
    };
    obj(vec![("applied", s(applied_name(a))), ("left", left), ("ok", b(went_well(a))), ("withdrawn", b(matches!(a, Applied::Revoked { notice: Some(n), .. } if n.withdrawn))), ("kind", text(kind)), ("fault", opt(fault, |f| fault_here(shell, f))), ("answer", answer), ("path", text(path)), ("of", text(asked.from.map(|k| k.as_str())))])
}

pub fn refused_out(said: String) -> Value {
    obj(vec![("applied", s("")), ("ok", b(false)), ("said", s(said))])
}

pub fn over_out(from: Option<Kind>, fault: Option<&Fault>) -> Value {
    obj(vec![("applied", s("")), ("ok", b(false)), ("fault", opt(fault, fault_out)), ("of", text(from.map(|k| k.as_str())))])
}

pub fn landed_out(shell: &Shell, o: &Outcome, asked: &Asked) -> Value {
    let (fault, well) = match &o.result {
        Ok(d) => (crate::shown::said::send_failed(d), !crate::shown::said::done_is_bad(d)),
        Err(f) => (Some(f.clone()), false),
    };
    let paths = match &o.result {
        Ok(Done::Kit { path, .. }) => vec![path.clone()],
        Ok(Done::Badge(m)) => vec![m.txt.display().to_string(), m.svg.display().to_string()],
        _ => Vec::new(),
    };
    obj(vec![
        ("kind", s(o.kind.as_str())),
        ("of", text(asked.from.map(|k| k.as_str()))),
        ("late", b(asked.late)),
        ("ok", b(o.result.is_ok() && fault.is_none())),
        ("well", b(well && fault.is_none())),
        ("fault", opt(fault.as_ref(), |f| fault_here(shell, f))),
        ("answer", answered(crate::cli_local::landed_here(shell, &o.result))),
        ("paths", opt((!paths.is_empty()).then_some(paths), |p| list(p, s))),
    ])
}

pub fn line_out(l: &Line, of: Option<Kind>) -> Value {
    let voice = match l.voice {
        Voice::Note => "note",
        Voice::Bad => "bad",
        Voice::Alert => "alert",
    };
    let press = |p: &Press| match p {
        Press::Copy(x) => ("copy", Some(x.clone())),
        Press::OldData => ("oldData", None),
        Press::CliSwitches => ("cliSwitches", None),
        Press::UpdateFetch => ("updateFetch", None),
        Press::UpdateOpen => ("updateOpen", None),
        Press::Task(k) => ("task", Some(k.as_str().to_string())),
    };
    obj(vec![
        ("text", s(&l.text)),
        ("next", s(&l.next)),
        ("raw", s(&l.raw)),
        ("voice", s(voice)),
        ("stays", b(l.stays)),
        ("of", text(of.map(|k| k.as_str()))),
        (
            "keys",
            list(&l.keys, |(word, p)| {
                let (does, with) = press(p);
                obj(vec![("word", s(word)), ("does", s(does)), ("with", text(with))])
            }),
        ),
    ])
}

pub fn started(a: &Applied) -> Option<Kind> {
    match a {
        Applied::Started(k) => Some(*k),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_revocation_not_read_back_is_not_said_as_done() {
        let sh = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
        let told = |withdrawn| {
            let notice = Some(crate::action::Notice { tx: format!("0x{}", "0a".repeat(32)), back: "SITE_UNREAD".into(), withdrawn });
            let a = Applied::Revoked { id: format!("0x{}", "0b".repeat(32)), queued: 0, next: crate::action::Next::Held, notice };
            let line = crate::shown::said::applied(&a, &crate::shown::said::Ctx::of(&sh)).map(|l| l.text).unwrap_or_default();
            (line, applied_out(&sh, &a, &Asked { verb: Some("revoke"), ..Asked::default() }).member("withdrawn").cloned())
        };
        let ((done, yes), (open, no)) = (told(true), told(false));
        assert!(!open.is_empty() && open != done, "victim: one told the grant is withdrawn while whoever checks it still sees it stand: {open}");
        assert_eq!((yes, no), (Some(b(true)), Some(b(false))));
    }
}
