use zikaron::json::Value;
use zikaron_glue::book::{self, Form, Kind, Law};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Nothing,
    Unread,
    Handed,
    Anchor { owed: usize },
    Close,
    Closing { id: String },
    Genesis,
    Continuing { id: String },
    Done,
}

impl Stage {
    pub fn step(&self) -> Option<usize> {
        match self {
            Stage::Nothing | Stage::Unread | Stage::Handed => None,
            Stage::Anchor { .. } => Some(1),
            Stage::Close | Stage::Closing { .. } => Some(2),
            Stage::Genesis | Stage::Continuing { .. } => Some(3),
            Stage::Done => Some(4),
        }
    }

    pub fn pending(&self) -> bool {
        !matches!(self, Stage::Nothing | Stage::Unread | Stage::Done)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Stage::Nothing => "nothing",
            Stage::Unread => "unread",
            Stage::Handed => "handed",
            Stage::Anchor { .. } => "anchor",
            Stage::Close => "close",
            Stage::Closing { .. } => "closing",
            Stage::Genesis => "continue",
            Stage::Continuing { .. } => "continuing",
            Stage::Done => "done",
        }
    }
}

fn on_chain(read: &book::Ledger, queue: &crate::queue::Queue) -> crate::chainx::OnChain {
    crate::chainx::OnChain::of(read.anchored_ids().into_iter().map(|id| (None, id)), queue)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Unsent,
    Out,
}

pub fn leg(stage: &Stage, queue: &crate::queue::Queue) -> Option<Leg> {
    let (Stage::Closing { id } | Stage::Continuing { id }) = stage else { return None };
    let rows: Vec<&crate::queue::Queued> = queue.items.iter().filter(|q| q.id.eq_ignore_ascii_case(id)).collect();
    let out = !rows.is_empty() && rows.iter().all(|q| matches!(q.step, crate::queue::Step::Submitted { .. } | crate::queue::Step::Resent { .. }));
    Some(if out { Leg::Out } else { Leg::Unsent })
}

pub fn sends_from(stage: &Stage, chains: &[u64], writing: u64, leg: Option<Leg>) -> Vec<(usize, u64)> {
    let out = leg == Some(Leg::Out);
    let every = |n: usize| chains.iter().map(move |c| (n, *c));
    match stage {
        Stage::Anchor { owed } => std::iter::once((*owed, writing)).chain(every(1)).chain(std::iter::once((1, writing))).collect(),
        Stage::Close => every(1).chain(std::iter::once((1, writing))).collect(),
        Stage::Closing { .. } if out => vec![(1, writing)],
        Stage::Closing { .. } => every(1).chain(std::iter::once((1, writing))).collect(),
        Stage::Genesis => vec![(1, writing)],
        Stage::Continuing { .. } if out => Vec::new(),
        Stage::Continuing { .. } => vec![(1, writing)],
        Stage::Nothing | Stage::Unread | Stage::Handed | Stage::Done => Vec::new(),
    }
}

pub fn known(read: bool, leg: Option<Leg>) -> bool {
    read || leg == Some(Leg::Unsent)
}

pub fn cost_now(stage: &Stage, known: bool, leg: Option<Leg>, cost: Option<&(Stage, usize, u128)>) -> Option<(usize, u128)> {
    if leg == Some(Leg::Out) && matches!(stage, Stage::Continuing { .. }) {
        return Some((0, 0));
    }
    cost.filter(|(s, _, _)| known && s == stage).map(|(_, txs, wei)| (*txs, *wei))
}

pub fn leg_words(leg: Leg, early: bool) -> crate::lang::Key {
    match (leg, early) {
        (_, true) => crate::lang::Key::UpWaitBlock,
        (Leg::Unsent, false) => crate::lang::Key::UpUnsent,
        (Leg::Out, false) => crate::lang::Key::UpWaiting,
    }
}

pub fn stage(items: &[Vec<u8>], fragment: Option<&Value>, me: Option<&str>, queue: &crate::queue::Queue) -> Stage {
    if !items.iter().any(|b| book::check(b).is_ok_and(|e| e.law == Law::One)) {
        return Stage::Nothing;
    }
    let off_chain = |id: &str| fragment.is_some() || queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(id));
    let empty = book::empty_fragment();
    let Ok(read) = book::read(items, fragment.unwrap_or(&empty)) else { return Stage::Nothing };
    match read.form {
        Form::New => return Stage::Nothing,
        Form::Continued => {
            let on = on_chain(&read, queue);
            let genesis = read.entries[read.old_len..].iter().find(|e| e.seq == 0 && e.kind == Kind::Genesis).map(|e| e.id_hex());
            return match genesis {
                Some(id) if on.anywhere(&id) => Stage::Done,
                Some(id) if off_chain(&id) => Stage::Continuing { id },
                Some(_) => Stage::Unread,
                None => Stage::Done,
            };
        }
        Form::Old | Form::Pending => {}
    }
    let Some(me) = me else { return Stage::Nothing };
    let in_office = read.entries[..read.old_len].is_empty() || office_of_old(&read).is_some_and(|o| o.eq_ignore_ascii_case(me));
    if read.handed_off_old(me) || !in_office {
        return Stage::Handed;
    }
    let on = on_chain(&read, queue);
    let on_chain = |id: &str| on.anywhere(id);
    let closing = read.closing_by(me).map(|e| e.id_hex());
    let owed: Vec<String> = read.entries[..read.old_len].iter().map(|e| e.id_hex()).filter(|id| Some(id) != closing.as_ref() && !on_chain(id)).collect();
    if owed.iter().any(|id| !off_chain(id)) {
        return Stage::Unread;
    }
    if !owed.is_empty() {
        return Stage::Anchor { owed: owed.len() };
    }
    let Some(closing) = closing else { return Stage::Close };
    if !on_chain(&closing) {
        return if off_chain(&closing) { Stage::Closing { id: closing } } else { Stage::Unread };
    }
    match genesis_of(items, &read.root, &closing) {
        None => Stage::Genesis,
        Some(id) if off_chain(&id) => Stage::Continuing { id },
        Some(_) => Stage::Unread,
    }
}

fn office_of_old(read: &book::Ledger) -> Option<String> {
    let old = &read.entries[..read.old_len];
    let mut at = old.iter().find(|e| e.seq == 0 && e.kind == Kind::Genesis)?.author.clone();
    let mut successions: Vec<&book::Entry> = old.iter().filter(|e| e.kind == Kind::Succession).collect();
    successions.sort_by_key(|e| e.seq);
    for s in successions {
        if s.author.eq_ignore_ascii_case(&at) {
            if let Some(to) = s.to() {
                at = to.to_string();
            }
        }
    }
    Some(at)
}

pub fn genesis_of(items: &[Vec<u8>], root: &str, closing: &str) -> Option<String> {
    items
        .iter()
        .filter_map(|b| book::check(b).ok())
        .filter(|e| e.law == Law::Two && e.seq == 0 && e.kind == Kind::Genesis)
        .find(|e| e.continues().is_some_and(|(r, c)| r.eq_ignore_ascii_case(root) && c.eq_ignore_ascii_case(closing)))
        .map(|e| e.id_hex())
}

pub fn owed(items: &[Vec<u8>], fragment: Option<&Value>, me: &str, queue: &crate::queue::Queue) -> Vec<String> {
    let empty = book::empty_fragment();
    let Ok(read) = book::read(items, fragment.unwrap_or(&empty)) else { return Vec::new() };
    let on = on_chain(&read, queue);
    let closing = read.closing_by(me).map(|e| e.id_hex());
    read.entries[..read.old_len]
        .iter()
        .map(|e| e.id_hex())
        .filter(|id| Some(id) != closing.as_ref() && !on.anywhere(id))
        .collect()
}

pub const WALKED: [crate::task::Kind; 3] = [crate::task::Kind::Gas, crate::task::Kind::Anchor, crate::task::Kind::Audit];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub stage: Stage,
    pub busy: bool,
    pub failed: bool,
    pub out: bool,
    pub sendable: usize,
    pub priced: bool,
    pub queued: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walk {
    Stop,
    Hold,
    Estimate(usize),
    Send(usize),
    Upgrade,
    Audit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cli {
    Do(Walk),
    Stop { wait: bool },
}

pub fn on_cli(w: Walk, early: bool, sends: bool) -> Cli {
    match w {
        Walk::Stop => Cli::Stop { wait: false },
        Walk::Estimate(_) | Walk::Send(_) if early => Cli::Stop { wait: true },
        Walk::Estimate(_) | Walk::Send(_) if !sends => Cli::Stop { wait: false },
        other => Cli::Do(other),
    }
}

pub fn walk(s: &Seen) -> Walk {
    if matches!(s.stage, Stage::Nothing | Stage::Done | Stage::Handed) {
        return Walk::Stop;
    }
    if s.busy {
        return Walk::Hold;
    }
    if s.failed {
        return Walk::Stop;
    }
    if s.out {
        return Walk::Hold;
    }
    if s.sendable > 0 && s.stage != Stage::Unread {
        return if s.priced { Walk::Send(s.sendable) } else { Walk::Estimate(s.sendable) };
    }
    match &s.stage {
        Stage::Anchor { .. } | Stage::Close | Stage::Genesis => Walk::Upgrade,
        Stage::Closing { .. } | Stage::Continuing { .. } if !s.queued => Walk::Upgrade,
        Stage::Closing { .. } | Stage::Continuing { .. } | Stage::Unread => Walk::Audit,
        Stage::Nothing | Stage::Done | Stage::Handed => Walk::Stop,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_an_upgrade_still_sends_is_its_stages_own() {
        let id = || "0xab".to_string();
        let count = |s: &Stage, leg: Option<Leg>| sends_from(s, &[7, 9], 9, leg).len();
        assert_eq!(sends_from(&Stage::Anchor { owed: 4 }, &[7, 9], 9, None), [(4, 9), (1, 7), (1, 9), (1, 9)], "the succession on each chain, its fee by that chain");
        assert_eq!(count(&Stage::Anchor { owed: 4 }, None), 4);
        assert_eq!(count(&Stage::Close, None), 3);
        assert_eq!(count(&Stage::Closing { id: id() }, Some(Leg::Unsent)), 3, "the closing succession not sent: it and the genesis");
        assert_eq!(count(&Stage::Closing { id: id() }, Some(Leg::Out)), 1, "the closing succession sent: only the genesis");
        assert_eq!(count(&Stage::Genesis, None), 1);
        assert_eq!(count(&Stage::Continuing { id: id() }, Some(Leg::Unsent)), 1, "the genesis not sent: still to send");
        assert_eq!(count(&Stage::Continuing { id: id() }, Some(Leg::Out)), 0, "the genesis sent: nothing more");
        for s in [Stage::Done, Stage::Handed, Stage::Nothing, Stage::Unread] {
            assert_eq!(count(&s, None), 0, "{s:?}");
        }
    }

    #[test]
    fn the_card_says_the_cost_of_its_own_stage_alone() {
        let stale = (Stage::Anchor { owed: 4 }, 3, 63);
        let now = Stage::Continuing { id: "0xab".into() };
        assert_eq!(cost_now(&now, true, Some(Leg::Unsent), Some(&stale)), None, "another stage's estimate");
        assert_eq!(cost_now(&stale.0, known(false, None), None, Some(&stale)), None, "not read on chain");
        assert_eq!(cost_now(&now, true, Some(Leg::Unsent), None), None);
        let own = (now.clone(), 1, 9);
        assert_eq!(cost_now(&now, known(false, Some(Leg::Unsent)), Some(Leg::Unsent), Some(&own)), Some((1, 9)), "not sent: known from the queue, before the chain is read");
        assert_eq!(cost_now(&now, known(false, Some(Leg::Out)), Some(Leg::Out), None), Some((0, 0)), "sent and waiting: nothing more");
        assert!(!known(false, Some(Leg::Out)) && known(true, Some(Leg::Out)));
    }

    #[test]
    fn a_written_steps_place_is_the_queues() {
        use crate::queue::{Queue, Queued, Step};
        let id = "0xab".to_string();
        let at = |step: Step| Queue { chain: 7, items: vec![Queued { id: id.clone(), at: 0, step, chain: 7 }], ..Default::default() };
        let continuing = Stage::Continuing { id: id.clone() };
        assert_eq!(leg(&continuing, &Queue::default()), Some(Leg::Unsent), "in no row");
        assert_eq!(leg(&continuing, &at(Step::Queued)), Some(Leg::Unsent));
        assert_eq!(leg(&continuing, &at(Step::Refused { said: "x".into() })), Some(Leg::Unsent));
        assert_eq!(leg(&continuing, &at(Step::Submitted { tx: "0x1".into(), chain: 7, nonce: Some(6) })), Some(Leg::Out));
        assert_eq!(leg(&Stage::Closing { id: id.clone() }, &at(Step::Resent { txs: vec!["0x1".into()], chain: 7, nonce: Some(6) })), Some(Leg::Out));
        assert_eq!(leg(&Stage::Genesis, &at(Step::Queued)), None);
        assert_eq!(leg_words(Leg::Unsent, false), crate::lang::Key::UpUnsent);
        assert_eq!(leg_words(Leg::Out, false), crate::lang::Key::UpWaiting);
        assert_eq!(leg_words(Leg::Unsent, true), crate::lang::Key::UpWaitBlock);
    }

    fn genesis_one(key: &[u8; 32]) -> (Vec<u8>, String) {
        let addr = zikaron::hexfmt::encode(&zikaron::cryptox::address_of_privkey(key).expect("an address"));
        let sealed = book::seal::<()>(Law::One, &addr, "genesis", 0, None, Value::Obj(vec![("statement_md".into(), Value::Str("开端".into()))]), |pre, domain| {
            let (_, digest) = zikaron::entry::presig_and_digest(pre, domain);
            let (r, s, v) = zikaron::cryptox::sign_digest(key, &digest).ok_or(())?;
            let mut raw = r.to_vec();
            raw.extend_from_slice(&s);
            raw.push(v);
            Ok(zikaron::hexfmt::encode(&raw))
        });
        match sealed {
            book::Sealed::Done(e) => (e.bytes, addr),
            _ => panic!("sealed"),
        }
    }

    #[test]
    fn an_entry_with_this_homes_receipt_is_not_owed_again() {
        let (g, me) = genesis_one(&[0x21; 32]);
        let id = zikaron::hexfmt::encode(&book::entry_id(&g));
        let items = vec![g];
        let empty = crate::queue::Queue { chain: 7, ..Default::default() };
        let read = book::empty_fragment();
        assert_eq!(stage(&items, Some(&read), Some(&me), &empty), Stage::Anchor { owed: 1 });
        assert_eq!(owed(&items, Some(&read), &me, &empty), vec![id.clone()]);
        assert_eq!(stage(&items, None, Some(&me), &empty), Stage::Unread, "the chain not read, and this home knows nothing of it: not taken for one not on chain; victim: one asked to send again what is on chain");
        let queued = crate::queue::Queue { items: vec![crate::queue::Queued { id: id.clone(), at: 0, step: crate::queue::Step::Queued, chain: 7 }], ..empty.clone() };
        assert_eq!(stage(&items, None, Some(&me), &queued), Stage::Anchor { owed: 1 }, "in this home's own queue: known here not to have gone out");
        let mut held = empty.clone();
        held.blocks.push(crate::queue::Block { id: id.to_ascii_uppercase().replace("0X", "0x"), tx: id.clone(), chain: 7, block: 9 });
        assert_eq!(stage(&items, None, Some(&me), &held), Stage::Close);
        assert!(owed(&items, None, &me, &held).is_empty());
        let mut recorded = empty.clone();
        recorded.anchored.push((id.clone(), 7));
        assert_eq!(stage(&items, None, Some(&me), &recorded), Stage::Close);
    }

    #[test]
    fn the_next_step_of_an_upgrade_is_read_in_one_place() {
        let id = || "0xab".to_string();
        let seen = |stage: Stage| Seen { stage, busy: false, failed: false, out: false, sendable: 0, priced: false, queued: false };
        for s in [Stage::Nothing, Stage::Done, Stage::Handed] {
            assert_eq!(walk(&seen(s.clone())), Walk::Stop, "{s:?}: nothing more to do");
        }
        assert_eq!(walk(&Seen { busy: true, failed: true, ..seen(Stage::Close) }), Walk::Hold, "a task in flight is waited on before a failure is read");
        assert_eq!(walk(&Seen { failed: true, ..seen(Stage::Close) }), Walk::Stop, "a step that failed stops the walk");
        assert_eq!(walk(&Seen { out: true, sendable: 2, ..seen(Stage::Close) }), Walk::Hold, "a send in flight is waited on");
        assert_eq!(walk(&Seen { sendable: 2, ..seen(Stage::Close) }), Walk::Estimate(2), "a fee first");
        assert_eq!(walk(&Seen { sendable: 2, priced: true, ..seen(Stage::Close) }), Walk::Send(2), "then the send");
        for s in [Stage::Anchor { owed: 3 }, Stage::Close, Stage::Genesis] {
            assert_eq!(walk(&seen(s.clone())), Walk::Upgrade, "{s:?}: the stage's own step");
        }
        assert_eq!(walk(&Seen { sendable: 2, priced: true, ..seen(Stage::Unread) }), Walk::Audit, "the chain not read: read first, nothing sent");
        assert!(!Stage::Unread.pending() && Stage::Unread.step().is_none());
        assert_eq!(walk(&seen(Stage::Closing { id: id() })), Walk::Upgrade, "the closing succession not queued: queue it again");
        assert_eq!(walk(&Seen { queued: true, ..seen(Stage::Continuing { id: id() }) }), Walk::Audit, "queued and out: read the chain");
    }

    #[test]
    fn on_the_command_line_too_early_is_a_wait_and_queue_only_a_stop() {
        assert_eq!(on_cli(Walk::Send(2), true, true), Cli::Stop { wait: true }, "too early: wait, not a failure");
        assert_eq!(on_cli(Walk::Estimate(2), true, true), Cli::Stop { wait: true });
        assert_eq!(on_cli(Walk::Send(2), false, false), Cli::Stop { wait: false }, "queue only: stop where it is");
        assert_eq!(on_cli(Walk::Send(2), false, true), Cli::Do(Walk::Send(2)), "sending: send");
        assert_eq!(on_cli(Walk::Upgrade, true, false), Cli::Do(Walk::Upgrade), "writing the next entry waits on nothing");
        assert_eq!(on_cli(Walk::Stop, false, true), Cli::Stop { wait: false });
    }
}
