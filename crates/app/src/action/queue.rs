use super::*;

pub(super) fn batch(shell: &Shell, count: usize) -> Result<Batch, crate::fault::Fault> {
    if count == 0 {
        return Err(crate::fault::Fault::known(
            crate::fault::Known::QueueEmpty,
            crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail029).to_string()),
        ));
    }
    let Some((chain, ids)) = shell.next_lane_here(count) else {
        return Err(crate::fault::Fault::known(
            crate::fault::Known::QueueEmpty,
            crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail030).to_string()),
        ));
    };
    batch_on(shell, chain, ids)
}

fn batch_on(shell: &Shell, chain: u64, ids: Vec<String>) -> Result<Batch, crate::fault::Fault> {
    let hashes = crate::queue::Queue::hashes(&ids)?;
    shell.settings.chain_id().ok_or_else(|| {
        crate::fault::Fault::known(crate::fault::Known::NoChainId, String::new())
    })?;
    let registry = registry_on(shell, chain)?;
    let urls: Vec<crate::chainx::NodeAddr> = shell.endpoints.iter().filter(|e| e.chain == chain).map(|e| e.url.clone()).collect();
    if urls.is_empty() {
        return Err(crate::fault::Fault::known(
            crate::fault::Known::NoEndpoint,
            crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail031, &[&(chain).to_string()])),
        ));
    }
    let carried = carried_here(shell, &ids, chain);
    if let (Some(_), crate::facex::State::Read(b)) = (&carried, &shell.persona) {
        if let Err(barred) = zikaron_glue::facegate::sealed(&b.table) {
            return Err(super::face::barred(barred));
        }
    }
    Ok(Batch { ids, hashes, chain, registry: registry.0, sites: shell.settings.sites(chain), urls, backoff: shell.send_backoff.clone(), basis: shell.lanes(), carried })
}

pub(super) fn carried_here(shell: &Shell, ids: &[String], chain: u64) -> Option<Vec<u8>> {
    let root = shell.home.as_ref()?.root().to_path_buf();
    carried_from(&root, &carry_of(shell, ids, chain), ids, chain)
}

pub(super) enum Carry {
    Nothing,
    Face(String),
    Unplaced,
}

pub(super) fn carry_of(shell: &Shell, ids: &[String], chain: u64) -> Carry {
    let [id] = ids else { return Carry::Nothing };
    match shell.carried_on(id) {
        Some(Some(c)) if c == chain => Carry::Face(id.to_ascii_lowercase()),
        Some(_) => Carry::Nothing,
        None => Carry::Unplaced,
    }
}

pub(super) fn carried_from(root: &std::path::Path, carry: &Carry, ids: &[String], chain: u64) -> Option<Vec<u8>> {
    let pile = || crate::home::Home::open(root).ok().and_then(|h| h.ledger().ok()).and_then(|l| l.pile().ok()).map(|p| p.items);
    match carry {
        Carry::Nothing => None,
        Carry::Face(id) => pile()?.into_iter().find(|b| zikaron::hexfmt::encode(&zikaron::cryptox::sha256(b)) == *id),
        Carry::Unplaced => zikaron_send::batch::carried_of(&pile()?, ids, chain),
    }
}

pub(super) struct GasAsk {
    count: usize,
    ask: zikaron_send::batch::GasAsk,
    lane: (u64, Vec<String>),
}

pub(super) fn gas_ask(shell: &Shell, count: usize) -> Result<GasAsk, crate::fault::Fault> {
    let b = batch(shell, count)?;
    let who = shell.anchor.ok_or_else(|| {
        crate::fault::Fault::known(
            crate::fault::Known::KeychainMissing,
            crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail032).to_string()),
        )
    })?;
    let data = b.calldata();
    let call = zikaron_anchor::send::estimate_call(&who.0, &b.registry, &data);
    let eps: Vec<crate::chainx::Endpoint> = shell
        .endpoints
        .iter()
        .filter(|e| e.chain == b.chain)
        .cloned()
        .collect();
    Ok(GasAsk { count, lane: (b.chain, b.ids.clone()), ask: zikaron_send::batch::GasAsk { chain: b.chain, call, data, eps } })
}

pub(super) fn estimate_on(a: GasAsk) -> Result<crate::task::Done, crate::fault::Fault> {
    crate::chainx::speak();
    let e = zikaron_send::batch::estimate(&a.ask)?;
    let fees_left = e.fees_left.iter().map(crate::chainx::said_of).collect();
    Ok(crate::task::Done::Gas { count: a.count, gas: e.gas, calldata: e.calldata, fees: e.fees, fees_left, head_time: e.head_time, lane: a.lane })
}

pub(super) fn gas_shown(shell: &Shell, count: usize) -> Result<u64, crate::fault::Fault> {
    match shell.gas {
        Some((n, g)) if n == count => Ok(g),
        _ => Err(crate::fault::Fault::known(
            crate::fault::Known::GasNotShown,
            crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail035, &[&(count).to_string()])),
        )),
    }
}

pub(super) fn send_batch(shell: &mut Shell, count: usize) -> Result<Spawned, crate::fault::Fault> {
    let gas = Some(gas_shown(shell, count)?);
    shell.may_send_entries()?;
    let b = match shell.gas_lane.clone() {
        Some((chain, ids)) if ids.len() == count && ids.iter().all(|id| shell.queue.step_on(id, chain).is_some_and(|s| !s.in_flight())) => batch_on(shell, chain, ids)?,
        _ => batch(shell, count)?,
    };
    let secret = signing_key(shell, crate::sign::Use::Anchor)?;
    let root = shell
        .home
        .as_ref()
        .map(|h| h.root().to_path_buf())
        .ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let fees = shell.fees.unwrap_or_else(zikaron_anchor::send::Fees::fallback);
    let ask = crate::exitgate::ask_of(shell)?;
    Ok(shell.tasks.spawn(Kind::Anchor, move || anchor_batch(b, secret, root, gas, fees, ask)))
}

pub fn resume(shell: &mut Shell) -> Result<(), crate::fault::Fault> {
    use crate::fault::{Fault, Known};
    shell.resume_blocked = None;
    if shell.tasks.in_flight(Kind::Anchor) {
        return Err(Fault::known(Known::InFlight, Kind::Anchor.as_str().to_string()));
    }
    unsendable(shell)?;
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf()).ok_or_else(|| Fault::known(Known::NoHome, String::new()))?;
    let (txs, chain, ids) = zikaron_send::batch::out_first(&shell.queue).ok_or_else(|| Fault::known(Known::NothingOut, root.display().to_string()))?;
    let urls = receipt_urls(shell, chain, None);
    if urls.is_empty() {
        shell.resume_blocked = Some(chain);
        return Err(Fault::known(Known::NoEndpoint, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail031, &[&chain.to_string()]))));
    }
    let wait = shell.anchor_wait;
    let backoff = shell.receipt_backoff.clone();
    let (sender, nonce) = (sender_of(shell, chain), batch_nonce(shell, &ids, chain));
    let hand = shell.lock.as_ref().map(crate::lock::Lock::hand);
    let carry = carry_of(shell, &ids, chain);
    match shell.tasks.spawn_turnless(Kind::Anchor, move || {
        let carried = carried_from(&root, &carry, &ids, chain);
        confirm_batch(hand, root, urls, chain, txs, ids, None, wait, &backoff, sender, nonce, carried)
    }) {
        Spawned::Started => Ok(()),
        Spawned::InFlight => Err(Fault::known(Known::InFlight, Kind::Anchor.as_str().to_string())),
    }
}

fn unsendable(shell: &Shell) -> Result<(), crate::fault::Fault> {
    use crate::fault::{Fault, Known};
    if shell.may_send() {
        return Ok(());
    }
    if shell.broken() {
        return Err(Fault::known(Known::Broken, shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default()));
    }
    match shell.lock.as_ref() {
        Some(l) => Err(Fault::known(Known::ReadOnly, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail006, &[&l.holder().to_string()])))),
        None => Err(Fault::known(Known::NoHome, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail005).to_string()))),
    }
}

fn registry_on(shell: &Shell, chain: u64) -> Result<crate::key::Address, crate::fault::Fault> {
    shell.basis_chains().into_iter().find(|(c, _, _)| *c == chain).map(|(_, r, _)| r).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoRegistry, String::new()))
}

fn sender_of(shell: &Shell, chain: u64) -> Option<zikaron_send::batch::Sender> {
    Some(zikaron_send::batch::Sender { from: shell.anchor?.0, registry: registry_on(shell, chain).ok()?.0 })
}

fn batch_nonce(shell: &Shell, ids: &[String], chain: u64) -> Option<u64> {
    ids.first().and_then(|id| shell.queue.step_on(id, chain)).and_then(crate::queue::Step::nonce)
}

pub(super) fn catch_up(shell: &mut Shell) -> Applied {
    let audit = shell.audit_stale() && matches!(start_audit(shell), Ok(Spawned::Started));
    let review = shell.home.is_some()
        && !shell.endpoints.is_empty()
        && shell.settings.chain_id().is_some()
        && shell.settings.registry().is_some()
        && matches!(review(shell), Ok(Spawned::Started));
    let resume = resume(shell).is_ok();
    Applied::CaughtUp { audit, review, resume }
}

pub fn audit_after_send(shell: &mut Shell, landed: &Done) {
    if let Done::Anchored { tx, chain, state, sent, kept, .. } = landed {
        if let Some((1, block)) = receipt_of(state) {
            if super::audit::merge_sent(shell, *chain, tx, block, *sent, kept.as_ref()) {
                return;
            }
        }
    }
    if let Err(f) = start_audit(shell) {
        shell.faults.push(f);
    }
}

pub fn wait_submitted(shell: &mut Shell, tx: String, chain: u64, url: crate::chainx::NodeAddr, ids: Vec<String>, gas: Option<u64>) {
    let Some(root) = shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return };
    let urls = receipt_urls(shell, chain, Some(&url));
    let wait = shell.anchor_wait;
    let backoff = shell.receipt_backoff.clone();
    let txs = ids.first().and_then(|id| shell.queue.step_on(id, chain)).and_then(|s| s.awaited()).map(|(t, _)| t).unwrap_or_else(|| vec![tx]);
    let (sender, nonce) = (sender_of(shell, chain), batch_nonce(shell, &ids, chain));
    let hand = shell.lock.as_ref().map(crate::lock::Lock::hand);
    let carry = carry_of(shell, &ids, chain);
    let _ = shell.tasks.spawn_turnless(Kind::Anchor, move || {
        let carried = carried_from(&root, &carry, &ids, chain);
        confirm_batch(hand, root, urls, chain, txs, ids, gas, wait, &backoff, sender, nonce, carried)
    });
}

pub(super) fn receipt_urls(shell: &Shell, chain: u64, taken: Option<&crate::chainx::NodeAddr>) -> Vec<crate::chainx::NodeAddr> {
    let mut out: Vec<crate::chainx::NodeAddr> = taken.cloned().into_iter().collect();
    for e in shell.endpoints.iter().filter(|e| e.chain == chain) {
        if !out.iter().any(|u| *u == e.url) {
            out.push(e.url.clone());
        }
    }
    out
}

pub fn funds_check(need: u128, have: u128) -> Result<(), crate::fault::Fault> {
    Ok(zikaron_send::batch::funds_check(need, have)?)
}

pub fn receipt_state(status: u64, block: u64) -> String {
    format!("status {status} · block {block}")
}

pub fn receipt_of(state: &str) -> Option<(u64, u64)> {
    let (status, block) = state.strip_prefix("status ")?.split_once(" · block ")?;
    Some((status.parse().ok()?, block.parse().ok()?))
}

fn unheard_state(said: &str) -> String {
    format!("unreachable: {said}")
}

pub fn receipt_unheard(state: &str) -> bool {
    state.starts_with(&unheard_state(""))
}

pub fn receipt_failed(state: &str) -> bool {
    state
        .strip_prefix("status ")
        .and_then(|x| x.split_whitespace().next())
        .map(|x| x != "1")
        .unwrap_or(false)
}

pub fn funds_tail(need: u128, have: u128) -> String {
    format!("need={need} have={have}")
}

pub fn funds_tail_of(need: u128, have: u128, key: &crate::key::Address) -> String {
    format!("{} {}", funds_tail(need, have), funds_key_word(key))
}

pub fn funds_key_word(key: &crate::key::Address) -> String {
    format!("key={}", key.hex())
}

pub fn funds_key(tail: &str) -> Option<crate::key::Address> {
    tail.split_whitespace().find_map(|x| x.strip_prefix("key=")).and_then(crate::key::Address::parse)
}

pub fn funds_of(tail: &str) -> Option<(u128, u128)> {
    let need = tail.split_whitespace().find_map(|x| x.strip_prefix("need="))?.parse().ok()?;
    let have = tail.split_whitespace().find_map(|x| x.strip_prefix("have="))?.parse().ok()?;
    Some((need, have))
}

pub(super) fn anchor_batch(
    b: Batch,
    secret: crate::key::Secret,
    root: std::path::PathBuf,
    gas: Option<u64>,
    fees: zikaron_anchor::send::Fees,
    ask: crate::exitgate::Ask,
) -> Result<Done, crate::fault::Fault> {
    let desk = crate::sendx::Desk::open(&root)?;
    let chain = b.chain;
    let mut gone: Vec<String> = Vec::new();
    let mut b = b;
    loop {
        let tried = b.clone();
        let f = match zikaron_send::batch::anchor(&desk, b, &secret, gas, fees, ask.clone()) {
            Ok(s) => return Ok(submitted(s, gone)),
            Err(f) => f,
        };
        let on = zikaron_cli::sealedsend::leaving(&zikaron_send::keep::read(&desk)?, f.held_by_all(), chain);
        b = without(tried, &on);
        if on.is_empty() || b.ids.is_empty() {
            return Err(f.once_gone(gone));
        }
        zikaron_send::keep::follow(&desk, &on, &[], &[], crate::when::wall_secs())?;
        gone.extend(on.into_iter().map(|(id, _)| id));
    }
}

fn without(b: Batch, on: &[(String, u64)]) -> Batch {
    let (ids, hashes) = b.ids.iter().cloned().zip(b.hashes.iter().copied()).filter(|(id, _)| !on.iter().any(|(x, _)| x == id)).unzip();
    Batch { ids, hashes, ..b }
}

fn submitted(s: zikaron_send::batch::Sent, held: Vec<String>) -> Done {
    Done::Submitted { tx: s.tx, chain: s.chain, url: s.url, ids: s.ids, gas: s.gas, queue: s.queue, held }
}

pub(super) fn bump_batch(shell: &mut Shell, tx: &str, cap: u64) -> Result<Spawned, crate::fault::Fault> {
    shell.may_send_entries()?;
    let Some(stuck) = shell.stuck.clone().filter(|s| s.txs.last().map(String::as_str) == Some(tx)) else { return bump_after_wait(shell, tx, cap) };
    let fees = resend_fees(&stuck, tx, cap)?;
    let ids: Vec<String> = shell.queue.items.iter().filter(|q| q.step.awaited().is_some_and(|(t, c)| t == stuck.txs && c == stuck.chain)).map(|q| q.id.clone()).collect();
    if ids.is_empty() {
        return Err(crate::fault::Fault::known(crate::fault::Known::QueueEmpty, tx.to_string()));
    }
    let registry = registry_on(shell, stuck.chain)?;
    let urls = receipt_urls(shell, stuck.chain, None);
    if urls.is_empty() {
        return Err(crate::fault::Fault::known(crate::fault::Known::NoEndpoint, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail031, &[&stuck.chain.to_string()]))));
    }
    let b = Batch { hashes: crate::queue::Queue::hashes(&ids)?, ids, chain: stuck.chain, registry: registry.0, sites: shell.settings.sites(stuck.chain), urls, backoff: shell.send_backoff.clone(), basis: shell.lanes(), carried: None };
    let secret = signing_key(shell, crate::sign::Use::Anchor)?;
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf()).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let ask = crate::exitgate::ask_of(shell)?;
    Ok(shell.tasks.spawn(Kind::Anchor, move || resend_batch(b, stuck, fees, secret, root, ask)))
}

pub fn resend_fees(stuck: &crate::task::Stuck, tx: &str, cap: u64) -> Result<zikaron_anchor::send::Fees, crate::fault::Fault> {
    use crate::fault::{Fault, Known};
    use crate::task::Offer;
    if stuck.txs.last().map(String::as_str) != Some(tx) {
        return Err(Fault::known(Known::TxNotOut, format!("{tx} · out {}", stuck.txs.last().map(String::as_str).unwrap_or_default())));
    }
    match stuck.offer {
        Offer::Resend { fees, .. } | Offer::Unheld { fees, .. } if fees.max_fee <= cap => Ok(fees),
        Offer::Resend { fees, .. } | Offer::Unheld { fees, .. } => Err(Fault::known(Known::CapBelow, format!("{tx} · {} wei per gas above the cap {cap}", fees.max_fee))),
        Offer::NotAbove { base_now } => Err(Fault::known(Known::PriceNotAbove, format!("{tx} · base fee {base_now} wei per gas within its cap {}", stuck.sent.max_fee))),
        Offer::PriceUnread => Err(Fault::known(Known::PriceUnread, tx.to_string()).no_answer()),
        Offer::Spent => Err(Fault::known(Known::ResendsSpent, format!("{tx} · resent {} times", crate::queue::RESENDS_MAX))),
    }
}

fn bump_after_wait(shell: &mut Shell, tx: &str, cap: u64) -> Result<Spawned, crate::fault::Fault> {
    use crate::fault::{Fault, Known};
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf()).ok_or_else(|| Fault::known(Known::NoHome, String::new()))?;
    let (txs, chain, ids) = zikaron_send::batch::out_first(&shell.queue).ok_or_else(|| Fault::known(Known::NothingOut, root.display().to_string()))?;
    if txs.last().map(String::as_str) != Some(tx) {
        return Err(Fault::known(Known::TxNotOut, format!("{tx} · out {}", txs.last().map(String::as_str).unwrap_or_default())));
    }
    let urls = receipt_urls(shell, chain, None);
    if urls.is_empty() {
        return Err(Fault::known(Known::NoEndpoint, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail031, &[&chain.to_string()]))));
    }
    let registry = registry_on(shell, chain)?;
    let b = Batch { hashes: crate::queue::Queue::hashes(&ids)?, ids: ids.clone(), chain, registry: registry.0, sites: shell.settings.sites(chain), urls: urls.clone(), backoff: shell.send_backoff.clone(), basis: shell.lanes(), carried: None };
    let secret = signing_key(shell, crate::sign::Use::Anchor)?;
    let ask = crate::exitgate::ask_of(shell)?;
    let wait = shell.anchor_wait;
    let backoff = shell.receipt_backoff.clone();
    let (sender, nonce) = (sender_of(shell, chain), batch_nonce(shell, &ids, chain));
    let hand = shell.lock.as_ref().map(crate::lock::Lock::hand);
    let carry = carry_of(shell, &ids, chain);
    let tx = tx.to_string();
    Ok(shell.tasks.spawn(Kind::Anchor, move || {
        let carried = carried_from(&root, &carry, &ids, chain);
        let l = settled_wait(hand, &root, urls, chain, txs, ids.clone(), None, wait, &backoff, sender, nonce, carried)?;
        let Some(stuck) = l.stuck.clone().filter(|_| !l.confirmed && !l.voided) else { return Ok(with_whole(anchored(l), &root)) };
        match resend_fees(&stuck, &tx, cap) {
            Ok(fees) if zikaron_send::batch::out_on(&zikaron_send::keep::read(&crate::sendx::Desk::open(&root)?)?, &ids, chain).map(|(t, _, _)| t).as_ref() == Some(&stuck.txs) => resend_batch(b, stuck, fees, secret, root, ask),
            Ok(_) => Ok(with_whole(anchored(l), &root)),
            Err(f) => {
                let mut d = with_whole(anchored(l), &root);
                if let Done::Anchored { unbumped, .. } = &mut d {
                    *unbumped = Some(f);
                }
                Ok(d)
            }
        }
    }))
}

fn with_whole(mut d: Done, root: &std::path::Path) -> Done {
    if let Done::Anchored { whole, .. } = &mut d {
        use crate::queue::Kept as _;
        let at = crate::reads::ticket(crate::reads::Copies::Queue);
        *whole = Some((crate::queue::Queue::read(&crate::home::Home::bare(root.to_path_buf())), at));
    }
    d
}

fn resend_batch(b: Batch, stuck: crate::task::Stuck, fees: zikaron_anchor::send::Fees, secret: crate::key::Secret, root: std::path::PathBuf, ask: crate::exitgate::Ask) -> Result<Done, crate::fault::Fault> {
    let desk = crate::sendx::Desk::open(&root)?;
    zikaron_send::batch::resend(&desk, b, stuck, fees, &secret, ask).map(|s| submitted(s, Vec::new()))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn confirm_batch(
    hand: Option<crate::lock::Hand>,
    root: std::path::PathBuf,
    urls: Vec<crate::chainx::NodeAddr>,
    chain: u64,
    txs: Vec<String>,
    ids: Vec<String>,
    gas: Option<u64>,
    wait: std::time::Duration,
    backoff: &[std::time::Duration],
    sender: Option<zikaron_send::batch::Sender>,
    nonce: Option<u64>,
    carried: Option<Vec<u8>>,
) -> Result<Done, crate::fault::Fault> {
    Ok(with_whole(anchored(settled_wait(hand, &root, urls, chain, txs, ids, gas, wait, backoff, sender, nonce, carried)?), &root))
}

#[allow(clippy::too_many_arguments)]
fn settled_wait(
    hand: Option<crate::lock::Hand>,
    root: &std::path::Path,
    urls: Vec<crate::chainx::NodeAddr>,
    chain: u64,
    txs: Vec<String>,
    ids: Vec<String>,
    gas: Option<u64>,
    wait: std::time::Duration,
    backoff: &[std::time::Duration],
    sender: Option<zikaron_send::batch::Sender>,
    nonce: Option<u64>,
    carried: Option<Vec<u8>>,
) -> Result<zikaron_send::batch::Landed, crate::fault::Fault> {
    let desk = crate::sendx::Desk::open(root)?;
    let out = |f: crate::fault::Fault| f.sent_out(txs.last().cloned().unwrap_or_default());
    let mut heard = zikaron_send::batch::wait(urls, chain, txs.clone(), ids, gas, wait, backoff, sender, nonce, carried.as_deref()).map_err(|t| out(t.into()))?;
    zikaron_send::batch::landed_facts(&desk, &mut heard);
    crate::lock::settling(hand.as_ref(), root, || zikaron_send::batch::settle(&desk, heard)).map_err(out)?.map_err(out)
}

fn anchored(l: zikaron_send::batch::Landed) -> Done {
    Done::Anchored {
        tx: l.tx,
        chain: l.chain,
        confirmed: l.confirmed,
        state: state_of(&l.receipt),
        sent: l.sent,
        dropped: l.dropped,
        queue: l.queue,
        gas: l.gas,
        calldata: l.calldata,
        stuck: l.stuck,
        voided: l.voided,
        waited: l.waited,
        kept: l.kept,
        whole: None,
        unbumped: None,
    }
}

pub fn await_out(shell: &mut Shell) -> Result<Spawned, crate::fault::Fault> {
    if let Some(s) = shell.unfetched.as_ref() {
        return Err(crate::restorex::fault(s));
    }
    let Some((txs, chain, ids)) = zikaron_send::batch::out_first(&shell.queue) else {
        return Err(crate::fault::Fault::known(crate::fault::Known::QueueEmpty, String::new()));
    };
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf()).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let urls = receipt_urls(shell, chain, None);
    if urls.is_empty() {
        return Err(crate::fault::Fault::known(crate::fault::Known::NoEndpoint, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail031, &[&chain.to_string()]))));
    }
    let switch = shell.machine.cli_anchor;
    let again = match switch {
        zikaron_seal::machine::CliAnchor::Send => {
            let registry = registry_on(shell, chain)?;
            let b = Batch { hashes: crate::queue::Queue::hashes(&ids)?, ids: ids.clone(), chain, registry: registry.0, sites: shell.settings.sites(chain), urls: urls.clone(), backoff: shell.send_backoff.clone(), basis: shell.lanes(), carried: None };
            Some((b, signing_key(shell, crate::sign::Use::Anchor)?, crate::exitgate::ask_of(shell)?))
        }
        _ => None,
    };
    let wait = shell.anchor_wait;
    let backoff = shell.receipt_backoff.clone();
    let (sender, nonce) = (sender_of(shell, chain), batch_nonce(shell, &ids, chain));
    let hand = shell.lock.as_ref().map(crate::lock::Lock::hand);
    let carry = carry_of(shell, &ids, chain);
    Ok(shell.tasks.spawn_turnless(Kind::Anchor, move || {
        let carried = carried_from(&root, &carry, &ids, chain);
        let l = settled_wait(hand, &root, urls, chain, txs, ids.clone(), None, wait, &backoff, sender, nonce, carried)?;
        match (zikaron_send::batch::again_at(&l, switch), again) {
            (Some((stuck, fees)), Some((b, secret, ask))) if zikaron_send::batch::out_on(&zikaron_send::keep::read(&crate::sendx::Desk::open(&root)?)?, &ids, chain).map(|(t, _, _)| t).as_ref() == Some(&stuck.txs) => {
                let desk = crate::sendx::Desk::open(&root)?;
                zikaron_send::batch::again(&desk, b, stuck, fees, &secret, ask).map(|s| submitted(s, Vec::new()))
            }
            _ => Ok(anchored(l)),
        }
    }))
}

fn state_of(r: &zikaron_send::batch::Receipt) -> String {
    use zikaron_send::batch::Receipt;
    match r {
        Receipt::Included { status, block } => receipt_state(*status, *block),
        Receipt::NotYet => "not yet in a block".to_string(),
        Receipt::Unheard(said) => unheard_state(said),
        Receipt::Split { has, not_yet } => format!("receipt at {} only; not yet at {}", has.join(" "), not_yet.join(" ")),
        Receipt::Void => "void: held by no node, its nonce used by another transaction".to_string(),
        Receipt::Unused => "held by no node; its nonce unused".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::resend_fees;
    use crate::fault::Known;
    use crate::task::{Offer, Stuck};
    use zikaron_anchor::send::Fees;

    fn stuck(offer: Offer) -> Stuck {
        let sent = Fees { max_fee: 2_000_000_000, priority: 100_000_000, gas_limit: 60_000, from_chain: true, data: 0 };
        Stuck { txs: vec![format!("0x{}", "01".repeat(32))], chain: 31337, from: [0x11; 20], nonce: 5, to: [0x22; 20], input: Vec::new(), sent, offer, left: Vec::new(), unpriced: None, need: None, replay: None }
    }

    #[test]
    fn a_resend_is_taken_only_within_the_cap_given_and_every_other_form_is_refused_by_its_name() {
        let tx = format!("0x{}", "01".repeat(32));
        let raised = Fees { max_fee: 3_000_000_000, priority: 110_000_000, gas_limit: 60_000, from_chain: true, data: 0 };
        let code = |o: Offer, tx: &str, cap: u64| resend_fees(&stuck(o), tx, cap).err().and_then(|f| f.which());
        assert_eq!(resend_fees(&stuck(Offer::Resend { fees: raised, base_now: 2_500_000_000 }), &tx, 3_000_000_000).ok(), Some(raised), "at the cap");
        assert_eq!(resend_fees(&stuck(Offer::Unheld { fees: raised, base_now: 1 }), &tx, u64::MAX).ok(), Some(raised));
        assert_eq!(code(Offer::Resend { fees: raised, base_now: 2_500_000_000 }, &tx, 2_999_999_999), Some(Known::CapBelow), "one below");
        assert_eq!(code(Offer::Unheld { fees: raised, base_now: 1 }, &tx, 0), Some(Known::CapBelow));
        assert_eq!(code(Offer::NotAbove { base_now: 1_000_000_000 }, &tx, u64::MAX), Some(Known::PriceNotAbove));
        assert_eq!(code(Offer::PriceUnread, &tx, u64::MAX), Some(Known::PriceUnread));
        assert_eq!(code(Offer::Spent, &tx, u64::MAX), Some(Known::ResendsSpent));
        assert_eq!(code(Offer::Resend { fees: raised, base_now: 2_500_000_000 }, &format!("0x{}", "02".repeat(32)), u64::MAX), Some(Known::TxNotOut), "another transaction than the one out");
        assert!(resend_fees(&stuck(Offer::PriceUnread), &tx, u64::MAX).err().is_some_and(|f| f.unanswered()), "an unread price is the node's silence");
        assert!(resend_fees(&stuck(Offer::Spent), &tx, u64::MAX).err().is_some_and(|f| !f.unanswered()));
    }
}
