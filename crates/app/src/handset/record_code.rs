use zikaron::json::Value;
use zikaron_glue::recordcode::{self, Belongs, NotMade, Read};

use super::{checks, deals, facts};
use crate::action::{Action, Applied};
use crate::ledgerx::Lamp;
use crate::lang::{fill1, fill2, t, Key};
use crate::shell::Shell;
use crate::shown::{self, b, len, obj, opt, s, text};
use crate::task::Kind;
use crate::verifyx::OnChain;

pub const DENSE: usize = 141;

const CUT: (usize, usize, usize) = (48, 34, 13);

pub fn plain(said: &str) -> String {
    said.chars().filter(|c| !matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{feff}')).collect()
}

pub fn cut(said: &str) -> String {
    let all: Vec<char> = said.chars().collect();
    let whole = if all.len() > CUT.0 { all[..CUT.1].iter().chain(['\u{2026}'].iter()).chain(all[all.len() - CUT.2..].iter()).collect() } else { said.to_string() };
    whole
}

fn word(v: &Value, k: &str) -> Option<String> {
    v.member(k).and_then(Value::as_str).map(plain).filter(|x| !x.trim().is_empty())
}

fn mine<'a>(sh: &'a Shell, r: &Read) -> Option<&'a crate::ledgerx::Row> {
    sh.rows.as_ref()?.0.iter().find(|x| x.id.eq_ignore_ascii_case(&r.id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Reading,
    On(u64),
    Not,
    Unread,
    NoNode,
    Bad,
    Gap,
}

pub fn state(belongs: &Belongs, no_nodes: bool, busy: bool, failed: bool, seen: Option<(OnChain, bool)>) -> State {
    match belongs {
        Belongs::Signature { .. } => return State::Bad,
        Belongs::NotInLedger => return State::Gap,
        Belongs::Yes { .. } => {}
    }
    match seen {
        Some((OnChain::Anchored { first_at }, _)) => State::On(first_at),
        _ if no_nodes => State::NoNode,
        _ if busy => State::Reading,
        Some((OnChain::NotAnchored, false)) => State::Not,
        Some(_) => State::Unread,
        None if failed => State::Unread,
        None => State::Reading,
    }
}

pub fn out(sh: &Shell, r: &Read, room: &str) -> Value {
    let read = sh.verified.as_ref().filter(|v| v.path == room);
    let seen = read.and_then(|v| v.on_chain.iter().find(|(id, _)| id.eq_ignore_ascii_case(&r.id)).map(|(_, c)| (*c, checks::chain_unread(v))));
    let own = mine(sh, r);
    let st = state(&r.belongs, facts::no_nodes(sh), sh.tasks.in_flight(Kind::Verify), sh.failed.contains_key(&Kind::Verify), seen);
    let named = matches!(r.belongs, Belongs::Yes { .. });
    let waits = own.is_some_and(|x| matches!(x.lamp, Lamp::Submitted | Lamp::Included));
    let (kind, title, sub) = match st {
        State::Reading => ("reading", t(Key::CodeComparing).to_string(), String::new()),
        State::On(at) => ("ok", t(Key::LampAnchored).to_string(), format!("{} {}\n{}", t(Key::U4RecordFirstAt), crate::when::when(at), t(Key::CodeThereBefore))),
        State::Not => ("none", t(Key::V2StateLanded).to_string(), t(if own.is_none() { Key::CodeNotYet } else if waits { Key::CodeMineSent } else { Key::CodeMineWaits }).to_string()),
        State::NoNode => ("nonode", t(Key::U4AnchorsUnread).to_string(), t(Key::NoEndpointYet).to_string()),
        State::Unread => {
            let why = read.map(|v| v.missed.iter().map(|m| format!("{} {}", m.name, t(m.key()))).collect::<Vec<_>>().join("\n")).filter(|x| !x.is_empty());
            let why = why.or_else(|| sh.failed.get(&Kind::Verify).map(|f| f.human().to_string())).unwrap_or_else(|| t(Key::FaultWhatUnreachable).to_string());
            ("unread", t(Key::U4AnchorsUnread).to_string(), why)
        }
        State::Bad => ("bad", fill1(Key::MismatchCount, "1"), t(Key::U4MismatchNext).to_string()),
        State::Gap => ("gap", t(Key::NotAlone).to_string(), t(Key::GiveKit).to_string()),
    };
    let sign = match r.belongs {
        Belongs::Yes { .. } => ("ok", Key::BadgeLive),
        Belongs::Signature { .. } => ("bad", Key::DeliveryMismatch),
        Belongs::NotInLedger => ("open", Key::U4NotChecked),
    };
    let here = || own.and_then(|x| word(&facts::one(sh, &x.id), "name"));
    let name = word(&r.body, crate::entryx::NOTE_MD).or_else(here).unwrap_or_else(|| shown::words::unnamed(word(&r.body, "content").as_deref()));
    let chains = read.map(|v| v.read.clone()).unwrap_or_default();
    let anchored = matches!(st, State::On(_));
    obj(vec![
        ("state", obj(vec![("kind", s(kind)), ("title", s(title)), ("sub", s(sub))])),
        ("name", s(cut(&name))),
        ("full", text((name.chars().count() > CUT.0).then_some(name))),
        ("who", s(&r.root)),
        ("label", text(if named { deals::name_of(sh, &r.root) } else { None })),
        ("named", b(named)),
        ("kept", b(sh.settings.book.iter().any(|a| a.eq_ignore_ascii_case(&r.root)))),
        ("sign", obj(vec![("kind", s(sign.0)), ("said", s(t(sign.1)))])),
        ("raw", text(match &r.belongs {
            Belongs::Signature { seq, author, .. } => Some(format!("entry {seq}: signature does not recover to {author}")),
            _ => None,
        })),
        ("book", text(Some(plain(&r.statement)).filter(|x| !x.trim().is_empty()).map(|x| cut(&x)))),
        ("for", opt(r.body.member("for"), |f| obj(["app", "identity", "ref", "seat"].iter().map(|k| (*k, text(word(f, k)))).collect()))),
        ("content", text(word(&r.body, "content"))),
        ("id", s(&r.id)),
        ("no", s(format!("#{}", r.seq))),
        ("handovers", opt(match r.belongs {
            Belongs::Yes { handovers } if handovers > 0 => Some(handovers),
            _ => None,
        }, len)),
        ("network", text(if anchored && chains.len() == 1 { Some(shown::seen(sh).chain_label(chains[0])) } else { None })),
        ("cmp", opt(read, checks::cmp_out)),
        ("comparable", b(named)),
        ("dated", b(anchored)),
        ("mine", text(own.map(|r| r.id.clone()))),
        ("busy", b(sh.tasks.in_flight(Kind::Verify))),
    ])
}

pub fn lay(r: &Read, room: &str) -> Result<(), String> {
    for item in &r.items {
        let id = zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(item));
        let name = zikaron_store::layout::EntryName::parse(id.trim_start_matches("0x")).ok_or("an entry without a name")?;
        let at = std::path::Path::new(room).join(zikaron_store::layout::entry_file_name(&name));
        std::fs::write(&at, item).map_err(|e| format!("{}: {e}", at.display()))?;
    }
    Ok(())
}

pub fn check(sh: &mut Shell, room: &str) -> Applied {
    crate::action::apply(sh, Action::VerifyWork { path: room.to_string(), work: String::new(), file: String::new(), then_to: String::new() })
}

pub fn shown(sh: &Shell, id: &str) -> Value {
    let row = sh.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|r| r.id.eq_ignore_ascii_case(id)));
    let pile = sh.home.as_ref().and_then(|h| h.ledger().ok()).and_then(|l| l.pile().ok()).map(|p| p.items).unwrap_or_default();
    let no = |why: &str, said: &str| obj(vec![("why", s(why)), ("said", s(said))]);
    let Some(row) = row else { return no("gone", t(Key::CodeNotAlone)) };
    let code = match recordcode::encode(&pile, &row.id) {
        Ok(code) => code,
        Err(NotMade::TooLong(_)) => return no("long", t(Key::Tail088)),
        Err(NotMade::NotAHistory | NotMade::OldLaw | NotMade::Alone) => return no("alone", t(Key::CodeNotAlone)),
    };
    let size = match crate::qr::make(code.as_bytes()) {
        Ok(c) => c.size,
        Err(_) => return no("long", t(Key::Tail088)),
    };
    let Ok(read) = recordcode::decode(&code) else { return no("alone", t(Key::CodeNotAlone)) };
    let on = row.lamp == Lamp::Anchored;
    let named = word(&read.body, crate::entryx::NOTE_MD);
    let mut holds: Vec<String> = Vec::new();
    holds.extend((!plain(&read.statement).trim().is_empty()).then(|| t(Key::CodeHasBook).to_string()));
    holds.extend(named.is_some().then(|| t(Key::U3WorkName).to_lowercase()));
    holds.push(t(Key::RecorderAddress).to_string());
    holds.extend(read.body.member("for").is_some().then(|| t(Key::CodeHasFor).to_string()));
    let photo = facts::is_picture(named.as_deref().unwrap_or_default());
    let mut says: Vec<String> = Vec::new();
    says.extend((!on).then(|| t(Key::CodeNotOnChain).to_string()));
    says.push(fill2(Key::CodeHolds, &joined(&holds), t(if photo { Key::CodeThePhoto } else { Key::CodeTheOriginal })));
    says.extend((size >= DENSE).then(|| t(Key::CodeDense).to_string()));
    let at = row.anchored_at.filter(|_| on).map(crate::when::when);
    let state = [Some(shown::words::lamp_label(row.lamp, false, sh.remembered.as_ref().map(|x| x.at))), at].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
    obj(vec![
        ("code", s(code)),
        ("name", s(cut(&named.or_else(|| word(&facts::one(sh, id), "name")).unwrap_or_else(|| shown::words::unnamed(word(&read.body, "content").as_deref()))))),
        ("state", s(state)),
        ("says", shown::list(&says, s)),
        ("dense", b(size >= DENSE)),
    ])
}

fn joined(all: &[String]) -> String {
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{}{}{last}", rest.join(t(Key::ListJoin)), t(Key::ListAnd)),
        Some((last, _)) => last.to_string(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unread_chain_is_never_said_as_not_on_chain() {
        let yes = Belongs::Yes { handovers: 0 };
        assert_eq!(state(&yes, false, false, false, Some((OnChain::NotAnchored, true))), State::Unread, "victim: one told a record is not on chain when a network was not read");
        assert_eq!(state(&yes, false, false, false, Some((OnChain::Unread, false))), State::Unread);
        assert_eq!(state(&yes, false, false, true, None), State::Unread);
        assert_eq!(state(&yes, true, false, false, None), State::NoNode);
        assert_eq!(state(&yes, false, false, false, Some((OnChain::NotAnchored, false))), State::Not);
        assert_eq!(state(&yes, false, true, false, None), State::Reading);
        assert_eq!(state(&yes, false, false, false, Some((OnChain::Anchored { first_at: 7 }, true))), State::On(7), "found on one chain: another left unread takes nothing from it");
    }

    #[test]
    fn a_record_of_another_ledger_waits_for_no_chain() {
        let bad = Belongs::Signature { at: 1, seq: 1, author: String::new() };
        for seen in [None, Some((OnChain::NotAnchored, false)), Some((OnChain::Anchored { first_at: 7 }, false))] {
            assert_eq!(state(&Belongs::NotInLedger, false, false, false, seen), State::Gap, "victim: one who takes a stranger's record for its author's, not on chain yet");
            assert_eq!(state(&bad, false, false, false, seen), State::Bad);
        }
    }

    #[test]
    fn a_record_that_is_not_in_that_ledger_names_no_one() {
        let mut sh = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
        let root = "0xae3fce939c8260300d59b3036767f7391ce4ef06".to_string();
        sh.settings.issuer_notes.push((crate::lastread::issuer_form(&root), "Lin".to_string()));
        let read = |belongs| Read { items: Vec::new(), root: root.clone(), statement: String::new(), id: format!("0x{}", "01".repeat(32)), seq: 1, body: Value::Obj(Vec::new()), belongs };
        let label = |belongs| out(&sh, &read(belongs), "/nowhere").member("label").cloned().unwrap_or(Value::Null);
        assert_eq!(label(Belongs::Yes { handovers: 0 }), s("Lin"));
        for other in [Belongs::NotInLedger, Belongs::Signature { at: 1, seq: 1, author: String::new() }] {
            assert_eq!(label(other), Value::Null, "victim: one shown a known author's name over a stranger's record");
        }
    }

    #[test]
    fn a_name_somebody_else_wrote_is_shown_as_plain_text() {
        assert_eq!(plain("gnp.\u{202e}exe\u{200b}.jpg\n"), "gnp.exe.jpg");
        let long = "x".repeat(60);
        assert_eq!(cut(&long).chars().count(), 48);
        assert_eq!(cut("short"), "short");
    }
}
