use super::Hand;
use crate::action::{Action, Applied, RotateStep};
use crate::shell::Shell;
use crate::task::Kind;
use crate::turn::Card;

const LOOK_EVERY: f64 = 15.0;

const SEAT_EVERY: f64 = 12.0;

const SEAT_BOUND: f64 = 180.0;

const REROOT_WAITS: [Kind; 3] = [Kind::Gate, Kind::Anchor, Kind::RerootFee];

#[derive(Default)]
pub(super) struct Cards {
    up: Option<Card>,
    walked: bool,
    looked_at: f64,
    look: bool,
    cost_for: Option<crate::upgradex::Stage>,
    priced: Option<(usize, u64)>,
    follow: Option<u8>,
    pressed: Option<(Kind, u64)>,
    reread: bool,
    fee: bool,
    walk: Option<Walk>,
    undoing: bool,
    home_next: bool,
}

#[derive(Default)]
pub(super) struct Quiet {
    rotate: Option<f64>,
    face: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leg {
    Declare,
    Accede,
    Withdraw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Walk {
    leg: Leg,
    last: Option<u64>,
}

impl Walk {
    fn of(a: &Action) -> Option<Walk> {
        let at = |leg, last| Some(Walk { leg, last });
        match a {
            Action::Rotate { step: RotateStep::Hand { .. } } => at(Leg::Declare, None),
            Action::Rotate { step: RotateStep::Declare { chain } } => at(Leg::Declare, Some(*chain)),
            Action::Rotate { step: RotateStep::Accede { chain } } => at(Leg::Accede, Some(*chain)),
            Action::Rotate { step: RotateStep::Withdraw { chain } } => at(Leg::Withdraw, Some(*chain)),
            _ => None,
        }
    }

    fn next(self, stage: &crate::rotatex::Stage) -> Option<RotateStep> {
        use crate::rotatex::Stage;
        let (chain, step) = match (self.leg, stage) {
            (Leg::Declare, Stage::Declare { chain }) => (*chain, RotateStep::Declare { chain: *chain }),
            (Leg::Accede, Stage::Accede { chain }) => (*chain, RotateStep::Accede { chain: *chain }),
            (Leg::Withdraw, Stage::Declared { chain, .. }) => (*chain, RotateStep::Withdraw { chain: *chain }),
            _ => return None,
        };
        (self.last != Some(chain)).then_some(step)
    }
}

pub(super) struct Marks {
    walks: bool,
    walk: Option<Walk>,
    undoes: bool,
    looks: bool,
    reroot: Option<[(Kind, u64); 3]>,
}

impl Cards {
    pub(super) fn walked(&self) -> bool {
        self.walked
    }

    pub(super) fn undoing(&self) -> bool {
        self.undoing
    }

    pub(super) fn following(&self) -> bool {
        self.follow.is_some()
    }

    pub(super) fn before(&self, card: Option<Card>, a: &Action, shell: &Shell) -> Marks {
        let reads = matches!(a, Action::FaceReread | Action::FaceBooks | Action::FaceRerootFee { go: false } | Action::EstimateGas { .. });
        Marks {
            walks: super::walks(a),
            walk: Walk::of(a),
            undoes: matches!(a, Action::Rotate { step: RotateStep::Cancel | RotateStep::Withdraw { .. } }),
            looks: matches!(a, Action::Rotate { step: RotateStep::Begin { .. } | RotateStep::Hand { .. } | RotateStep::Write | RotateStep::Cancel | RotateStep::SweepTo { .. } }),
            reroot: (card == Some(Card::Reroot) && !reads).then(|| REROOT_WAITS.map(|k| (k, shell.tasks.landings(k)))),
        }
    }

    pub(super) fn after(&mut self, m: Marks, got: &Applied) {
        let went = super::answer::went_well(got);
        self.walked |= m.walks && went;
        self.look |= m.looks && went;
        self.home_next |= m.reroot.is_some() && matches!(got, Applied::Genesised { .. });
        if m.walk.is_some() || m.undoes {
            self.walk = m.walk.filter(|_| went);
            self.undoing = m.undoes && went;
        }
        let Some(marks) = m.reroot else { return };
        match got {
            Applied::Started(k) => self.pressed = marks.into_iter().find(|(x, _)| x == k).or(self.pressed),
            _ => self.reread = true,
        }
    }

    pub(super) fn told(&mut self, a: &Applied) {
        self.reread |= matches!(a, Applied::RerootMade { .. });
    }
}

impl Hand {
    fn start(&mut self, a: Action) -> Applied {
        crate::action::apply(&mut self.shell, a)
    }

    fn priced(&mut self, a: Action) -> Applied {
        let got = self.start(a);
        match &got {
            Applied::Trouble(f) => {
                self.shell.failed.insert(Kind::Gas, f.clone());
            }
            Applied::Started(_) => {
                self.shell.failed.remove(&Kind::Gas);
            }
            _ => {}
        }
        got
    }

    pub(super) fn carded(&mut self, now: f64) -> Option<f64> {
        if !self.shell.unlocked() {
            return None;
        }
        let card = self.on.card;
        let opened = self.cards.up != card;
        if opened {
            let over = self.cards.up.is_none() && crate::action::rotation_stage(&self.shell) == Some(crate::rotatex::Stage::Done);
            self.cards = Cards { up: card, walked: self.cards.walked && !over, look: true, reread: true, ..Cards::default() };
        }
        match card? {
            Card::Rotate => self.rotate_card(opened, now),
            Card::Upgrade => {
                self.upgrade_card();
                None
            }
            Card::Send => {
                self.send_card();
                None
            }
            Card::Reroot => {
                self.reroot_card();
                None
            }
            Card::Grant => {
                if opened {
                    self.start(Action::ReadChainTime);
                }
                None
            }
            Card::Bridge => None,
        }
    }

    pub(super) fn seat_turn(&mut self, now: f64) -> Option<f64> {
        let idle = ![Kind::Persona, Kind::FaceBooks].into_iter().any(|k| self.shell.tasks.in_flight(k));
        if !self.shell.unlocked() || self.on.page != "persona" || self.on.card.is_some() || !idle {
            return None;
        }
        let crate::facex::State::Read(b) = &self.shell.persona else { return None };
        let sent = self.shell.tasks.landed_at(Kind::Anchor)?;
        let waits = crate::shown::persona::pending(&self.shell, Some(&b.table)).iter().any(|(r, q)| q.is_none() && crate::shown::persona::sent_here(&self.shell, r));
        if !waits || now > sent + SEAT_BOUND {
            return None;
        }
        let at = self.shell.tasks.landed_at(Kind::Persona).filter(|at| *at >= sent).map_or(sent, |at| at + SEAT_EVERY);
        if now < at {
            return Some(at - now);
        }
        self.start(Action::FaceReread);
        None
    }

    pub(super) fn half_done(&mut self) {
        let read = self.shell.chain_read_at;
        if !self.shell.unlocked() || read.is_none() || self.on.card.is_some() {
            return;
        }
        let unread = self.shell.rotation.is_none() && self.shell.rows.is_some();
        if unread && self.quiet.rotate != read && !self.shell.tasks.in_flight(Kind::Rotate) && self.shell.rot_sending.is_none() {
            self.quiet.rotate = read;
            self.start(Action::Rotate { step: RotateStep::Look });
        }
        let rerooted = |sh: &Shell| sh.seated().is_some_and(|(me, _)| me.reroot_of.is_some() || sh.identities.iter().flat_map(|r| &r.rows).any(|x| x.reroot_of.is_some() && x.reroot_of == me.address(crate::roles::Role::Author)));
        if self.quiet.face != read && crate::turn::face_unread(&self.shell) && rerooted(&self.shell) {
            self.quiet.face = read;
            self.start(Action::FaceReread);
        }
    }

    fn rotate_card(&mut self, opened: bool, now: f64) -> Option<f64> {
        if self.shell.set_up_seat().is_some() {
            return None;
        }
        if opened {
            if self.shell.rows.is_none() {
                self.start(Action::ReadLedger);
            }
            if !matches!(self.shell.persona, crate::facex::State::Read(_)) && !self.shell.tasks.in_flight(Kind::Persona) && self.shell.home.is_some() {
                self.start(Action::FaceReread);
            }
        }
        let unread = self.shell.rows.is_none() && self.shell.tasks.in_flight(Kind::Ledger);
        if unread || self.shell.tasks.in_flight(Kind::Rotate) || self.shell.rot_sending.is_some() {
            return None;
        }
        if self.goes_to_the_next_chain() {
            return None;
        }
        if !self.cards.look {
            if !crate::shown::seen(&self.shell).rotation(self.cards.walked).due(self.shell.rot_sending.is_some()) {
                return None;
            }
            let left = self.cards.looked_at + LOOK_EVERY - now;
            if left > 0.0 {
                return Some(left);
            }
        }
        self.cards.look = false;
        self.cards.looked_at = now;
        self.start(Action::Rotate { step: RotateStep::Look });
        None
    }

    fn goes_to_the_next_chain(&mut self) -> bool {
        let Some(walk) = self.cards.walk.take() else { return false };
        let stands = !self.shell.failed.contains_key(&Kind::Rotate) && self.shell.rot_reverted.is_none() && self.shell.rot_unread.is_none();
        let stage = crate::shown::seen(&self.shell).rotation(self.cards.walked).stage;
        let Some(step) = walk.next(&stage).filter(|_| stands) else { return false };
        let a = Action::Rotate { step };
        let again = Walk::of(&a);
        let went = super::answer::went_well(&self.start(a));
        self.cards.walk = again.filter(|_| went);
        went
    }

    fn upgrade_card(&mut self) {
        use crate::upgradex::Stage;
        let up = crate::shown::seen(&self.shell).upgrade(self.beat.upgrade_auto);
        let asks = up.read && !self.beat.upgrade_auto && !matches!(up.stage, Stage::Done | Stage::Handed | Stage::Nothing) && self.cards.cost_for.as_ref() != Some(&up.stage);
        if asks && self.priced(Action::UpgradeCost) != Applied::Refused(Kind::Rotate) {
            self.cards.cost_for = Some(up.stage);
        }
    }

    fn send_card(&mut self) {
        let want = (self.shell.sendable_now(), self.shell.gas_epoch);
        if want.0 == 0 || self.cards.priced == Some(want) || self.shell.tasks.in_flight(Kind::Gas) || self.shell.tasks.in_flight(Kind::Anchor) || self.follows_the_ledger() {
            return;
        }
        self.cards.follow = None;
        let want = (self.shell.sendable_now(), self.shell.gas_epoch);
        if want.0 > 0 {
            let got = self.priced(Action::EstimateGas { count: want.0 });
            self.cards.priced = Some((want.0, self.shell.gas_epoch)).filter(|_| !matches!(got, Applied::Refused(_)));
        }
    }

    fn follows_the_ledger(&mut self) -> bool {
        match self.cards.follow {
            None if self.shell.queue.submitted().is_empty() && self.shell.queue_uncovered_now() => {
                let asked = matches!(self.start(Action::Audit), Applied::Started(_) | Applied::Refused(_));
                self.cards.follow = asked.then_some(0);
                asked
            }
            Some(0 | 1) if self.shell.tasks.in_flight(Kind::Audit) => true,
            Some(stage @ (0 | 1)) => {
                if self.shell.catch_up_from_report() {
                    self.cards.follow = Some(2);
                    return true;
                }
                let again = stage == 0 && !self.shell.failed.contains_key(&Kind::Audit) && !self.shell.audit_in_step() && matches!(self.start(Action::Audit), Applied::Started(_));
                if again {
                    self.cards.follow = Some(1);
                }
                again
            }
            Some(_) => self.shell.catching_up(),
            None => false,
        }
    }

    fn reroot_card(&mut self) {
        if self.cards.pressed.is_some_and(|(k, mark)| self.shell.tasks.answered_since(k, mark)) {
            self.cards.pressed = None;
            self.cards.reread = true;
        }
        if [Kind::Persona, Kind::FaceBooks, Kind::RerootFee].into_iter().any(|k| self.shell.tasks.in_flight(k)) {
            return;
        }
        if std::mem::take(&mut self.cards.reread) {
            if self.cards.home_next {
                self.shell.book_changed();
                self.shell.count_here();
            }
            self.cards.fee = true;
            self.start(Action::FaceReread);
            self.start(Action::FaceBooks);
        } else if std::mem::take(&mut self.cards.home_next) {
            if let Some(crate::shown::reroot::Go::Write(home @ Action::FaceHome { .. })) = crate::shown::reroot::flow(&self.shell).map(|f| f.go) {
                let stamp = self.shell.tasks.landings(Kind::Gate);
                if self.start(home) == Applied::Started(Kind::Gate) {
                    self.cards.pressed = Some((Kind::Gate, stamp));
                }
            }
        } else if std::mem::take(&mut self.cards.fee) && crate::shown::reroot::flow(&self.shell).is_some_and(|f| f.now == 3 && f.side == crate::facex::Side::Old) {
            self.start(Action::FaceRerootFee { go: false });
        }
    }
}
