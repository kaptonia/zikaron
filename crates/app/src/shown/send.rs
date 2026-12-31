use super::grants::{revoke_also, span_say};
use super::words::{eth_exact, held_amount, no_amount};
use super::{b, list, marked, obj, opt, s, text, Amount, Mark, Seen};
use crate::key::Address;
use crate::lang::{fill1, fill2, t, Key};
use crate::rotatex::Stage as Turned;
use crate::task::{Kind, Offer};
use crate::upgradex::{Leg, Stage};
use zikaron::json::Value;

pub struct Quote {
    pub first: String,
    pub then: Option<String>,
    pub gas: Option<String>,
    pub cap: String,
    pub source: Option<&'static str>,
    pub left: Option<String>,
}

pub struct Bump {
    pub unheld: bool,
    pub entries: usize,
    pub old: Option<String>,
    pub price: String,
    pub new: String,
    pub cap: u64,
    pub gas_limit: u64,
    pub txs: Vec<String>,
    pub left: Option<String>,
}

pub struct Upgrade {
    pub stage: Stage,
    pub leg: Option<Leg>,
    pub read: bool,
    pub costing: bool,
    pub done: bool,
    pub handed: bool,
    pub cost: Option<(usize, u128)>,
    pub steps: Vec<(Key, Mark, String)>,
    pub note: Option<String>,
    pub stopped: Option<String>,
}

pub struct Rotation {
    pub stage: Turned,
    pub busy: bool,
    pub held: Option<u128>,
    pub made: Option<Address>,
    pub given: Option<Address>,
    pub handed: Option<Address>,
    pub sweep_to: Option<Address>,
    pub current: Option<Address>,
    pub words: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Bare,
    Step(usize),
    Sweep(u64),
}

#[derive(Clone, Debug)]
pub enum StepSaid {
    Words(String),
    Amount(Amount),
}

pub struct StepRow {
    pub at: At,
    pub title: String,
    pub mark: Mark,
    pub said: StepSaid,
}

impl StepRow {
    fn words(at: At, title: String, mark: Mark, said: String) -> StepRow {
        StepRow { at, title, mark, said: StepSaid::Words(said) }
    }
}

pub struct Revoking {
    pub record: String,
    pub window: String,
    pub grantee: String,
    pub also: Option<String>,
}

impl Seen<'_> {
    pub fn goes_later(&self, own: &str, count: usize) -> bool {
        self.shell.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(own) && !q.step.in_flight()) && !self.shell.next_batch(count).iter().any(|b| b.eq_ignore_ascii_case(own))
    }

    pub fn quote(&self, count: usize, asking: bool, follow: Option<&str>) -> Quote {
        let gas = self.shell.gas.filter(|(n, _)| *n == count && !asking).map(|(_, g)| g);
        let chain = self.shell.gas_lane.as_ref().map(|(c, _)| *c).or(self.shell.settings.chain_id());
        let left = &self.shell.fees_left;
        Quote {
            first: fill1(Key::U3FirstN, &count.to_string()),
            then: follow.filter(|e| self.goes_later(e, count)).map(|e| fill1(Key::PsSendThen, &super::persona::row_named(self.shell, e))),
            gas: gas.map(|g| g.to_string()),
            cap: self.fee_words(chain, self.shell.fees.unwrap_or_else(zikaron_anchor::send::Fees::fallback).cap_wei()),
            source: gas.and_then(|_| crate::chainx::fee_source_line(self.shell.fees.as_ref())).map(t),
            left: (gas.is_some() && !left.is_empty()).then(|| fill1(Key::U3FeeLeftNodes, &left.join(" \u{b7} "))),
        }
    }

    pub fn bump(&self, tx: &str) -> Option<Bump> {
        let stuck = self.shell.stuck.as_ref().filter(|s| s.txs.last().map(String::as_str) == Some(tx))?;
        let (fees, base_now, unheld) = match &stuck.offer {
            Offer::Resend { fees, base_now } => (*fees, *base_now, false),
            Offer::Unheld { fees, base_now } => (*fees, *base_now, true),
            _ => return None,
        };
        let at_gas = |per_gas: u64| self.fee_words(Some(stuck.chain), zikaron_anchor::send::Fees { max_fee: per_gas, ..fees }.at_gas(stuck.sent.gas_limit));
        Some(Bump {
            unheld,
            entries: self.shell.queue.items.iter().filter(|q| q.step.awaited().is_some_and(|(t, _)| t == stuck.txs)).count(),
            old: (!unheld).then(|| at_gas(stuck.sent.max_fee)),
            price: at_gas(base_now),
            new: self.fee_words(Some(stuck.chain), fees.cap_wei()),
            cap: fees.max_fee,
            gas_limit: stuck.sent.gas_limit,
            txs: stuck.txs.clone(),
            left: (!stuck.left.is_empty()).then(|| fill1(Key::U3FeeLeftNodes, &stuck.left.iter().map(crate::chainx::said_of).collect::<Vec<_>>().join(" \u{b7} "))),
        })
    }

    pub fn upgrade(&self, auto: bool) -> Upgrade {
        let stage = self.shell.upgrade.clone().unwrap_or(Stage::Nothing);
        let at = stage.step().unwrap_or(0);
        let early = self.shell.failed.get(&Kind::Anchor).is_some_and(|f| f.which() == Some(crate::fault::Known::TooEarly));
        let leg = crate::upgradex::leg(&stage, &self.shell.queue);
        let read = self.shell.upgrade.is_some() && crate::upgradex::known(self.shell.upgrade_read, leg);
        let cost = crate::upgradex::cost_now(&stage, read, leg, self.shell.upgrade_cost.as_ref());
        let costing = !read || self.shell.tasks.in_flight(Kind::Rotate);
        let (handed, done) = (stage == Stage::Handed, stage == Stage::Done);
        let steps = [Key::UpStepOld, Key::UpStepClose, Key::UpStepGenesis, Key::UpStepWrite]
            .into_iter()
            .enumerate()
            .map(|(i, k)| {
                let n = i + 1;
                let (mark, said) = if n < at || done {
                    (Mark::Ok, String::new())
                } else if n == at {
                    match &stage {
                        Stage::Anchor { owed } => (if auto { Mark::Busy } else { Mark::Todo }, fill1(Key::UpOwed, &owed.to_string())),
                        Stage::Closing { .. } | Stage::Continuing { .. } => {
                            let leg = leg.unwrap_or(Leg::Unsent);
                            let mark = if leg == Leg::Out || auto || early { Mark::Busy } else { Mark::Todo };
                            (mark, t(crate::upgradex::leg_words(leg, early)).to_string())
                        }
                        _ => (if auto { Mark::Busy } else { Mark::Todo }, String::new()),
                    }
                } else {
                    (Mark::Todo, String::new())
                };
                (k, mark, said)
            })
            .collect();
        let waits = !auto && !done;
        let note = match cost {
            _ if !waits => None,
            Some((txs, wei)) if txs > 0 => Some(fill2(Key::UpConfirmSends, &txs.to_string(), &self.basis_fee_words(wei))),
            Some(_) => None,
            None if costing => Some(t(Key::PeekReading).to_string()),
            None => None,
        };
        let stopped = crate::upgradex::WALKED.iter().find_map(|k| self.shell.failed.get(k)).filter(|f| waits && f.which() != Some(crate::fault::Known::TooEarly)).map(|f| f.human().to_string());
        Upgrade { stage, leg, read, costing, done, handed, cost, steps, note, stopped }
    }

    pub fn rotation(&self, walked: bool) -> Rotation {
        let mut stage = crate::action::rotation_stage(self.shell).unwrap_or(Turned::Ready);
        if stage == Turned::Done && !walked && self.shell.handed.is_none() {
            stage = crate::action::start_stage(self.shell).unwrap_or(Turned::Ready);
        }
        let held = match &stage {
            Turned::Sweep { chain, .. } => self.shell.rot_sweep_held.as_ref().filter(|(c, _, _)| c == chain).map(|(_, v, _)| *v),
            _ => None,
        };
        let now = self.shell.identities.as_ref().and_then(|r| r.now());
        let office = now.and_then(|(r, s)| r.office(s));
        let handed = self.shell.handed.as_deref().and_then(Address::parse);
        Rotation {
            busy: self.shell.tasks.in_flight(Kind::Rotate) || self.shell.tasks.in_flight(Kind::Anchor),
            held,
            made: office.as_ref().and_then(|o| o.next).map(Address),
            given: self.shell.rot_given.or(handed),
            handed,
            sweep_to: handed.map(|h| self.shell.rot_sweep_to.unwrap_or(h)),
            current: office.map(|o| Address(o.current)),
            words: now.map(|(r, _)| r.kind() == crate::identity::Kind::Words).unwrap_or(false),
            stage,
        }
    }

    pub fn swept_rows(&self) -> Vec<(u64, Amount)> {
        use crate::rotatex::Settled;
        crate::action::swept_now(self.shell)
            .into_iter()
            .map(|(chain, how)| {
                let unit = |x: &str| self.gas_words(Some(chain), x);
                let said = match how {
                    Settled::Sent { value, .. } => no_amount(fill1(if self.shell.handed.is_some() { Key::RotSweepOutSent } else { Key::RotSweepSent }, &unit(&eth_exact(value)))),
                    Settled::Short { held, .. } => held_amount(held, |x| fill1(Key::RotSweepShort, &unit(x))),
                    Settled::Left { held: Some(held) } => held_amount(held, |x| fill1(Key::RotSweepLeft, &unit(x))),
                    Settled::Left { held: None } => no_amount(t(Key::RotSweepLeftUnread)),
                };
                (chain, said)
            })
            .collect()
    }

    fn sweep_said(&self, r: &Rotation, chain: u64, send: Option<u128>) -> (Mark, String) {
        let unread = !r.busy && self.shell.rot_unread.is_some();
        match (r.held, send) {
            (Some(v), _) => (Mark::Busy, fill1(Key::RotSweepOut, &self.gas_words(Some(chain), &eth_exact(v)))),
            _ if crate::rotatex::step_waits(&r.stage, self.shell.rot_sending) => (Mark::Busy, t(Key::UpWaiting).to_string()),
            _ if unread => (Mark::Warn, fill1(Key::RotUnread, &chain.to_string())),
            (None, Some(v)) => (Mark::Todo, fill1(if r.handed.is_some() { Key::RotSweepOutSend } else { Key::RotSweepSend }, &self.gas_words(Some(chain), &eth_exact(v)))),
            _ if r.busy => (Mark::Busy, t(Key::RotReading).to_string()),
            _ => (Mark::Warn, fill1(Key::RotUnread, &chain.to_string())),
        }
    }

    fn chain_said(&self, r: &Rotation, on: &Turned) -> (Mark, String) {
        let queue = &self.shell.queue.items;
        let out: Vec<String> = queue.iter().filter(|q| q.step.in_flight()).map(|q| q.id.clone()).collect();
        let anchor_out = self.shell.tasks.in_flight(Kind::Anchor);
        let unread = !r.busy && self.shell.rot_unread.is_some();
        let first = self.shell.basis_chains().first().map(|(c, _, _)| *c).unwrap_or_default();
        let anchor_failed = |id: &str| queue.iter().any(|q| q.id.eq_ignore_ascii_case(id) && matches!(q.step, crate::queue::Step::Reverted { .. }));
        match on {
            Turned::Anchoring { id } if crate::rotatex::succession_out(id, anchor_out, &out) => (Mark::Busy, t(Key::UpWaiting).to_string()),
            on if crate::rotatex::step_waits(on, self.shell.rot_sending) && self.shell.rot_sweep_out.is_none() => (Mark::Busy, t(Key::UpWaiting).to_string()),
            _ if self.shell.rot_short_said() && !r.busy => (Mark::Warn, t(Key::RotNewShort).to_string()),
            Turned::Anchoring { id } if anchor_failed(id) => (Mark::Warn, t(Key::RotFailedInBlock).to_string()),
            Turned::Anchoring { .. } if unread && matches!(r.stage, Turned::Anchoring { .. }) => (Mark::Warn, fill1(Key::RotUnread, &first.to_string())),
            _ => (Mark::Todo, String::new()),
        }
    }

    pub fn rotation_rows(&self, r: &Rotation) -> Vec<StepRow> {
        let at = r.stage.step().unwrap_or(0);
        let mut rows = Vec::new();
        if at == 0 {
            return rows;
        }
        let many = self.shell.basis_chains().len() > 1;
        let ended = r.stage == Turned::Done || matches!(&r.stage, Turned::Sweep { then: None, .. });
        let on_chain = match &r.stage {
            Turned::Sweep { then, .. } => then.as_deref(),
            on => Some(on),
        };
        let failed_row = self.shell.rot_reverted.as_ref().map(|x| {
            let row = match x.step {
                "declare" => 1,
                "sweep" => 3,
                _ => 4,
            };
            (row, if x.out_of_gas() { fill2(Key::RotOutOfGas, &x.used.unwrap_or_default().to_string(), &x.limit.to_string()) } else { t(Key::RotFailedInBlock).to_string() })
        });
        let handed_sweep = r.handed.is_some() && (matches!(r.stage, Turned::Sweep { .. }) || !crate::action::swept_now(self.shell).is_empty());
        for (n, k) in [(1, Key::RotStepKey), (2, Key::RotStepWrite), (3, Key::RotStepSweep), (4, Key::RotStepChain)] {
            let title = t(k).to_string();
            if n == 3 {
                if r.given.is_some() && !handed_sweep {
                    continue;
                }
                if let Turned::Sweep { chain, send, .. } = &r.stage {
                    let (mark, said) = self.sweep_said(r, *chain, *send);
                    if many {
                        rows.push(StepRow::words(At::Bare, title, Mark::Todo, String::new()));
                        rows.push(StepRow::words(At::Sweep(*chain), crate::readnets::chain_name(*chain, None), mark, said));
                    } else {
                        rows.push(StepRow::words(At::Step(n), title, mark, said));
                    }
                } else if at > 3 && !crate::action::sweep_open(self.shell) {
                    let swept = self.swept_rows();
                    match swept.as_slice() {
                        [(_, said)] if !many => rows.push(StepRow { at: At::Step(n), title, mark: Mark::Ok, said: StepSaid::Amount(said.clone()) }),
                        _ => {
                            rows.push(StepRow::words(At::Bare, title, Mark::Ok, String::new()));
                            rows.extend(swept.into_iter().map(|(chain, said)| StepRow { at: At::Sweep(chain), title: crate::readnets::chain_name(chain, None), mark: Mark::Ok, said: StepSaid::Amount(said) }));
                        }
                    }
                } else {
                    rows.push(StepRow::words(At::Bare, title, Mark::Todo, String::new()));
                }
                if let Some((3, said)) = &failed_row {
                    rows.push(StepRow::words(At::Bare, t(Key::RotLastSend).to_string(), Mark::Warn, said.clone()));
                }
                continue;
            }
            let (mark, said) = if ended || (n < at && n != 4) {
                (Mark::Ok, String::new())
            } else if n == 4 {
                on_chain.filter(|_| at >= 3).map(|on| self.chain_said(r, on)).unwrap_or((Mark::Todo, String::new()))
            } else if n == at {
                match &r.stage {
                    Turned::Unread { .. } if r.busy => (Mark::Busy, t(Key::RotReading).to_string()),
                    Turned::Unread { chain, .. } => (Mark::Warn, fill1(Key::RotUnread, &chain.to_string())),
                    on if crate::rotatex::step_waits(on, self.shell.rot_sending) => (Mark::Busy, t(Key::UpWaiting).to_string()),
                    _ => (Mark::Todo, String::new()),
                }
            } else {
                (Mark::Todo, String::new())
            };
            rows.push(StepRow::words(At::Step(n), title, mark, said));
            if let Some((_, said)) = failed_row.as_ref().filter(|(row, _)| *row == n && !ended) {
                rows.push(StepRow::words(At::Bare, t(Key::RotLastSend).to_string(), Mark::Warn, said.clone()));
            }
        }
        rows
    }

    pub fn revoking(&self, grant: &str) -> Revoking {
        let g = self.shell.grants.as_ref().and_then(|x| x.iter().find(|r| r.id == grant));
        Revoking {
            record: g.map(|x| self.work_label(&x.work)).unwrap_or_default(),
            window: span_say(g.and_then(|x| x.window)),
            grantee: g.map(|x| x.grantee.clone()).unwrap_or_default(),
            also: g.and_then(|x| revoke_also(self.shell.grants.as_deref().unwrap_or_default(), x, false)),
        }
    }

    pub fn cost_said(&self) -> &'static str {
        t(if self.shell.settings.auto_anchor { Key::U3CostSendNext } else { Key::U3CostQueue })
    }
}

impl Rotation {
    pub fn due(&self, sending: bool) -> bool {
        (self.stage.waits_on_chain() || self.held.is_some()) && !self.busy && !sending
    }
}

fn rotation_out(r: &Rotation) -> Value {
    let chain = match &r.stage {
        Turned::Declare { chain } | Turned::Accede { chain } => Some(*chain),
        Turned::Sweep { chain, .. } | Turned::Declared { chain, .. } | Turned::TakenUp { chain, .. } | Turned::Unread { chain, .. } => Some(*chain),
        _ => None,
    };
    let hex = |a: Option<Address>| text(a.map(|a| a.hex()));
    obj(vec![
        ("stage", s(r.stage.as_str())),
        ("step", opt(r.stage.step(), super::len)),
        ("busy", b(r.busy)),
        ("chain", opt(chain, super::n)),
        ("words", b(r.words)),
        ("next", hex(r.made.or(r.given))),
        ("handed", hex(r.handed)),
        ("sweepTo", hex(r.sweep_to)),
        ("current", hex(r.current)),
    ])
}

pub struct View<'a> {
    pub count: Option<usize>,
    pub follow: Option<&'a str>,
    pub upgrading: bool,
    pub walked: bool,
    pub revoke: Option<&'a str>,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let count = v.count.unwrap_or_else(|| shell.sendable_here());
    let q = seen.quote(count, false, v.follow);
    let up = seen.upgrade(v.upgrading);
    let bump = shell.stuck.as_ref().and_then(|x| x.txs.last()).and_then(|tx| seen.bump(tx));
    let failed = |k: Kind| opt(shell.failed.get(&k).map(super::words::fault_out), |v| v);
    obj(vec![
        ("count", super::len(count)),
        ("first", s(&q.first)),
        ("then", text(q.then.as_ref())),
        ("gas", text(q.gas.as_ref())),
        ("cap", s(&q.cap)),
        ("source", text(q.source)),
        ("left", text(q.left.as_ref())),
        ("estimating", b(shell.tasks.in_flight(Kind::Gas))),
        ("sending", b(shell.tasks.in_flight(Kind::Anchor))),
        ("estimateFailed", failed(Kind::Gas)),
        ("sendFailed", failed(Kind::Anchor)),
        ("cost", s(seen.cost_said())),
        ("record", s(t(seen.anchor_key()))),
        (
            "bump",
            opt(bump.as_ref(), |x| {
                obj(vec![
                    ("unheld", b(x.unheld)),
                    ("tx", text(x.txs.last())),
                    ("entries", super::len(x.entries)),
                    ("old", text(x.old.as_ref())),
                    ("price", s(&x.price)),
                    ("new", s(&x.new)),
                    ("cap", s(x.cap.to_string())),
                    ("left", text(x.left.as_ref())),
                ])
            }),
        ),
        (
            "upgrade",
            obj(vec![
                ("pending", b(shell.upgrade.as_ref().is_some_and(Stage::pending))),
                ("done", b(up.done)),
                ("handed", b(up.handed)),
                ("ready", b(up.cost.is_some())),
                ("walking", b(v.upgrading)),
                ("steps", list(&up.steps, |(k, m, said)| obj(vec![("title", s(t(*k))), ("state", marked(*m, said))]))),
                ("note", text(up.note.as_ref())),
                ("stopped", text(up.stopped.as_ref())),
            ]),
        ),
        ("rotation", rotation_out(&seen.rotation(v.walked))),
        (
            "revoke",
            opt(v.revoke, |g| {
                let r = seen.revoking(g);
                obj(vec![("record", s(&r.record)), ("window", s(&r.window)), ("grantee", s(&r.grantee)), ("also", text(r.also.as_ref()))])
            }),
        ),
    ])
}
