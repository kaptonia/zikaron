use crate::action::{self, Action, Applied};
use crate::fault::Fault;
use crate::shell::Shell;
use crate::task::{Done, Kind, Offer, Outcome};

pub const RESUME_EVERY: f64 = 15.0;

pub const UPGRADE_READ_EVERY: f64 = 5.0;

#[derive(Default)]
pub struct Beat {
    pub told: usize,
    pub last_tick: f64,
    pub pen_look: bool,
    pub upgrade_auto: bool,
    pub upgrade_read_at: f64,
    pub syncing: Vec<Kind>,
    pub sync_said: Vec<Result<Done, Fault>>,
    pub synced_at: Option<f64>,
    pub bumping: bool,
}

impl Beat {
    pub fn starting(now: f64) -> Beat {
        Beat { last_tick: now, ..Beat::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Send,
    Rotate,
    Upgrade,
    Reroot,
    Bridge,
    Grant,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Open<'a> {
    pub page: &'a str,
    pub card: Option<Card>,
}

pub fn landed(shell: &mut Shell, now: f64) -> Vec<Outcome> {
    shell.drain_at(now).into_iter().filter(|o| !o.part).collect()
}

pub fn send_asked(shell: &mut Shell, free: bool) -> Option<usize> {
    (shell.followed && shell.rows_current() && std::mem::take(&mut shell.followed) && shell.settings.auto_anchor && shell.sendable_now() > 0 && free).then(|| shell.sendable_now())
}

pub fn upgrade_asked(shell: &Shell) -> bool {
    shell.upgrade_read && shell.upgrade.as_ref().is_some_and(crate::upgradex::Stage::pending) && shell.chain_set()
}

pub fn upgrade_over(shell: &Shell, beat: &Beat) -> bool {
    !beat.upgrade_auto && shell.upgrade_read && shell.upgrade == Some(crate::upgradex::Stage::Done)
}

pub fn upgrade_step(shell: &Shell, beat: &mut Beat, now: f64) -> Option<Action> {
    use crate::upgradex::{Stage, Walk};
    if !beat.upgrade_auto {
        return None;
    }
    let stage = shell.upgrade.clone().unwrap_or(Stage::Nothing);
    match crate::upgradex::walk(&action::upgrade_seen(shell, stage)) {
        Walk::Stop => {
            beat.upgrade_auto = false;
            None
        }
        Walk::Hold => None,
        Walk::Estimate(n) => Some(Action::EstimateGas { count: n }),
        Walk::Send(n) => Some(Action::SendBatch { count: n }),
        Walk::Upgrade => Some(Action::Upgrade),
        Walk::Audit => {
            if now - beat.upgrade_read_at > UPGRADE_READ_EVERY {
                beat.upgrade_read_at = now;
                Some(Action::Audit)
            } else {
                None
            }
        }
    }
}

pub fn rotation_walks(stage: Option<&crate::rotatex::Stage>) -> bool {
    stage.is_some_and(|s| s.walking())
}

pub fn gas_readable(shell: &Shell) -> bool {
    shell.anchor.is_some() && shell.settings.chain_id().is_some_and(|c| shell.endpoints.iter().any(|e| e.chain == c))
}

pub fn write_gas_again(shell: &Shell, landed: &[Outcome]) -> bool {
    let write = shell.settings.chain_id();
    (landed.iter().any(|o| crate::landing::rereads_gas(o, &shell.tasks)) || paid(landed).iter().any(|c| Some(*c) == write)) && gas_readable(shell)
}

pub fn other_gas_again(shell: &Shell, landed: &[Outcome]) -> bool {
    let write = shell.settings.chain_id();
    let unread = |c: &u64| Some(*c) != write && shell.anchor.is_some_and(|a| shell.chain_gas.of(*c, &a).is_none());
    let owed = landed.iter().any(|o| !o.stale && matches!(&o.result, Ok(Done::ChainsGas { turn, .. }) if shell.chain_gas.owed_since(*turn, write)));
    (paid(landed).iter().any(unread) || owed) && shell.anchor.is_some()
}

fn paid(landed: &[Outcome]) -> Vec<u64> {
    landed.iter().filter_map(|o| o.result.as_ref().ok().and_then(crate::landing::paid_on)).collect()
}

pub fn rotation_again(shell: &Shell, landed: &[Outcome]) -> bool {
    use crate::rotatex::Stage;
    landed.iter().any(|o| matches!(o.result, Ok(Done::Anchored { .. }))) && matches!(action::rotation_stage(shell), Some(Stage::Anchoring { .. } | Stage::Accede { .. } | Stage::Unread { written: true, .. }))
}

pub fn rows_asked(shell: &Shell) -> bool {
    shell.rows_wanted.swap(false, std::sync::atomic::Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bump {
    Go,
    Ask,
    Gone,
}

pub fn bump(shell: &Shell, tx: &str, cap: u64) -> Option<Bump> {
    if shell.tasks.in_flight(Kind::Anchor) {
        return None;
    }
    let offer = shell.stuck.as_ref().filter(|s| s.txs.last().is_some_and(|t| t == tx)).map(|s| s.offer.clone());
    Some(match offer {
        Some(Offer::Resend { fees, .. } | Offer::Unheld { fees, .. }) if fees.max_fee <= cap => Bump::Go,
        Some(Offer::Resend { .. } | Offer::Unheld { .. }) => Bump::Ask,
        _ => Bump::Gone,
    })
}

pub fn resume(shell: &mut Shell, bumping: bool, now: f64) -> Option<f64> {
    if shell.queue.submitted().is_empty() {
        shell.resume_blocked = None;
    } else if bumping {
    } else if now - shell.resumed_at > RESUME_EVERY {
        shell.resumed_at = now;
        if action::held_back(shell, &Action::Resume).is_none() {
            let _ = action::apply(shell, Action::Resume);
        }
    } else {
        return Some((RESUME_EVERY - (now - shell.resumed_at)).max(0.5));
    }
    None
}

pub fn receipts(shell: &Shell) {
    crate::shown::words::set_receipts_stalled(shell.resume_blocked.is_some());
}

pub fn pen(shell: &mut Shell, beat: &mut Beat) -> bool {
    if beat.pen_look && shell.tasks.flying().is_empty() {
        beat.pen_look = false;
        return action::pen_again(shell);
    }
    false
}

pub fn locks_in(shell: &Shell, last_input: f64, now: f64) -> Option<f64> {
    crate::machine::locks_at(&shell.machine, last_input).filter(|_| shell.unlocked()).map(|at| (at - now).max(0.5))
}

pub fn update_due(shell: &mut Shell) -> bool {
    shell.keep_small_line();
    let wall = crate::when::wall_secs();
    let busy = shell.tasks.in_flight(Kind::UpdateCheck) || shell.tasks.in_flight(Kind::UpdateFetch);
    let check_on = shell.machine.update_check;
    let unlocked = shell.unlocked();
    shell.update.due(check_on, unlocked, busy, wall)
}

pub fn update_wake(shell: &Shell) -> Option<f64> {
    if matches!(shell.update.phase, crate::update::Phase::Fetching(_)) {
        Some(0.25)
    } else if shell.update.auto && shell.machine.update_check {
        let left = shell.update.checked_at.map_or(crate::update::EVERY, |at| at.saturating_add(crate::update::EVERY).saturating_sub(crate::when::wall_secs()));
        Some(left.clamp(60, 3_600) as f64)
    } else {
        None
    }
}

pub fn tick(shell: &mut Shell, beat: &mut Beat, now: f64) -> Option<f64> {
    let mut wake: Option<f64> = shell.follow_wake(now);
    if let Some(at) = shell.next_reading_at(beat.last_tick) {
        let due = at - now;
        wake = Some(wake.map_or(due, |w: f64| w.min(due)));
    }
    let wake = wake.map(|d| d.max(0.5));
    if shell.rekeying || shell.swapping {
        return wake;
    }
    if shell.review_due(now, beat.last_tick) {
        action::apply(shell, Action::ReviewVault);
    }
    if shell.take_tail_due() {
        action::apply(shell, Action::CheckTail { every: false });
    }
    let (stale, due, lags) = (shell.audit_stale(), shell.audit_due(now, beat.last_tick), shell.audit_lags(now));
    if !stale && !due && !lags {
        return wake;
    }
    beat.last_tick = now;
    if stale && !due && !lags && action::recount_audit(shell) {
        return wake;
    }
    action::apply(shell, Action::Audit);
    wake
}

pub fn draining(shell: &Shell) -> Option<std::time::Duration> {
    (shell.tasks.polled() || crate::task::rang_lately()).then_some(crate::task::RING_EVERY)
}

#[derive(Default)]
pub struct Turned {
    pub landed: Vec<Outcome>,
    pub send: Option<usize>,
    pub upgrade: bool,
    pub rotation: bool,
    pub locked: bool,
    pub attention: bool,
    pub wake: Option<f64>,
}

pub fn turn(shell: &mut Shell, beat: &mut Beat, open: Open<'_>, last_input: f64, now: f64) -> Turned {
    let _road = crate::reads::Road::begin();
    let mut out = Turned::default();
    let mut wakes: Vec<Option<f64>> = Vec::new();
    beat.told = shell.bound_faults(beat.told);
    out.landed = landed(shell, now);
    out.send = send_asked(shell, open.card.is_none());
    out.upgrade = open.card.is_none() && upgrade_asked(shell);
    if let Some(a) = upgrade_step(shell, beat, now) {
        let writes = a == Action::Upgrade;
        if let (true, Applied::Trouble(_)) = (writes, action::apply(shell, a)) {
            beat.upgrade_auto = false;
        }
    }
    out.rotation = open.card.is_none() && rotation_walks(action::rotation_stage(shell).as_ref());
    if write_gas_again(shell, &out.landed) {
        let _ = action::apply(shell, Action::ReadChain);
    }
    if other_gas_again(shell, &out.landed) {
        let _ = action::apply(shell, Action::ReadChainGas);
    }
    if rotation_again(shell, &out.landed) {
        let _ = action::apply(shell, Action::Rotate { step: action::RotateStep::Look });
    }
    if rows_asked(shell) {
        rows_read(shell);
    }
    wakes.push(resume(shell, beat.bumping, now));
    receipts(shell);
    if pen(shell, beat) {
        rows_read(shell);
    }
    out.locked = shell.idle_tick(last_input, now);
    wakes.push(locks_in(shell, last_input, now));
    out.attention = std::mem::take(&mut shell.attention);
    wakes.push(tick(shell, beat, now));
    wakes.push(draining(shell).map(|d| d.as_secs_f64()));
    out.wake = wakes.into_iter().flatten().reduce(f64::min);
    out
}

pub fn rows_askable(shell: &Shell) -> bool {
    !shell.rows_current() && shell.home.is_some() && !shell.tasks.attempted(Kind::Ledger)
}

fn rows_read(shell: &mut Shell) {
    if rows_askable(shell) {
        let _ = action::apply(shell, Action::ReadLedger);
    }
}

pub fn grants_askable(shell: &Shell) -> bool {
    !shell.grants_current() && shell.home.is_some() && !shell.tasks.attempted(Kind::Grants)
}

pub fn held_askable(shell: &Shell) -> bool {
    shell.held.is_none() && shell.home.is_some() && !shell.tasks.attempted(Kind::Held)
}

pub fn face_unread(shell: &Shell) -> bool {
    matches!(shell.persona, crate::facex::State::Unread) && !shell.tasks.in_flight(Kind::Persona) && !shell.tasks.in_flight(Kind::FaceBooks)
}

pub fn bridges(shell: &Shell) -> crate::bridge::Reread {
    let Some(home) = shell.home.as_ref() else { return crate::bridge::Reread::No };
    let chains: Vec<u64> = shell.settings.chains.iter().map(|c| c.chain_id).collect();
    crate::bridge::reread(shell.bridge.as_ref(), home.root(), &chains, shell.tasks.in_flight(Kind::BridgeRead), crate::when::wall_secs())
}

pub fn due(shell: &mut Shell, page: &str) -> Vec<Action> {
    let author = shell.settings.role == crate::roles::Role::Author;
    let (mut rows, mut grants, mut held, mut face, mut measure, mut bridge) = (false, false, false, false, false, false);
    match page {
        "home" if author => (rows, grants) = (true, true),
        "home" | "held" => held = true,
        "alerts" | "works" | "ledger" | "grants" => (rows, grants) = (true, true),
        "kit" => rows = true,
        "persona" => (rows, face) = (true, true),
        "wizard" => measure = true,
        "settings" => (measure, bridge) = (true, true),
        _ => {}
    }
    let mut out = Vec::new();
    if rows && rows_askable(shell) {
        out.push(Action::ReadLedger);
    }
    if grants && grants_askable(shell) {
        out.push(Action::ReadGrants);
    }
    if held && held_askable(shell) {
        out.push(Action::ListHeld);
    }
    if face && face_unread(shell) {
        out.extend([Action::FaceReread, Action::FaceBooks]);
    }
    if measure && shell.take_measure_due() {
        out.push(Action::Measure);
    }
    if bridge && matches!(bridges(shell), crate::bridge::Reread::Now) {
        out.push(Action::ReadBridges { scan: false, find: None });
    }
    out
}
