use std::collections::BTreeSet;

use zikaron::json::{self, Value};
use zikaron::tokens::Token;
use zikaron_kit::b64;

use crate::book::{self, Entry, Kind, Law};
use crate::select::{self, Selection};

pub const PREFIX: &str = "zikaron-record:";

pub const CAP: usize = 2953;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMade {
    NotAHistory,
    OldLaw,
    Alone,
    TooLong(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bad {
    Prefix,
    Long,
    Text(usize),
    Shape,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Belongs {
    Yes { handovers: usize },
    Signature { at: usize, seq: u64, author: String },
    NotInLedger,
}

#[derive(Clone, Debug)]
pub struct Read {
    pub items: Vec<Vec<u8>>,
    pub root: String,
    pub statement: String,
    pub id: String,
    pub seq: u64,
    pub body: Value,
    pub belongs: Belongs,
}

fn lineage(k: Kind) -> bool {
    matches!(k, Kind::Genesis | Kind::Succession | Kind::Migration)
}

fn in_its_ledger(items: &[Vec<u8>], root: &str, id: &str) -> bool {
    book::read(items, &book::empty_fragment()).is_ok_and(|l| l.root.eq_ignore_ascii_case(root) && l.entries.iter().any(|e| e.id_hex() == id))
}

pub fn encode(pile: &[Vec<u8>], id: &str) -> Result<String, NotMade> {
    crate::seam_v2();
    let chosen = select::choose(pile, &Selection { ids: vec![id.to_string()], ..Selection::default() });
    let mut read: Vec<Entry> = chosen.items.iter().filter_map(|b| book::check(b).ok()).collect();
    if !read.iter().any(|e| e.kind == Kind::History && e.id_hex() == id) {
        return Err(NotMade::NotAHistory);
    }
    read.sort_by_key(|e| (e.kind == Kind::History, e.law, e.seq, e.id));
    let items: Vec<Vec<u8>> = read.iter().map(|e| e.bytes.clone()).collect();
    let root = book::root_of(pile).unwrap_or_default();
    if read.iter().any(|e| e.kind != Kind::History && !lineage(e.kind)) || !in_its_ledger(&items, &root, id) {
        return Err(if read.iter().any(|e| e.law == Law::One) { NotMade::OldLaw } else { NotMade::Alone });
    }
    let text = format!("{PREFIX}{}", items.iter().map(|b| b64::encode(b)).collect::<Vec<_>>().join("."));
    if text.len() > CAP { Err(NotMade::TooLong(text.len())) } else { Ok(text) }
}

fn signature(t: Token) -> bool {
    matches!(t, Token::SigV | Token::SigRange | Token::SigHighS | Token::SigRecover | Token::SigSigner)
}

struct Said {
    kind: Kind,
    author: String,
    seq: u64,
    body: Value,
}

fn said(b: &[u8]) -> Option<Said> {
    let v = json::parse(b).ok()?;
    let text = |k: &str| v.member(k).and_then(Value::as_str);
    Some(Said { kind: Kind::of_literal(text("entryType")?), author: text("author")?.to_string(), seq: v.member("seq").and_then(Value::as_int)?, body: v.member("body").filter(|b| b.is_obj())?.clone() })
}

pub fn decode(text: &str) -> Result<Read, Bad> {
    crate::seam_v2();
    let rest = text.strip_prefix(PREFIX).ok_or(Bad::Prefix)?;
    if text.len() > CAP {
        return Err(Bad::Long);
    }
    let items = rest.split('.').enumerate().map(|(i, s)| b64::decode(s.as_bytes()).ok_or(Bad::Text(i))).collect::<Result<Vec<_>, _>>()?;
    let mut unsigned: Option<usize> = None;
    let mut all: Vec<Said> = Vec::with_capacity(items.len());
    for (i, b) in items.iter().enumerate() {
        match book::check(b) {
            Ok(_) => {}
            Err(t) if signature(t) => unsigned = unsigned.or(Some(i)),
            Err(_) => return Err(Bad::Shape),
        }
        all.push(said(b).ok_or(Bad::Shape)?);
    }
    let whole = items.iter().collect::<BTreeSet<_>>().len() == items.len();
    let (Some(genesis), Some(at)) = (all.iter().find(|s| s.kind == Kind::Genesis), all.iter().position(|s| s.kind == Kind::History)) else { return Err(Bad::Shape) };
    if !whole || all.iter().enumerate().any(|(i, s)| i != at && !lineage(s.kind)) {
        return Err(Bad::Shape);
    }
    let root = match genesis.body.member("continues").and_then(|c| c.member("root")).and_then(Value::as_str) {
        Some(r) => r.to_string(),
        None => genesis.author.clone(),
    };
    let statement = genesis.body.member("statement_md").and_then(Value::as_str).unwrap_or_default().to_string();
    let id = zikaron::hexfmt::encode(&book::entry_id(&items[at]));
    let belongs = match unsigned {
        Some(at) => Belongs::Signature { at, seq: all[at].seq, author: all[at].author.clone() },
        None if in_its_ledger(&items, &root, &id) => Belongs::Yes { handovers: items.iter().filter_map(|b| book::check(b).ok()).filter(Entry::hands_off).count() },
        None => Belongs::NotInLedger,
    };
    Ok(Read { root, statement, id, seq: all[at].seq, body: all[at].body.clone(), belongs, items })
}

#[cfg(test)]
mod tests {
    use super::*;
    use zikaron::hexfmt;

    const OLD: [u8; 32] = [0x42; 32];
    const NEW: [u8; 32] = [0x43; 32];
    const NEXT: [u8; 32] = [0x44; 32];
    const LAST: [u8; 32] = [0x45; 32];

    fn me(key: &[u8; 32]) -> String {
        hexfmt::encode(&zikaron::cryptox::address_of_privkey(key).expect("a key"))
    }

    fn id(b: &[u8]) -> String {
        hexfmt::encode(&book::entry_id(b))
    }

    fn seal(law: Law, key: &[u8; 32], seq: u64, prev: Option<&[u8]>, entry_type: &str, body: Value) -> Vec<u8> {
        let prev = prev.map(id);
        let sealed = book::seal::<()>(law, &me(key), entry_type, seq, prev.as_deref(), body, |pre, domain| {
            let (_, digest) = zikaron::entry::presig_and_digest(pre, domain);
            let (r, s, v) = zikaron::cryptox::sign_digest(key, &digest).ok_or(())?;
            Ok(hexfmt::encode(&[&r[..], &s[..], &[v]].concat()))
        });
        match sealed {
            book::Sealed::Done(e) => e.bytes,
            _ => panic!("sealed"),
        }
    }

    fn history(name: &str) -> Value {
        let mode = Value::Obj(vec![("mark".into(), Value::Str("v1".into())), ("toolchain".into(), Value::Str(format!("0x{}", "0b".repeat(32))))]);
        Value::Obj(vec![("content".into(), Value::Str(format!("0x{}", "0a".repeat(32)))), ("mode".into(), mode), ("note_md".into(), Value::Str(name.into()))])
    }

    fn handover(to: &[u8; 32]) -> Value {
        Value::Obj(vec![("effective".into(), Value::Int(0)), ("kind".into(), Value::Str(book::HANDOVER_KIND.into())), ("statement_md".into(), Value::Str(String::new())), ("to".into(), Value::Str(me(to)))])
    }

    fn ledger(turns: usize) -> Vec<Vec<u8>> {
        let keys = [OLD, NEW, NEXT, LAST];
        let mut all = vec![seal(Law::Two, &OLD, 0, None, "genesis", book::genesis_body("a ledger", None))];
        for i in 0..turns {
            let prev = all.last().cloned();
            all.push(seal(Law::Two, &keys[i], i as u64 * 2 + 1, prev.as_deref(), "history", history("before")));
            let prev = all.last().cloned();
            all.push(seal(Law::Two, &keys[i], i as u64 * 2 + 2, prev.as_deref(), "succession", handover(&keys[i + 1])));
        }
        let prev = all.last().cloned();
        all.push(seal(Law::Two, &keys[turns], turns as u64 * 2 + 1, prev.as_deref(), "history", history("the photo")));
        all
    }

    #[test]
    fn a_record_read_back_from_its_code_is_byte_for_byte_what_a_package_of_it_alone_carries() {
        for turns in 0..3 {
            let pile = ledger(turns);
            let last = id(pile.last().expect("a record"));
            let text = encode(&pile, &last).expect("made");
            let got = decode(&text).expect("read");
            let set = |all: &[Vec<u8>]| all.iter().cloned().collect::<BTreeSet<_>>();
            let picked = select::choose(&pile, &Selection { ids: vec![last.clone()], ..Selection::default() }).items;
            assert_eq!(set(&got.items), set(&picked), "{turns} key changes");
            assert_eq!((got.root.as_str(), got.id.as_str(), got.statement.as_str()), (me(&OLD).as_str(), last.as_str(), "a ledger"));
            assert_eq!(got.belongs, Belongs::Yes { handovers: turns });
            assert_eq!(got.body.member("note_md").and_then(Value::as_str), Some("the photo"));
        }
        let pile = ledger(2);
        let earlier = id(&pile[3]);
        assert_eq!(decode(&encode(&pile, &earlier).expect("made")).expect("read").id, earlier, "a record written between two key changes");
        assert_eq!(encode(&pile, &id(&pile[0])), Err(NotMade::NotAHistory));
        assert_eq!(encode(&pile, "0x00"), Err(NotMade::NotAHistory));
        let mut long = ledger(3);
        let prev = long.last().cloned();
        long.push(seal(Law::Two, &LAST, 8, prev.as_deref(), "history", history(&"name".repeat(100))));
        assert!(matches!(encode(&long, &id(long.last().expect("a record"))), Err(NotMade::TooLong(n)) if n > CAP));
    }

    fn text(items: &[&Vec<u8>]) -> String {
        format!("{PREFIX}{}", items.iter().map(|b| b64::encode(b)).collect::<Vec<_>>().join("."))
    }

    #[test]
    fn a_record_that_is_not_in_that_ledger_is_told_apart_from_one_that_is() {
        let pile = ledger(1);
        let (genesis, turned, after) = (&pile[0], &pile[2], &pile[3]);
        let theirs = seal(Law::Two, &LAST, 1, Some(genesis), "history", history("not theirs"));
        assert_eq!(decode(&text(&[genesis, &theirs])).expect("read").belongs, Belongs::NotInLedger, "victim: a reader told a stranger's record is a known author's");
        assert_eq!(decode(&text(&[genesis, after])).expect("read").belongs, Belongs::NotInLedger, "the key change left out");
        assert_eq!(decode(&text(&[genesis, turned, after])).expect("read").belongs, Belongs::Yes { handovers: 1 });
        let one = String::from_utf8(after.clone()).expect("text");
        let forged = one.replace("the photo", "a forgery").into_bytes();
        let got = decode(&text(&[genesis, turned, &forged])).expect("read");
        assert!(matches!(got.belongs, Belongs::Signature { at: 2, seq: 3, .. }), "{:?}", got.belongs);
    }

    #[test]
    fn what_is_not_a_record_code_is_refused_by_its_kind() {
        let pile = ledger(1);
        let note = seal(Law::Two, &OLD, 1, Some(&pile[0]), "annotation", Value::Obj(vec![("note_md".into(), Value::Str("x".into()))]));
        let of = |t: &str| decode(t).map(|_| ()).expect_err("refused");
        assert_eq!(of("zikaron-grant:abc"), Bad::Prefix);
        assert_eq!(of(PREFIX), Bad::Text(0));
        assert_eq!(of(&format!("{PREFIX}not base64!")), Bad::Text(0));
        assert_eq!(of(&format!("{PREFIX}{}", "A".repeat(CAP))), Bad::Long);
        assert_eq!(of(&text(&[&b"{}".to_vec()])), Bad::Shape);
        assert_eq!(of(&text(&[&pile[0]])), Bad::Shape, "no record in it");
        assert_eq!(of(&text(&[&pile[1]])), Bad::Shape, "no opening entry in it");
        assert_eq!(of(&text(&[&pile[0], &pile[1], &pile[3]])), Bad::Shape, "two records");
        assert_eq!(of(&text(&[&pile[0], &note, &pile[1]])), Bad::Shape, "a note among them");
        assert_eq!(of(&text(&[&pile[0], &pile[0], &pile[1]])), Bad::Shape, "one entry twice");
        let cut = encode(&pile, &id(&pile[1])).expect("made");
        for less in 1..9 {
            assert!(matches!(of(&cut[..cut.len() - less]), Bad::Shape | Bad::Text(2)), "a code cut short by {less}");
        }
    }
}
