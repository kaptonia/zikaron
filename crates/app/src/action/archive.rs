use super::*;

pub(super) fn mirror_plan(shell: &Shell, to: &str) -> Result<std::path::PathBuf, crate::fault::Fault> {
    shell.may_save_settings()?;
    shell.home.as_ref().ok_or_else(|| {
        crate::fault::Fault::known(crate::fault::Known::NoHome, String::new())
    })?;
    let seat = shell.settings.role;
    let holder = crate::register::now_row_listed()
        .ok()
        .flatten()
        .and_then(|(row, _)| row.address(seat))
        .or(shell.anchor)
        .map(|a| a.hex())
        .unwrap_or_default();
    crate::mirror::bundle_in(&crate::home::landing(to)?, &holder, seat)
}

pub(super) fn export_mirror(shell: &mut Shell, to: &str, pass: &crate::exitgate::Pass) -> Result<(String, usize, usize, bool), crate::fault::Fault> {
    let target = mirror_plan(shell, to)?;
    let home = shell.home.as_ref().ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let made = crate::mirror::export(pass, home, &target, now_secs())?;
    let record = crate::settings::MirrorRecord { path: made.root.display().to_string(), at: now_secs() };
    shell.commit_settings(|s| s.mirror = Some(record))?;
    if let Err(f) = crate::exports::record_plain(&made.root, crate::exports::Kind::Mirror) {
        shell.faults.push(f);
    }
    let _ = remeasure(shell);
    Ok((made.root.display().to_string(), made.entries, made.added, made.topped_up))
}

pub(super) fn relist_held(shell: &mut Shell) {
    shell.vault_changed = true;
    shell.held = None;
    shell.cards = None;
    shell.tasks.forget(Kind::Held);
    match list_held(shell) {
        Ok(Spawned::Started) => {}
        Ok(Spawned::InFlight) => shell.held_dirty = true,
        Err(f) => shell.faults.push(f),
    }
}

pub(super) fn reconcile(root: &std::path::Path) -> Result<Done, crate::fault::Fault> {
    crate::task::stage_at(crate::task::Kind::Reconcile, 0);
    let home = crate::home::Home::open(root)?;
    let v = crate::auditx::offline(&home)?;
    Ok(Done::Reconciled { label: v.label, complete: v.complete, entries: v.entries })
}

pub(super) fn read_chain(eps: &[crate::chainx::Endpoint], who: &crate::key::Address, chain: Option<u64>) -> Result<Done, crate::fault::Fault> {
    let _read = crate::chainx::OneRead::open();
    crate::task::stage_at(crate::task::Kind::Chain, 0);
    let Some(chain) = chain.or_else(|| eps.first().map(|e| e.chain)) else {
        return Err(crate::fault::Fault::known(crate::fault::Known::NoEndpoint, String::new()));
    };
    let (wei, reading) = crate::chainx::balance(eps, chain, who)?;
    let head_time = crate::chainx::head_time(eps, chain).ok().map(|x| x.0);
    Ok(Done::Chain {
        gas_wei: Some(wei),
        sources: reading.sources,
        single_source: reading.single_source,
        unanswered: reading.unanswered,
        differed: reading.differed,
        head_time,
    })
}

pub(super) fn set_log_asks(shell: &mut Shell, n: u64) -> Result<u64, crate::fault::Fault> {
    if !zikaron_anchor::action::asks_within(n) {
        return Err(crate::fault::Fault::known(crate::fault::Known::SettingsShape, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::LogAsksRange).to_string())));
    }
    shell.commit_settings(|s| s.log_asks = Some(n))?;
    zikaron_anchor::action::take_asks_cap(n);
    Ok(n)
}

pub fn nodes_named(specs: &str) -> Result<Vec<(u64, Vec<String>)>, crate::fault::Fault> {
    let mut out: Vec<(u64, Vec<String>)> = Vec::new();
    for one in specs.split_whitespace() {
        let cleared = one.strip_suffix('=').and_then(|c| c.parse::<u64>().ok());
        let (chain, url) = match cleared {
            Some(c) => (c, None),
            None => {
                let e = crate::chainx::Endpoint::typed(one).map_err(|w| crate::fault::Fault::known(crate::fault::Known::SettingsShape, crate::lang::both_of(|| crate::chainx::said_of(&w))))?;
                (e.chain, Some(e.url.for_transport().to_string()))
            }
        };
        let at = match out.iter().position(|(c, _)| *c == chain) {
            Some(i) => i,
            None => {
                out.push((chain, Vec::new()));
                out.len() - 1
            }
        };
        if let Some(u) = url {
            if !out[at].1.contains(&u) {
                out[at].1.push(u);
            }
        }
    }
    Ok(out)
}

pub(super) fn set_endpoints(shell: &mut Shell, specs: &str) -> Result<usize, crate::fault::Fault> {
    let named = nodes_named(specs)?;
    if named.is_empty() {
        return Err(crate::fault::Fault::known(crate::fault::Known::FieldMissing, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::TailReadNetNodes).to_string())));
    }
    if let Some((c, _)) = named.iter().find(|(c, _)| shell.settings.chain(*c).is_none()) {
        return Err(crate::fault::Fault::known(crate::fault::Known::ChainNotAdded, c.to_string()));
    }
    let touched: Vec<u64> = named.iter().map(|(c, _)| *c).collect();
    let anchors = touched.iter().any(|c| shell.settings.chain(*c).is_some_and(|x| x.standing.anchors()));
    shell.commit_settings(|s| {
        for (c, urls) in named {
            if let Some(x) = s.chain_mut(c) {
                x.nodes = urls;
                crate::own::mark_nodes(x);
            }
        }
        if anchors {
            s.network = None;
        }
    })?;
    watched_changed(shell, &touched);
    if !anchors {
        return Ok(shell.endpoints.len());
    }
    endpoints_changed(shell);
    if let Err(f) = remember_custom(shell) {
        shell.faults.push(f);
    }
    Ok(shell.endpoints.len())
}

fn log_index_chain(shell: &Shell, chain: &str) -> Result<u64, crate::fault::Fault> {
    let c = crate::fault::whole_within_ceiling(chain, crate::lang::Key::Tail024)?;
    if shell.settings.chain(c).is_none() {
        return Err(crate::fault::Fault::known(crate::fault::Known::ChainNotAdded, c.to_string()));
    }
    Ok(c)
}

pub(super) fn log_index_url(chain: u64, typed: &str) -> Result<String, crate::fault::Fault> {
    let text = typed.trim();
    let text = text.strip_prefix(&format!("{chain}=")).unwrap_or(text);
    if text.chars().any(char::is_whitespace) {
        return Err(crate::fault::Fault::known(crate::fault::Known::SettingsShape, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::NetRpcSpace).to_string())));
    }
    if zikaron_anchor::rest::of_lane(text).is_some() {
        return Err(crate::fault::Fault::known(crate::fault::Known::SettingsShape, crate::lang::both_of(|| crate::chainx::said_of(&zikaron_send::node::address_said(text)))));
    }
    let e = crate::chainx::Endpoint::typed(&format!("{chain}={text}")).map_err(|w| crate::fault::Fault::known(crate::fault::Known::SettingsShape, crate::lang::both_of(|| crate::chainx::said_of(&w))))?;
    Ok(e.url.for_transport().to_string())
}

pub fn log_index_refused(chain: u64, typed: &str) -> Option<crate::fault::Fault> {
    log_index_url(chain, typed).err()
}

pub(super) fn add_log_index(shell: &mut Shell, chain: &str, url: &str) -> Result<(String, bool), crate::fault::Fault> {
    shell.may_save_settings()?;
    let c = log_index_chain(shell, chain)?;
    let typed = log_index_url(c, url)?;
    let url = shell.settings.chain(c).map_or(typed.clone(), |x| crate::own::index_spelled(c, &x.registry, typed));
    if shell.settings.chain(c).is_some_and(|x| x.log_indexes.iter().any(|u| crate::own::index_spelled(c, &x.registry, u.clone()) == url)) {
        return Ok((url, false));
    }
    shell.commit_settings(|s| {
        if let Some(x) = s.chain_mut(c) {
            x.log_indexes.push(url.clone());
            crate::own::index_listed(x);
        }
    })?;
    watched_changed(shell, &[c]);
    if let Err(f) = remember_custom(shell) {
        shell.faults.push(f);
    }
    Ok((url, true))
}

pub(super) fn remove_log_index(shell: &mut Shell, chain: &str, url: &str) -> Result<usize, crate::fault::Fault> {
    shell.may_save_settings()?;
    let c = log_index_chain(shell, chain)?;
    let url = log_index_url(c, url)?;
    let said = zikaron_net::sayable(&url);
    let ours = |u: &String| *u == url || zikaron_net::sayable(u) == said;
    if !shell.settings.chain(c).is_some_and(|x| x.log_indexes.iter().any(ours)) {
        return Err(crate::fault::Fault::known(crate::fault::Known::NotInList, said));
    }
    shell.commit_settings(|s| {
        if let Some(x) = s.chain_mut(c) {
            crate::own::index_listed(x);
            x.log_indexes.retain(|u| !ours(u));
        }
    })?;
    watched_changed(shell, &[c]);
    if let Err(f) = remember_custom(shell) {
        shell.faults.push(f);
    }
    Ok(shell.settings.chain(c).map_or(0, |x| x.log_indexes.len()))
}

pub(super) fn watched_changed(shell: &mut Shell, chains: &[u64]) {
    shell.chain_reads.retain(|(c, _)| !chains.contains(c));
    shell.chain_gas.forget(chains);
}

pub(super) fn endpoints_changed(shell: &mut Shell) {
    shell.endpoints = crate::chainx::nodes_of(&shell.settings);
    shell.tasks.nodes_moved();
    shell.chain_read_at = None;
    shell.status = None;
    shell.status_from = None;
    shell.chain = None;
    shell.failed.remove(&crate::task::Kind::Chain);
    let served = shell.settings.chain_id().map_or(!shell.endpoints.is_empty(), |c| shell.endpoints.iter().any(|e| e.chain == c));
    if let (Some(who), true) = (shell.anchor, served) {
        let (eps, chain) = (shell.endpoints.clone(), shell.settings.chain_id());
        let _ = shell.tasks.spawn(crate::task::Kind::Chain, move || read_chain(&eps, &who, chain));
    }
    shell.audit = None;
    shell.audit_asked = None;
    shell.tail_asked = None;
    let chain = shell.settings.chain_id();
    if let Some(r) = shell.remembered.as_mut() {
        r.rows.retain(|(_, (c, _))| Some(*c) == chain);
    }
    shell.reread(crate::shell::Reread::Landed);
    tail_if_due(shell);
}

pub(super) fn adopt_network(shell: &mut Shell, n: crate::deploy::Network, testing: Option<bool>) -> Result<(), crate::fault::Fault> {
    shell.commit_settings(|s| {
        if let Some(t) = testing {
            set_testing(s, t);
        }
        network_into(s, n, testing.is_some());
    })?;
    endpoints_changed(shell);
    Ok(())
}

pub(super) fn network_into(s: &mut crate::settings::Settings, n: crate::deploy::Network, building: bool) {
    match n {
        crate::deploy::Network::Known(d) => {
            s.put_write_specs(d.chain_id, d.registry_address(), d.from_block, &d.endpoint_specs());
            s.network = Some(d.name.to_string());
            if building || s.testing {
                for w in crate::deploy::watched_beside(d) {
                    if s.chain(w.chain_id).is_none() {
                        s.put_chain(crate::own::row_watch(w));
                    }
                }
            }
        }
        crate::deploy::Network::Custom(c) => {
            s.put_write_specs(c.chain_id, c.registry, c.from_block, &c.endpoints);
            if let Some(w) = s.chain_mut(c.chain_id) {
                w.name = c.name.clone().or(w.name.take());
                w.revocations = c.revocations.map(|a| a.0).or(w.revocations);
                w.book = c.book.map(|a| a.0).or(w.book);
                if !c.rest.is_empty() {
                    w.rest = c.rest.clone();
                }
                if let Some(kept) = &c.log_indexes {
                    w.log_indexes = kept.clone();
                    crate::own::index_offered(w, kept.is_empty());
                }
            }
            s.network = Some(crate::deploy::CUSTOM.to_string());
        }
    }
}

pub(super) fn set_testing(s: &mut crate::settings::Settings, on: bool) {
    s.chains.retain(|c| !crate::own::laid_untouched(c));
    s.testing = on;
}

pub(super) fn chain_nodes(settings: &crate::settings::Settings, chain: u64, row: &crate::deploy::Deployment) -> Vec<String> {
    let own: Vec<String> = settings.chain(chain).map(|c| c.nodes.clone()).unwrap_or_default();
    if !own.is_empty() {
        return own;
    }
    row.nodes.iter().map(|u| u.to_string()).collect()
}

pub(super) fn reroot_network(s: &mut crate::settings::Settings, row: &'static crate::deploy::Deployment, nodes: Vec<String>) {
    network_into(s, crate::deploy::Network::Known(row), false);
    if let Some(w) = s.chain_mut(row.chain_id) {
        w.nodes = nodes;
    }
}

pub(super) fn clear_network(shell: &mut Shell) -> Result<(), crate::fault::Fault> {
    shell.commit_settings(|s| {
        s.drop_write();
        s.network = None;
        set_testing(s, false);
    })?;
    endpoints_changed(shell);
    Ok(())
}

pub(super) fn remember_custom(shell: &mut Shell) -> Result<(), crate::fault::Fault> {
    let Some(root) = shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return Ok(()) };
    let Some(w) = shell.settings.write_chain() else { return Ok(()) };
    if w.nodes.is_empty() {
        return Ok(());
    }
    let c = crate::deploy::Custom { name: w.name.clone(), chain_id: w.chain_id, registry: crate::key::Address(w.registry), from_block: w.from_block, endpoints: w.specs(), revocations: w.revocations.map(crate::key::Address), book: w.book.map(crate::key::Address), rest: w.rest.clone(), log_indexes: (!w.log_indexes.is_empty() || !w.log_indexes_seeded.is_empty()).then(|| w.log_indexes.clone()) };
    let changed = crate::register::change_listed(|reg| match crate::identity::owner_of(reg, &root) {
        Some((row, _)) => crate::identity::remember_custom(reg, &row.id, c),
        None => Ok(false),
    })?;
    if changed == Some(true) {
        shell.seat_identities(Some(crate::register::view()?));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::network_into as adopt;

    #[test]
    fn a_custom_network_chosen_again_keeps_its_log_index_nodes_as_left() {
        let row = crate::deploy::named("sepolia").expect("a row");
        let laid = |kept: Option<Vec<String>>| {
            let c = crate::deploy::Custom { name: None, chain_id: row.chain_id, registry: row.registry_address(), from_block: row.from_block, endpoints: vec![format!("{}=https://own.example", row.chain_id)], revocations: None, book: None, rest: Vec::new(), log_indexes: kept };
            let mut s = crate::settings::Settings::default();
            adopt(&mut s, crate::deploy::Network::Custom(&c), false);
            s.write_chain().map(|w| w.log_indexes.clone()).unwrap_or_default()
        };
        assert_eq!(laid(None), row.log_indexes, "one kept before log index nodes takes the row's");
        assert!(laid(Some(Vec::new())).is_empty(), "one cleared stays cleared; victim: one whose removed log index node comes back with the network");
        assert_eq!(laid(Some(vec!["https://logs.mine.example/x".into()])), ["https://logs.mine.example/x"], "one of the owner's alone stays alone");
    }
}
