use super::{b, list, obj, opt, s, text};
use crate::action::Action;
use crate::facex::Side;
use crate::lang::{t, Key};
use crate::shell::Shell;
use zikaron::json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub name: &'static str,
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Make,
    Write(Action),
    Send,
    Reread,
    Fee,
    Switch(String),
    Finish,
}

pub fn go_said(g: &Go) -> String {
    match g {
        Go::Make => "make".to_string(),
        Go::Write(Action::FaceReroot { .. }) => "write:reroot".to_string(),
        Go::Write(Action::FaceHome { chain }) => format!("write:home:{chain}"),
        Go::Write(Action::FaceOrigin { .. }) => "write:origin".to_string(),
        Go::Write(Action::Genesis { .. }) => "write:genesis".to_string(),
        Go::Write(_) => "write".to_string(),
        Go::Send => "send".to_string(),
        Go::Reread => "reread".to_string(),
        Go::Fee => "fee".to_string(),
        Go::Switch(id) => format!("switch:{id}"),
        Go::Finish => "finish".to_string(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    pub side: Side,
    pub old: String,
    pub new: Option<String>,
    pub chain: Option<u64>,
    pub steps: Vec<Step>,
    pub now: usize,
    pub go: Go,
    pub why: String,
    pub fund: String,
    pub entry: Option<String>,
}

pub fn waiting<'a>(shell: &'a Shell, table: &zikaron_glue::face::Table, shape: &str) -> Option<(&'a crate::ledgerx::Row, Option<bool>)> {
    let seated = zikaron_glue::facegate::seated_ids(table);
    let (rows, _) = shell.rows.as_ref()?;
    rows.iter()
        .filter(|r| r.kind == zikaron_glue::book::Kind::Face && r.facts.face.as_ref().is_some_and(|(s, _, _)| *s == shape) && !seated.contains(&r.id.to_ascii_lowercase()))
        .max_by_key(|r| r.seq)
        .map(|r| (r, shell.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(&r.id)).map(|q| q.step.in_flight())))
}

pub fn flow(shell: &Shell) -> Option<Flow> {
    let pair = shell.face_pair.as_ref();
    let own = match &shell.persona {
        crate::facex::State::Read(b) => Some(&b.table),
        _ => None,
    };
    let side = pair.map(|p| p.side).unwrap_or(Side::Old);
    if own.is_none() && side == Side::Old {
        return None;
    }
    let me = own.map(|t| t.root.clone()).or_else(|| shell.identities.as_ref().and_then(|r| r.now().and_then(|(row, _)| row.address(crate::roles::Role::Author))).map(|a| a.hex()))?;
    let (old_t, new_t) = match side {
        Side::Old => (own, pair.and_then(|p| p.table())),
        Side::New => (pair.and_then(|p| p.table()), own),
    };
    let (old, new) = match (side, pair) {
        (Side::Old, Some(p)) => (me.clone(), Some(p.other.hex())),
        (Side::Old, None) => (me.clone(), None),
        (Side::New, Some(p)) => (p.other.hex(), Some(me.clone())),
        (Side::New, None) => (me.clone(), None),
    };
    let (old_id, new_id) = match (side, pair) {
        (Side::Old, Some(p)) => (None, p.other_id.clone()),
        (Side::New, Some(p)) => (p.other_id.clone(), None),
        _ => (None, None),
    };
    let chain = match side {
        Side::Old => pair.and_then(|p| p.other_chain),
        Side::New => shell.settings.chain_id(),
    };
    let joined = pair.and_then(|p| p.joined(&shell.persona)) == Some(true);
    let fee = shell.reroot_fee.as_ref().filter(|f| Some(f.to.hex()) == new);
    let reroot_written = own.filter(|_| side == Side::Old).and_then(|t| waiting(shell, t, "reroot"));
    let seated_reroot = old_t.is_some_and(|t| t.reroot.is_some());
    let home_written = own.filter(|_| side == Side::New).and_then(|t| waiting(shell, t, "home"));
    let origin_written = own.filter(|_| side == Side::New).and_then(|t| waiting(shell, t, "origin"));
    let done = [
        new.is_some(),
        seated_reroot || reroot_written.is_some_and(|(_, q)| q != Some(false)),
        seated_reroot,
        new_t.is_some_and(|t| t.home.is_some()) || fee.is_some_and(|f| f.met()) || (side == Side::New && fee.is_none() && seated_reroot),
        new_t.is_some_and(|t| t.home.is_some()),
        new_t.and_then(|t| t.origin.as_ref()).is_some_and(|o| o.other.eq_ignore_ascii_case(&old)),
        joined,
    ];
    let now = done.iter().position(|d| !d).unwrap_or(done.len());
    let titles = [Key::PsStepMake, Key::PsStepReroot, Key::PsStepReadOld, Key::PsStepFee, Key::PsStepHome, Key::PsStepOrigin, Key::PsStepJoined];
    let names = ["make", "reroot", "readOld", "fee", "home", "origin", "joined"];
    let steps: Vec<Step> = (0..7).map(|i| Step { name: names[i], title: t(titles[i]).to_string(), done: done[i] }).collect();
    let mut why = String::new();
    let go = match (now, side) {
        (7, _) => Go::Finish,
        (n, Side::New) if n <= 3 => old_id.clone().map(Go::Switch).unwrap_or(Go::Reread),
        (n, Side::Old) if n >= 4 => new_id.clone().map(Go::Switch).unwrap_or(Go::Reread),
        (0, _) => Go::Make,
        (1, _) => match reroot_written {
            Some((_, Some(false))) => Go::Send,
            _ => Go::Write(Action::FaceReroot { to: new.clone().unwrap_or_default() }),
        },
        (3, _) => match fee {
            Some(f) if f.can_send() => Go::Fee,
            Some(_) => {
                why = t(Key::PsOfficeShort).to_string();
                Go::Reread
            }
            None => Go::Reread,
        },
        (4, _) if !shell.rooted => Go::Write(Action::Genesis { statement: String::new() }),
        (4, _) => match home_written {
            Some((_, Some(false))) => Go::Send,
            Some(_) => Go::Reread,
            None => Go::Write(Action::FaceHome { chain: chain.unwrap_or_default() }),
        },
        (5, _) => match origin_written {
            Some((_, Some(false))) => Go::Send,
            Some(_) => Go::Reread,
            None => Go::Write(Action::FaceOrigin { from: old.clone() }),
        },
        _ => Go::Reread,
    };
    let fund = if why.is_empty() { String::new() } else { new.clone().unwrap_or_default() };
    let entry = match now {
        1 => reroot_written,
        4 => home_written,
        5 => origin_written,
        _ => None,
    }
    .filter(|(_, q)| *q == Some(false))
    .map(|(r, _)| r.id.clone());
    Some(Flow { side, old, new, chain, steps, now, go, why, fund, entry })
}

pub const PRESETS: [u64; 3] = [1, 42161, 10];

pub fn chain_trouble(text: &str) -> Option<&'static str> {
    if text.trim().is_empty() {
        return Some("");
    }
    match text.trim().parse::<u64>() {
        Err(_) => Some(t(Key::PsChainIdWhole)),
        Ok(c) if crate::action::reroot_row(c).is_err() => Some(t(Key::PsChainNotDeployed)),
        Ok(_) => None,
    }
}

pub fn out(f: &Flow) -> Value {
    obj(vec![
        ("side", s(if f.side == Side::Old { "old" } else { "new" })),
        ("old", s(&f.old)),
        ("new", text(f.new.as_ref())),
        ("chain", opt(f.chain, super::n)),
        ("steps", list(&f.steps, |x| obj(vec![("name", s(x.name)), ("title", s(&x.title)), ("done", b(x.done))]))),
        ("now", super::len(f.now)),
        ("go", s(go_said(&f.go))),
        ("why", s(&f.why)),
        ("fund", s(&f.fund)),
        ("entry", text(f.entry.as_ref())),
    ])
}
