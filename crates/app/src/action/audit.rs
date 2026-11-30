use super::*;

pub(super) fn ground(shell: &Shell) -> Result<crate::auditx::Ground, crate::fault::Fault> {
    let chain = shell.settings.chain_id().ok_or_else(|| {
        crate::fault::Fault::known(crate::fault::Known::NoChainId, String::new())
    })?;
    let registry = shell.settings.registry().ok_or_else(|| {
        crate::fault::Fault::known(crate::fault::Known::NoRegistry, String::new())
    })?;
    shell.home.as_ref().ok_or_else(|| {
        crate::fault::Fault::known(crate::fault::Known::NoHome, String::new())
    })?;
    Ok(crate::auditx::Ground {
        chain,
        registry,
        from_block: shell.settings.from_block(),
        to_block: shell.settings.from_block(),
        senders: Vec::new(),
        earlier: earlier_windows(shell, chain),
        sites: shell.settings.sites(chain),
    })
}

pub(super) fn earlier_windows(shell: &Shell, main: u64) -> Vec<crate::auditx::Window> {
    shell
        .basis_chains()
        .into_iter()
        .skip(1)
        .filter(|(chain, _, _)| *chain != main)
        .map(|(chain, registry, from_block)| crate::auditx::Window { chain, registry, from_block, to_block: from_block, sites: shell.settings.sites(chain) })
        .collect()
}

pub(super) fn ground_read(shell: &Shell) -> Result<crate::auditx::Ground, crate::fault::Fault> {
    let g = ground(shell)?;
    let pile = shell.home.as_ref().ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?.ledger()?.pile()?;
    Ok(with_senders(g, &pile.items))
}

fn with_senders(mut g: crate::auditx::Ground, items: &[Vec<u8>]) -> crate::auditx::Ground {
    g.senders = crate::auditx::senders_of(items);
    g
}

pub(super) fn start_audit(shell: &mut Shell) -> Result<Spawned, crate::fault::Fault> {
    let g = ground(shell)?;
    let eps = shell.endpoints.clone();
    if eps.is_empty() {
        return Err(crate::fault::Fault::known(
            crate::fault::Known::NoEndpoint,
            crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail021).to_string()),
        ));
    }
    let root = shell
        .home
        .as_ref()
        .map(|h| h.root().to_path_buf())
        .ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let spawned = shell.tasks.spawn(Kind::Audit, move || run_audit(&root, &eps, g));
    if matches!(spawned, Spawned::Started) {
        shell.audit_asked = Some(shell.book_mark);
    }
    Ok(spawned)
}

pub(super) fn run_audit(
    root: &std::path::Path,
    eps: &[crate::chainx::Endpoint],
    mut g: crate::auditx::Ground,
) -> Result<Done, crate::fault::Fault> {
    let mut chains: Vec<u64> = vec![g.chain];
    chains.extend(g.earlier.iter().map(|w| w.chain).filter(|c| *c != g.chain));
    chains.dedup();
    let within = Some(zikaron_anchor::patience::within(1));
    let heads = crate::chainx::heads(eps, &chains, within);
    let head = |c: u64| heads.iter().find(|(x, _)| *x == c).map(|(_, h)| h.clone()).unwrap_or_else(|| Err(crate::fault::Fault::known(crate::fault::Known::NoEndpoint, c.to_string())));
    let (n, _) = head(g.chain)?;
    g.to_block = n.max(g.from_block);
    let mut unread: Vec<String> = Vec::new();
    g.earlier.retain_mut(|w| match head(w.chain) {
        Ok((h, _)) => {
            w.to_block = h.max(w.from_block);
            true
        }
        Err(f) => {
            unread.push(format!("chainId={} {}", w.chain, f.evidence()));
            false
        }
    });
    let home = crate::home::Home::open(root)?;
    let pile = home.ledger()?.pile()?;
    if g.senders.is_empty() {
        g = with_senders(g, &pile.items);
    }
    let mut v = crate::auditx::online(&home, eps, &g)?;
    v.unanswered.extend(unread);
    crate::sendx::keep_noticed(eps, &|c| g.sites_of(c), &pile.items);
    Ok(Done::Audited {
        broken: v.broken(),
        label: v.label,
        complete: v.complete,
        entries: v.entries,
        report: v.report,
        unanswered: v.unanswered,
        unproven: v.unproven,
        asked: v.asked,
        single_source: v.single_source,
        fragment: v.fragment,
        recounted: false,
    })
}

pub fn recount(shell: &mut Shell) -> bool {
    if !shell.audit_stale() {
        return false;
    }
    let Some(held) = shell.audit.clone() else { return false };
    if held.nodes != shell.endpoints || held.fragment.member("anchors").is_none() {
        return false;
    }
    let Ok(g) = ground(shell) else { return false };
    let Some(root) = shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return false };
    let eps = shell.endpoints.clone();
    let spawned = shell.tasks.spawn(Kind::Audit, move || {
        let home = crate::home::Home::open(&root)?;
        let pile = home.ledger()?.pile()?;
        let g = with_senders(g, &pile.items);
        if !same_basis(&held.fragment, &g) {
            if eps.is_empty() {
                return Err(crate::fault::Fault::known(crate::fault::Known::NoEndpoint, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail021).to_string())));
            }
            return run_audit(&root, &eps, g);
        }
        let v = crate::auditx::ask_from(&pile.items, &held.fragment, held.unanswered.clone(), held.asked, held.single_source)?;
        Ok(Done::Audited {
            broken: v.broken(),
            label: v.label,
            complete: v.complete,
            entries: v.entries,
            report: v.report,
            unanswered: v.unanswered,
            unproven: held.unproven.clone(),
            asked: v.asked,
            single_source: v.single_source,
            fragment: v.fragment,
            recounted: true,
        })
    });
    if matches!(spawned, Spawned::Started) {
        shell.audit_asked = Some(shell.book_mark);
        return true;
    }
    false
}

fn same_basis(fragment: &zikaron::json::Value, g: &crate::auditx::Ground) -> bool {
    use zikaron::json::Value;
    let low = |v: &Value| -> Vec<String> {
        let mut out: Vec<String> = match v {
            Value::Arr(xs) => xs.iter().filter_map(Value::as_str).map(str::to_ascii_lowercase).collect(),
            _ => Vec::new(),
        };
        out.sort();
        out.dedup();
        out
    };
    let mut read: Vec<(u64, u64, Vec<String>, Vec<String>)> = match fragment.member("basis").and_then(|b| b.member("chains")) {
        Some(Value::Arr(cs)) => cs
            .iter()
            .filter_map(|c| match (c.member("chainId"), c.member("fromBlock")) {
                (Some(Value::Int(id)), Some(Value::Int(from))) => Some((*id, *from, low(c.member("registries")?), low(c.member("senders")?))),
                _ => None,
            })
            .collect(),
        _ => return false,
    };
    let senders = low(&Value::Arr(g.senders.iter().map(|s| Value::Str(s.clone())).collect()));
    let regs = |chain: u64, registry: &crate::key::Address| -> Vec<String> {
        let mut out: Vec<String> = g.sites_of(chain).registries(&[registry.0]).iter().map(|r| zikaron::hexfmt::encode(r).to_ascii_lowercase()).collect();
        out.sort();
        out.dedup();
        out
    };
    let mut now: Vec<(u64, u64, Vec<String>, Vec<String>)> = std::iter::once((g.chain, g.from_block, regs(g.chain, &g.registry), senders.clone()))
        .chain(g.earlier.iter().map(|w| (w.chain, w.from_block, regs(w.chain, &w.registry), senders.clone())))
        .collect();
    read.sort();
    now.sort();
    read == now
}

pub fn merge_sent(shell: &mut Shell, chain: u64, tx: &str, block: u64, sent: usize, kept: Option<&zikaron_send::batch::Kept>) -> bool {
    let Some(held) = shell.audit.clone() else { return false };
    if held.nodes != shell.endpoints || held.fragment.member("anchors").is_none() || sent == 0 {
        return false;
    }
    let Some(kept) = kept.filter(|k| held.single_source || !k.single_source).cloned() else { return false };
    let Ok(g) = ground(shell) else { return false };
    let (Some(from), Some(tx)) = (shell.anchor.map(|a| a.0), zikaron::hexfmt::decode(tx).and_then(|b| <[u8; 32]>::try_from(b).ok())) else { return false };
    let Some(root) = shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return false };
    let eps = shell.endpoints.clone();
    let spawned = shell.tasks.spawn(Kind::Audit, move || {
        let home = crate::home::Home::open(&root)?;
        let pile = home.ledger()?.pile()?;
        let g = with_senders(g, &pile.items);
        if !same_basis(&held.fragment, &g) {
            return run_audit(&root, &eps, g);
        }
        let Some(fragment) = with_sent(&held.fragment, &kept.anchors, chain, &tx, block, &from, sent) else {
            return run_audit(&root, &eps, g);
        };
        let v = crate::auditx::ask_from(&pile.items, &fragment, held.unanswered.clone(), held.asked, held.single_source)?;
        Ok(Done::Audited {
            broken: v.broken(),
            label: v.label,
            complete: v.complete,
            entries: v.entries,
            report: v.report,
            unanswered: v.unanswered,
            unproven: held.unproven.clone(),
            asked: v.asked,
            single_source: v.single_source,
            fragment: v.fragment,
            recounted: false,
        })
    });
    if matches!(spawned, Spawned::Started) {
        shell.audit_asked = Some(shell.book_mark);
        return true;
    }
    false
}

fn with_sent(fragment: &zikaron::json::Value, read: &[zikaron::json::Value], chain: u64, tx: &[u8; 32], block: u64, from: &[u8; 20], sent: usize) -> Option<zikaron::json::Value> {
    use zikaron::json::Value;
    let (tx_hex, from_hex) = (zikaron::hexfmt::encode(tx), zikaron::hexfmt::encode(from));
    let new: Vec<Value> = read
        .iter()
        .filter(|a| {
            a.member("chainId").and_then(Value::as_int) == Some(chain)
                && a.member("blockNumber").and_then(Value::as_int) == Some(block)
                && a.member("tx").and_then(Value::as_str).is_some_and(|t| t.eq_ignore_ascii_case(&tx_hex))
                && a.member("sender").and_then(Value::as_str).is_some_and(|s| s.eq_ignore_ascii_case(&from_hex))
        })
        .cloned()
        .collect();
    if new.len() != sent {
        return None;
    }
    let Value::Obj(mut top) = fragment.clone() else { return None };
    let sender = zikaron::hexfmt::encode(from).to_ascii_lowercase();
    let mut reached = false;
    for (k, v) in top.iter_mut() {
        match (k.as_str(), v) {
            ("anchors", Value::Arr(xs)) => {
                for a in &new {
                    if !xs.contains(a) {
                        xs.push(a.clone());
                    }
                }
            }
            ("basis", Value::Obj(b)) => {
                let Some((_, Value::Arr(chains))) = b.iter_mut().find(|(k, _)| k == "chains") else { return None };
                let takes = |c: &Value| {
                    matches!(c.member("chainId"), Some(Value::Int(id)) if *id == chain)
                        && matches!(c.member("fromBlock"), Some(Value::Int(f)) if *f <= block)
                        && matches!(c.member("senders"), Some(Value::Arr(ss)) if ss.iter().filter_map(Value::as_str).any(|s| s.eq_ignore_ascii_case(&sender)))
                };
                let from_of = |c: &Value| match c.member("fromBlock") {
                    Some(Value::Int(f)) => *f,
                    _ => 0,
                };
                let Some(w) = chains.iter_mut().filter(|c| takes(c)).max_by_key(|c| from_of(c)) else { return None };
                let Value::Obj(ms) = w else { return None };
                for (k, v) in ms.iter_mut() {
                    if let ("toBlock", Value::Int(to)) = (k.as_str(), v) {
                        *to = (*to).max(block);
                        reached = true;
                    }
                }
            }
            _ => {}
        }
    }
    reached.then_some(Value::Obj(top))
}
