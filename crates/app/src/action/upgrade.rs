use super::*;

pub fn upgrade_now(shell: &Shell) -> Result<crate::upgradex::Stage, crate::fault::Fault> {
    let home = shell.home.as_ref().ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let items = home.ledger()?.pile()?.items;
    let fragment = shell.audit.as_ref().map(|a| &a.fragment);
    let me = shell.anchor.map(|a| a.hex());
    Ok(crate::upgradex::stage(&items, fragment, me.as_deref(), &shell.queue))
}

pub(super) fn upgrade(shell: &mut Shell) -> Result<(crate::upgradex::Stage, Enqueued), crate::fault::Fault> {
    use crate::upgradex::Stage;
    shell.may_write_entries()?;
    let home = shell.home.as_ref().ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let items = home.ledger()?.pile()?.items;
    let fragment = shell.audit.as_ref().map(|a| a.fragment.clone());
    let me = shell.anchor.map(|a| a.hex());
    let stage = upgrade_now(shell)?;
    let held = Enqueued { queued: shell.queue.len(), next: Next::Held };
    let queue = |shell: &mut Shell, ids: &[String]| -> Enqueued {
        let mut n = Enqueued { queued: shell.queue.len(), next: Next::Held };
        for id in ids {
            let (landed, e) = enqueue(shell, id);
            if landed {
                n = Enqueued { queued: e.queued, next: Next::Send };
            }
        }
        n
    };
    let Some(me) = me else { return Ok((stage, held)) };
    match &stage {
        Stage::Nothing | Stage::Unread | Stage::Done => Ok((stage, held)),
        Stage::Handed => Err(crate::fault::Fault::known(crate::fault::Known::UpgradeHanded, me)),
        Stage::Anchor { .. } => {
            let owed = crate::upgradex::owed(&items, fragment.as_ref(), &me, &shell.queue);
            let n = queue(shell, &owed);
            Ok((stage, n))
        }
        Stage::Closing { id } | Stage::Continuing { id } => {
            let id = id.clone();
            let n = queue(shell, &[id]);
            Ok((stage, n))
        }
        Stage::Close | Stage::Genesis => {
            let empty = zikaron_glue::book::empty_fragment();
            let read = zikaron_glue::book::read(&items, fragment.as_ref().unwrap_or(&empty)).map_err(|u| crate::fault::Fault::known(crate::fault::Known::Ledger, format!("{u:?}")))?;
            let secret = signing_key(shell, crate::sign::Use::Sign(crate::sign::Face::Entry))?;
            let next = match zikaron_glue::book::next_move(&read, &me, now_secs(), None) {
                Ok(m) => m,
                Err(zikaron_glue::book::NoMove::Moved) => return Ok((stage, held)),
                Err(zikaron_glue::book::NoMove::TipAbsent) => return Err(crate::fault::Fault::known(crate::fault::Known::NoGenesis, String::new())),
                Err(zikaron_glue::book::NoMove::TipForked) => return Err(crate::fault::Fault::known(crate::fault::Known::Ledger, "TIP_FORKED".to_string())),
            };
            let sealed = match next {
                zikaron_glue::book::Move::Close { seq, prev, body } => crate::entryx::seal_under(zikaron_glue::book::Law::One, &secret, zikaron_glue::book::Kind::Succession.as_str(), seq, Some(&prev), body)?,
                zikaron_glue::book::Move::Genesis { body, .. } => crate::entryx::seal_under(zikaron_glue::book::Law::Two, &secret, zikaron_glue::book::Kind::Genesis.as_str(), 0, None, body)?,
            };
            let id = land_sealed(shell, sealed)?;
            let n = queue(shell, &[id]);
            Ok((stage, n))
        }
    }
}

pub(super) fn upgrade_cost(shell: &mut Shell) -> Result<Spawned, crate::fault::Fault> {
    let stage = upgrade_now(shell)?;
    if stage == crate::upgradex::Stage::Unread {
        return Err(crate::fault::Fault::known(crate::fault::Known::NotAudited, String::new()));
    }
    let from = shell.anchor.ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::KeychainMissing, String::new()))?;
    let basis = shell.basis_chains();
    let writing = shell.settings.chain_id().or_else(|| basis.first().map(|(c, _, _)| *c)).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoChainId, String::new()))?;
    let chains: Vec<u64> = basis.iter().map(|(c, _, _)| *c).collect();
    let sends = crate::upgradex::sends_from(&stage, &chains, writing, crate::upgradex::leg(&stage, &shell.queue));
    let mut asks = Vec::with_capacity(sends.len());
    for (hashes, chain) in sends {
        let registry = basis.iter().find(|(c, _, _)| *c == chain).map(|(_, r, _)| *r).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoRegistry, chain.to_string()))?;
        let eps: Vec<crate::chainx::Endpoint> = shell.endpoints.iter().filter(|e| e.chain == chain).cloned().collect();
        asks.push((hashes, chain, registry, eps));
    }
    Ok(super::rotate::spawn_rotate(shell, move || {
        crate::chainx::speak();
        let (mut txs, mut wei) = (0usize, 0u128);
        for (hashes, chain, registry, eps) in asks {
            let data = zikaron_anchor::send::registry_calldata(&vec![[0u8; 32]; hashes.max(1)]);
            let call = zikaron_anchor::send::estimate_call(&from.0, &registry.0, &data);
            let e = zikaron_send::batch::estimate(&zikaron_send::batch::GasAsk { chain, call, data, eps })?;
            txs += 1;
            wei = wei.saturating_add(e.fees.at_gas(e.gas));
        }
        Ok(Done::UpgradeCost { stage, txs, wei })
    }))
}

pub enum UpTurn {
    Act(Action),
    Wait(crate::task::Kind),
    Answer(Applied),
}

#[derive(Default)]
pub struct Walked {
    pub audited: Option<crate::upgradex::Stage>,
    pub reread: usize,
    pub turns: usize,
}

pub const WALK_TURNS: usize = 64;

pub fn upgrade_seen(shell: &Shell, stage: crate::upgradex::Stage) -> crate::upgradex::Seen {
    use crate::task::Kind;
    let sendable = shell.sendable_now();
    let queued = match &stage {
        crate::upgradex::Stage::Closing { id } | crate::upgradex::Stage::Continuing { id } => shell.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(id)),
        _ => false,
    };
    crate::upgradex::Seen {
        busy: [Kind::Anchor, Kind::Audit, Kind::Ledger, Kind::Gas].iter().any(|k| shell.tasks.in_flight(*k)),
        failed: crate::upgradex::WALKED.iter().any(|k| shell.failed.get(k).is_some_and(|f| f.which() != Some(crate::fault::Known::TooEarly))),
        out: matches!(shell.send_now(), crate::shell::SendNow::Reading | crate::shell::SendNow::Out),
        priced: shell.gas.map(|(c, _)| c) == Some(sendable),
        sendable,
        queued,
        stage,
    }
}

pub fn upgrade_turn(shell: &Shell, walked: &mut Walked) -> UpTurn {
    use crate::upgradex::{Stage, Walk};
    let stage = match upgrade_now(shell) {
        Ok(s) => s,
        Err(f) => return UpTurn::Answer(Applied::Trouble(f)),
    };
    let stopped = |wait: bool| UpTurn::Answer(Applied::UpgradeWalked { stage: stage.as_str().to_string(), queued: shell.queue.len(), wait });
    if stage == Stage::Handed {
        return UpTurn::Answer(Applied::Trouble(crate::fault::Fault::known(crate::fault::Known::UpgradeHanded, shell.anchor.map(|a| a.hex()).unwrap_or_default())));
    }
    walked.turns += 1;
    if walked.turns > WALK_TURNS {
        return stopped(true);
    }
    let early = crate::upgradex::WALKED.iter().any(|k| shell.failed.get(k).is_some_and(|f| f.which() == Some(crate::fault::Known::TooEarly)));
    let sends = shell.machine.cli_anchor == zikaron_seal::machine::CliAnchor::Send;
    let walk = match crate::upgradex::on_cli(crate::upgradex::walk(&upgrade_seen(shell, stage.clone())), early, sends) {
        crate::upgradex::Cli::Stop { wait } => match crate::upgradex::WALKED.iter().find_map(|k| shell.failed.get(k)).filter(|f| f.which() != Some(crate::fault::Known::TooEarly)) {
            Some(f) if !wait => return UpTurn::Answer(Applied::Trouble(f.clone())),
            _ => return stopped(wait),
        },
        crate::upgradex::Cli::Do(w) => w,
    };
    match walk {
        Walk::Stop => stopped(false),
        Walk::Hold => match [crate::task::Kind::Anchor, crate::task::Kind::Audit, crate::task::Kind::Ledger, crate::task::Kind::Gas].into_iter().find(|k| shell.tasks.in_flight(*k)) {
            Some(k) => UpTurn::Wait(k),
            None if shell.send_now() == crate::shell::SendNow::Reading && walked.reread < walked.turns => {
                walked.reread = walked.turns;
                UpTurn::Act(Action::ReadLedger)
            }
            None => stopped(true),
        },
        Walk::Estimate(n) => UpTurn::Act(Action::EstimateGas { count: n }),
        Walk::Send(n) => UpTurn::Act(Action::SendBatch { count: n }),
        Walk::Upgrade => UpTurn::Act(Action::Upgrade),
        Walk::Audit if walked.audited.as_ref() == Some(&stage) => stopped(true),
        Walk::Audit => {
            walked.audited = Some(stage);
            UpTurn::Act(Action::Audit)
        }
    }
}
