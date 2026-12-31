use zikaron::json::Value;

use super::selves::unhomed;
use crate::fault::Known;
use crate::key::Address;
use crate::lang::{fill1, fill2, t, Key};
use crate::rotatex::{Book, Lack, Stage};
use crate::shell::{SetUp, Shell};
use crate::shown::persona::chain_name;
use crate::shown::send::{Rotation, StepSaid};
use crate::shown::words::{eth_exact, id_seat_key};
use crate::shown::{self, b, mark_shade, n, obj, opt, s, text, Mark};
use crate::task::Kind;

const HEADS: [Key; 4] = [Key::RotStepKey, Key::RotStepWrite, Key::RotStepSweep, Key::RotStepChain];

pub(super) struct View {
    pub(super) walked: bool,
    pub(super) undoing: bool,
    pub(super) asks_new_words: bool,
}

fn lamp(m: Mark) -> Value {
    obj(vec![("tone", s(mark_shade(m))), ("busy", b(matches!(m, Mark::Busy | Mark::Work)))])
}

fn each_chain(sh: &Shell, r: &Rotation, step: Key) -> Vec<Value> {
    let chains = sh.basis_chains();
    if chains.len() < 2 {
        return Vec::new();
    }
    let goes = match (&r.stage, step) {
        (Stage::Declare { .. } | Stage::Unread { written: false, .. }, Key::RotStepKey) => r.made.or(r.given),
        (Stage::Accede { .. } | Stage::Unread { written: true, .. }, Key::RotStepChain) => r.current,
        _ => return Vec::new(),
    };
    let Some(next) = goes else { return Vec::new() };
    chains
        .iter()
        .map(|(chain, _, _)| {
            let done = sh.rotation.iter().flatten().find(|c| c.chain == *chain).is_some_and(|c| match c.book {
                Book::Read { pending, current, .. } if step == Key::RotStepKey => pending == next.0 || current == next.0,
                Book::Read { current, .. } => current == next.0,
                _ => false,
            });
            let (mark, word) = match done {
                true => (Mark::Ok, Key::Done),
                false if sh.rot_sending == Some(*chain) => (Mark::Busy, Key::UpWaiting),
                false => (Mark::Todo, Key::NotYet),
            };
            obj(vec![("title", s(chain_name(sh, *chain))), ("said", s(t(word))), ("lamp", lamp(mark))])
        })
        .collect()
}

fn steps(sh: &Shell, r: &Rotation) -> Vec<Value> {
    let heads = HEADS.map(|k| (k, t(k).to_string()));
    let mut out: Vec<(Key, String, Mark, String, Vec<Value>)> = Vec::new();
    for row in shown::seen(sh).rotation_rows(r) {
        let said = match row.said {
            StepSaid::Words(x) => x,
            StepSaid::Amount(x) => x.shown,
        };
        match (heads.iter().find(|(_, title)| *title == row.title), out.last_mut()) {
            (Some((k, title)), _) => out.push((*k, title.clone(), row.mark, said, Vec::new())),
            (None, Some(head)) => head.4.push(obj(vec![("title", s(row.title)), ("said", s(said)), ("lamp", lamp(row.mark))])),
            (None, None) => {}
        }
    }
    if r.handed.is_some() {
        out.sort_by_key(|(k, ..)| *k == Key::RotStepSweep);
    }
    let at = r.stage.step().unwrap_or(0);
    out.into_iter()
        .enumerate()
        .map(|(i, (k, title, mark, mut said, mut says))| {
            if k == Key::RotStepChain && said.is_empty() && at > 3 {
                said = match &r.stage {
                    Stage::Anchoring { .. } => t(Key::RotEntryWaits).to_string(),
                    Stage::Accede { .. } if sh.rot_sending.is_none() => t(Key::RotWaitsTake).to_string(),
                    _ => said,
                };
            }
            let mut each = each_chain(sh, r, k);
            each.append(&mut says);
            obj(vec![("title", s(title)), ("said", s(said)), ("lamp", lamp(mark)), ("now", b(at == step_no(k) && mark != Mark::Ok)), ("n", n(i as u64 + 1)), ("says", Value::Arr(each))])
        })
        .collect()
}

fn step_no(k: Key) -> usize {
    HEADS.iter().position(|x| *x == k).map_or(0, |i| i + 1)
}

pub(super) fn underway(sh: &Shell) -> Option<Key> {
    let stage = crate::action::rotation_stage(sh)?;
    let made = sh.rot_given.is_some() || sh.seated().and_then(|(row, _)| row.office(sh.settings.role)).is_some_and(|o| o.next.is_some());
    match (&stage, stage.step()) {
        (Stage::Declared { .. }, _) => Some(HEADS[1]),
        (_, Some(n)) if stage.walking() || made => HEADS.get(n - 1).copied(),
        _ => made.then_some(HEADS[1]),
    }
}

fn lacks(sh: &Shell, stage: &Stage) -> Vec<Value> {
    let row = |chain: u64, said: &str| obj(vec![("chain", n(chain)), ("name", s(chain_name(sh, chain))), ("said", s(said))]);
    match stage {
        Stage::Bookless { chains } => chains.iter().map(|(c, why)| row(*c, t(match why { Lack::NoRow => Key::RotNoBook, Lack::WrongCode => Key::RotWrongBook }))).collect(),
        Stage::Unentered { chains } => chains.iter().map(|c| row(*c, t(Key::FaultNextRotateUnentered))).collect(),
        _ => Vec::new(),
    }
}

fn wei(sh: &Shell, chain: Option<u64>, x: u128) -> String {
    shown::seen(sh).gas_words(chain, &eth_exact(x))
}

fn short_out(sh: &Shell, r: &Rotation) -> Value {
    let Some(short) = sh.rot_short.as_ref().filter(|_| sh.rot_short_said()) else { return Value::Null };
    let chain = short.chain.or(sh.settings.chain_id());
    let have = sh.rot_fresh.iter().find(|(c, _)| Some(*c) == chain).map(|(_, w)| *w);
    let line = match (short.need, have) {
        (Some(need), Some(have)) => Some(fill2(Key::FundsNeedHave, &wei(sh, chain, need), &wei(sh, chain, have))),
        _ => None,
    };
    let to = r.current.or(r.made).map(|a| a.hex());
    obj(vec![("title", s(t(Key::RotNewShort))), ("said", text(line)), ("to", text(to))])
}

fn new_words(sh: &Shell) -> Value {
    let other = sh.seated().and_then(|(row, _)| row.seats().into_iter().find(|x| *x != sh.settings.role));
    let name = other.map(|x| t(id_seat_key(x))).unwrap_or_default();
    let refused = crate::action::new_words_refused(sh);
    let said = refused.as_ref().map(|f| match f.which() {
        Some(Known::SeatUnhomed) => (fill1(Key::RotSeatNoLedger, name), fill1(Key::RotSeatNoLedgerNext, name)),
        Some(Known::LedgerNotFetched) => (fill1(Key::RotSeatUnread, name), fill1(Key::RotSeatUnreadNext, name)),
        _ => (f.human().to_string(), f.next()),
    });
    obj(vec![
        ("may", b(said.is_none())),
        ("why", text(said.as_ref().map(|x| &x.0))),
        ("next", text(said.as_ref().map(|x| &x.1))),
        ("unhomed", text(unhomed(sh).map(|x| fill1(Key::RotUnhomedOf, t(id_seat_key(x)))))),
    ])
}

fn words_note(sh: &Shell) -> Option<String> {
    use crate::action::WordsNote;
    let reg = sh.identities.as_ref()?;
    let (row, seat) = sh.seated()?;
    if !crate::action::words_pending(&row.id) {
        return None;
    }
    let other = row.seats().into_iter().find(|x| *x != seat).map(|x| t(id_seat_key(x)))?;
    match crate::action::words_note(reg, &row.id, seat)? {
        WordsNote::Kept => Some(fill1(Key::RotOldWordsOf, other)),
        WordsNote::OthersFollow => Some(fill1(Key::RotFollowsOf, other)),
    }
}

pub(super) fn out(sh: &Shell, v: &View) -> Value {
    let r = shown::seen(sh).rotation(v.walked);
    let row = sh.seated().map(|(row, _)| row.clone());
    let seat = t(id_seat_key(sh.settings.role));
    let pending = row.as_ref().is_some_and(|x| crate::action::words_pending(&x.id));
    let failed = sh.failed.get(&Kind::Rotate);
    let (chain, to) = match &r.stage {
        Stage::Declared { chain, to } => (Some(*chain), Some(Address(*to).hex())),
        Stage::TakenUp { chain, by } => (Some(*chain), Some(Address(*by).hex())),
        Stage::Declare { chain } | Stage::Accede { chain } | Stage::Unread { chain, .. } | Stage::Sweep { chain, .. } => (Some(*chain), None),
        _ => (None, None),
    };
    let sweep = match &r.stage {
        Stage::Sweep { chain, send, then } => obj(vec![
            ("chain", n(*chain)),
            ("value", text(send.map(|x| x.to_string()))),
            ("held", b(r.held.is_some())),
            ("then", text(then.as_ref().map(|x| x.as_str()))),
        ]),
        _ => Value::Null,
    };
    let entry = match &r.stage {
        Stage::Anchoring { id } => Some(id.clone()),
        Stage::Sweep { then: Some(x), .. } => match x.as_ref() {
            Stage::Anchoring { id } => Some(id.clone()),
            _ => None,
        },
        _ => None,
    };
    let setup = sh.set_up_seat();
    obj(vec![
        ("stage", s(r.stage.as_str())),
        ("under", text(underway(sh).map(t))),
        ("read", b(sh.rotation.is_some())),
        ("busy", b(r.busy || sh.rot_sending.is_some())),
        ("sending", opt(sh.rot_sending, n)),
        ("undoing", b(v.undoing && r.busy)),
        ("setUp", text(setup.as_ref().map(|x| match x { SetUp::Create => "create", SetUp::Fetch => "fetch" }))),
        ("noLedger", s(fill1(if r.words { Key::RotNoLedgerWords } else { Key::RotNoLedgerOf }, seat))),
        ("owed", opt(match &r.stage { Stage::Owed { n } => Some(*n), _ => None }, shown::len)),
        ("chain", text(chain.map(|c| chain_name(sh, c)))),
        ("chainId", opt(chain, n)),
        ("to", text(to)),
        ("lacks", Value::Arr(lacks(sh, &r.stage))),
        ("steps", Value::Arr(steps(sh, &r))),
        ("unread", text(sh.rot_unread.as_ref().filter(|_| !r.busy).map(|_| chain.or(sh.settings.chain_id()).map(|c| fill1(Key::RotUnreadName, &chain_name(sh, c))).unwrap_or_default()))),
        ("words", b(r.words)),
        ("half", b(pending)),
        ("wordsNote", text(words_note(sh))),
        ("newWords", if v.asks_new_words && r.words { new_words(sh) } else { Value::Null }),
        ("vetted", text(sh.rot_vetted.map(|a| a.hex()))),
        ("vetFailed", text(failed.filter(|_| r.stage == Stage::Ready || matches!(r.stage, Stage::Declared { .. })).map(|f| f.human().to_string()))),
        ("handed", text(r.handed.map(|a| a.hex()))),
        ("given", b(r.given.is_some())),
        ("made", b(r.made.is_some())),
        ("newKey", text(r.made.or(r.given).or(r.current.filter(|_| r.stage.step().unwrap_or(0) >= 3)).map(|a| a.hex()))),
        ("oldKey", text(r.current.filter(|_| r.stage.step().unwrap_or(0) < 3).map(|a| a.hex()))),
        ("sweep", sweep),
        ("sweepTo", text(r.sweep_to.map(|a| a.hex()))),
        ("entry", text(entry)),
        ("short", short_out(sh, &r)),
        ("mayCancel", b(r.handed.is_none() && (r.made.is_some() || r.given.is_some()) && r.stage != Stage::Ready && r.stage.step().unwrap_or(0) < 3)),
    ])
}
