use super::*;
use crate::fault::{Fault, Known};
use zikaron_seal::ground::{Chain, Standing};

pub struct Cells<'a> {
    pub name: &'a str,
    pub chain: &'a str,
    pub from_block: &'a str,
    pub nodes: &'a str,
    pub rest: &'a str,
    pub log_indexes: &'a str,
    pub registry: &'a str,
    pub revocations: &'a str,
    pub book: &'a str,
}

fn address(typed: &str) -> Result<[u8; 20], Fault> {
    Address::parse(typed).map(|a| a.0).ok_or_else(|| Fault::known(Known::AddressShape, typed.trim().to_string()))
}

pub fn record_of(c: &Cells) -> Result<Chain, Fault> {
    let chain_id = crate::fault::whole_within_ceiling(c.chain, crate::lang::Key::Tail024)?;
    let from_block = crate::fault::whole_within_ceiling(c.from_block, crate::lang::Key::Tail025)?;
    let registry = address(c.registry)?;
    let revocations = address(c.revocations)?;
    let book = address(c.book)?;
    let mut nodes: Vec<String> = Vec::new();
    for u in c.nodes.split_whitespace() {
        if zikaron_net::parse(u).is_none() {
            return Err(Fault::known(Known::SettingsShape, crate::lang::both_of(|| crate::chainx::address_said(u))));
        }
        if !nodes.iter().any(|x| x == u) {
            nodes.push(u.to_string());
        }
    }
    if nodes.is_empty() {
        return Err(Fault::known(Known::FieldMissing, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::TailReadNetNodes).to_string())));
    }
    let mut rest: Vec<String> = Vec::new();
    for b in c.rest.split_whitespace() {
        let target = zikaron_anchor::rest::base_of(b).map_err(|_| Fault::known(Known::SettingsShape, crate::lang::both_of(|| crate::chainx::said_of(&zikaron_send::node::address_said(&zikaron_anchor::rest::lane(b, 0))))).worded(Some(crate::lang::Key::NetRestBaseBad), None))?;
        let service = target.authority();
        if !rest.iter().any(|x| zikaron_anchor::rest::service_key(x).is_some_and(|s| s == service)) {
            rest.push(target.url());
        }
    }
    let mut log_indexes: Vec<String> = Vec::new();
    for u in c.log_indexes.split_whitespace() {
        let url = crate::own::index_spelled(chain_id, &registry, super::archive::log_index_url(chain_id, u)?);
        if !log_indexes.contains(&url) {
            log_indexes.push(url);
        }
    }
    let name = match crate::readnets::known_name(chain_id) {
        Some(_) => None,
        None => Some(c.name.trim().to_string()).filter(|n| !n.is_empty()),
    };
    let mut record = Chain { name, nodes, rest, log_indexes, revocations: Some(revocations), book: Some(book), ..Chain::new(chain_id, Standing::Watch, registry, from_block) };
    crate::own::index_offered(&mut record, false);
    Ok(record)
}

fn record_kept(c: &Cells, index_cleared: bool) -> Result<Chain, Fault> {
    let mut record = record_of(c)?;
    if index_cleared {
        crate::own::index_offered(&mut record, true);
    }
    Ok(record)
}

impl Cells<'_> {
    pub fn table(&self) -> Vec<String> {
        [self.name, self.chain, self.from_block, self.nodes, self.rest, self.log_indexes, self.registry, self.revocations, self.book].iter().map(|x| x.to_string()).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    Watch,
    Write,
    Test,
}

fn rest_asks(shell: &Shell, base: &str) -> bool {
    let keys = &shell.machine.rest_keys;
    !zikaron_anchor::rest::needs_key(base) || zikaron_anchor::rest::service_key(base).is_some_and(|s| keys.of(&s).is_some_and(|k| !k.is_empty()) || zikaron_anchor::rest::file_gives(&s))
}

pub(super) fn check_nodes(shell: &Shell, c: &Chain) -> Vec<String> {
    let mut out = c.nodes.clone();
    if shell.settings.rest_on {
        out.extend(c.rest.iter().filter(|b| rest_asks(shell, b)).map(|b| zikaron_anchor::rest::lane(b, c.chain_id)));
    }
    out
}

pub(super) fn read_chains(shell: &mut Shell) -> Result<Spawned, Fault> {
    let chains: Vec<(Chain, Vec<String>)> = shell.settings.chains.iter().map(|c| (c.clone(), check_nodes(shell, c))).collect();
    if chains.is_empty() {
        return Err(Fault::known(Known::NoChainId, String::new()));
    }
    Ok(shell.tasks.spawn(Kind::ChainReads, move || {
        crate::task::stage_at(Kind::ChainReads, 0);
        let total = chains.len() as u64;
        let mut done = 0u64;
        let each: Vec<zikaron_anchor::endpoints::Each<(Chain, Vec<String>)>> = chains.into_iter().map(|(c, n)| zikaron_anchor::endpoints::Each::new(c.chain_id, (c, n), Some(zikaron_anchor::patience::within(6)))).collect();
        let got = zikaron_anchor::endpoints::each_chain(each, |_, (c, nodes): (Chain, Vec<String>)| Ok::<_, ()>(crate::own::check_contracts(&c, &nodes)), |chain, got| {
            done += 1;
            crate::task::count(Kind::ChainReads, done, total);
            crate::task::land_part(Done::ChainRead { chain, verdicts: verdicts_of(got) });
        });
        Ok(Done::ChainsRead(got.iter().map(|(c, g)| (*c, verdicts_of(g))).collect()))
    }))
}

fn verdicts_of(got: &zikaron_anchor::endpoints::Got<crate::own::Verdicts, ()>) -> crate::own::Verdicts {
    match got {
        zikaron_anchor::endpoints::Got::Read(v) => v.clone(),
        _ => crate::own::Contract::ALL.into_iter().map(|k| (k, crate::chainx::Checked::Down(Vec::new()))).collect(),
    }
}

fn may_add(shell: &Shell, chain: u64) -> Result<(), Fault> {
    shell.may_save_settings()?;
    if shell.settings.test_mode() && crate::deploy::listed(chain) {
        return Err(Fault::known(Known::TestModeFixed, String::new()));
    }
    if shell.settings.chain(chain).is_some() {
        return Err(Fault::known(Known::NetworkListed, chain.to_string()));
    }
    Ok(())
}

fn spawn_check(shell: &mut Shell, cells: &Cells, record: Chain, then: Then) -> Spawned {
    let nodes = check_nodes(shell, &record);
    let table = cells.table();
    shell.chain_check = None;
    shell.tasks.spawn(Kind::ChainCheck, move || {
        crate::task::stage_at(Kind::ChainCheck, 0);
        let verdicts = crate::own::check_contracts(&record, &nodes);
        Ok(Done::ChainChecked { cells: table, record, verdicts, then })
    })
}

pub(super) fn add_chain(shell: &mut Shell, cells: &Cells, index_cleared: bool) -> Result<Spawned, Fault> {
    shell.may_save_settings()?;
    let record = record_kept(cells, index_cleared)?;
    may_add(shell, record.chain_id)?;
    Ok(spawn_check(shell, cells, record, Then::Watch))
}

pub(super) fn test_chain(shell: &mut Shell, cells: &Cells) -> Result<Spawned, Fault> {
    let record = record_of(cells)?;
    Ok(spawn_check(shell, cells, record, Then::Test))
}

fn may_choose(shell: &Shell) -> Result<(), Fault> {
    shell.may_save_settings()?;
    if shell.rooted {
        let have = shell.settings.chain_id().map(|c| c.to_string()).unwrap_or_default();
        return Err(Fault::known(Known::NetworkOtherChain, format!("{} {have}", crate::deploy::CUSTOM)));
    }
    Ok(())
}

pub(super) fn choose_chain(shell: &mut Shell, cells: &Cells, index_cleared: bool) -> Result<Spawned, Fault> {
    may_choose(shell)?;
    let record = record_kept(cells, index_cleared)?;
    Ok(spawn_check(shell, cells, record, Then::Write))
}

pub fn chain_checked(shell: &mut Shell, cells: &[String], record: &Chain, verdicts: &crate::own::Verdicts, then: Then) -> bool {
    shell.chain_check = Some(crate::chainpages::Judged { cells: cells.to_vec(), each: verdicts.clone() });
    shell.chain_saved = None;
    if let Some(f) = crate::own::check_said(verdicts) {
        shell.faults.push(f);
        return true;
    }
    if then == Then::Test || crate::own::chain_before_add(shell, record.chain_id) == crate::chainpages::Next::Hold {
        return true;
    }
    let saved = match then {
        Then::Watch => watch(shell, record),
        Then::Write => write_first(shell, record),
        Then::Test => Ok(()),
    };
    if let Err(f) = &saved {
        shell.faults.push(f.clone());
    }
    shell.chain_saved = Some(saved);
    true
}

fn watch(shell: &mut Shell, record: &Chain) -> Result<(), Fault> {
    may_add(shell, record.chain_id)?;
    let c = record.clone();
    shell.commit_settings(|s| s.put_chain(c))
}

fn write_first(shell: &mut Shell, record: &Chain) -> Result<(), Fault> {
    may_choose(shell)?;
    let c = Chain { standing: Standing::Write, ..record.clone() };
    shell.commit_settings(|s| {
        s.put_chain(c);
        s.network = Some(crate::deploy::CUSTOM.to_string());
        super::archive::set_testing(s, false);
    })?;
    shell.machine = crate::machine::update(|m| m.network = Some(crate::deploy::CUSTOM.to_string()))?;
    if let Some((row, _)) = crate::register::now_row_listed()? {
        crate::register::change_listed(|reg| crate::identity::set_network(reg, &row.id, crate::deploy::CUSTOM))?;
    }
    super::archive::endpoints_changed(shell);
    super::archive::remember_custom(shell)?;
    shell.seat_identities(Some(crate::register::view()?));
    Ok(())
}

fn chain_of(typed: &str) -> Result<u64, Fault> {
    crate::fault::whole_within_ceiling(typed, crate::lang::Key::Tail024)
}

fn writes_the_test_row(s: &crate::settings::Settings) -> bool {
    s.write_chain().map(|w| w.chain_id) == crate::deploy::test_row().map(|d| d.chain_id)
}

pub(super) fn fill_test_set(shell: &mut Shell) {
    if !shell.settings.test_mode() || !shell.settings_writable() || !writes_the_test_row(&shell.settings) {
        return;
    }
    let missing: Vec<Chain> = crate::deploy::test_watched().filter(|d| shell.settings.chain(d.chain_id).is_none()).map(crate::own::row_watch).collect();
    if missing.is_empty() {
        return;
    }
    let each: Vec<(Chain, Vec<String>)> = missing.into_iter().map(|c| {
        let nodes = check_nodes(shell, &c);
        (c, nodes)
    }).collect();
    let _ = shell.tasks.spawn(Kind::TestChains, move || {
        let checked = each.into_iter().map(|(c, n)| (crate::own::check_contracts(&c, &n), c)).collect();
        Ok(Done::TestChain { checked })
    });
}

pub(super) fn fill_log_indexes(shell: &mut Shell) {
    if !shell.settings_writable() {
        return;
    }
    let mut next = shell.settings.chains.clone();
    if !next.iter_mut().fold(false, |any, c| crate::own::seed_log_indexes(c) | any) {
        return;
    }
    let _ = shell.commit_settings(|s| s.chains = next);
}

pub fn test_chain_landed(shell: &mut Shell, checked: &[(crate::own::Verdicts, Chain)]) {
    if !shell.settings.test_mode() || !shell.settings_writable() || !writes_the_test_row(&shell.settings) {
        return;
    }
    let passed: Vec<Chain> = checked.iter().filter(|(v, c)| crate::own::check_said(v).is_none() && crate::deploy::in_test_set(c.chain_id) && shell.settings.chain(c.chain_id).is_none()).map(|(_, c)| c.clone()).collect();
    if passed.is_empty() {
        return;
    }
    let _ = shell.commit_settings(|s| passed.into_iter().for_each(|c| s.put_chain(c)));
}

pub(super) fn remove_chain(shell: &mut Shell, chain: &str) -> Result<u64, Fault> {
    shell.may_save_settings()?;
    let c = chain_of(chain)?;
    match shell.settings.chain(c).map(|x| x.standing) {
        None => return Err(Fault::known(Known::ChainNotAdded, c.to_string())),
        Some(Standing::Write | Standing::Earlier) => return Err(Fault::known(Known::ChainKept, c.to_string())),
        Some(Standing::Watch) if shell.settings.test_mode() && crate::deploy::in_test_set(c) => return Err(Fault::known(Known::TestModeFixed, String::new())),
        Some(Standing::Watch) => {}
    }
    let services: Vec<String> = shell.settings.chain(c).map(|x| x.rest.iter().filter_map(|b| zikaron_anchor::rest::service_key(b)).collect()).unwrap_or_default();
    shell.commit_settings(|s| s.chains.retain(|x| x.chain_id != c))?;
    for service in services {
        super::rest::drop_unread_key(shell, &service)?;
    }
    Ok(c)
}

pub(super) fn move_chain(shell: &mut Shell, chain: &str) -> Result<usize, Fault> {
    shell.may_move_chain()?;
    if shell.settings.test_mode() {
        return Err(Fault::known(Known::TestModeFixed, String::new()));
    }
    let c = chain_of(chain)?;
    let Some(target) = shell.settings.chain(c).cloned() else {
        return Err(Fault::known(Known::ChainNotAdded, c.to_string()));
    };
    if target.standing == Standing::Write {
        return Err(Fault::known(Known::ChainInBasis, c.to_string()));
    }
    let old = shell.settings.write_chain().map(|w| w.chain_id);
    let home = crate::home::Home::bare(shell.home.as_ref().ok_or_else(|| Fault::known(Known::NoHome, String::new()))?.root().to_path_buf());
    let items = if old.is_some() { home.ledger()?.pile()?.items } else { Vec::new() };
    if !items.is_empty() {
        if shell.queue.items.iter().any(|q| q.step.in_flight()) {
            return Err(Fault::known(Known::InFlight, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::TaskAnchor).to_string())));
        }
        if shell.audit_report_in_step().is_none() {
            let _ = super::audit::start_audit(shell);
            return Err(if shell.audit.is_none() { Fault::known(Known::NotAudited, String::new()) } else { crate::own::behind(shell) });
        }
    }
    let ids = carried(&items, &shell.queue, c);
    crate::queue::amend(&home, |_| ())?;
    let leaves = if items.is_empty() { Standing::Watch } else { Standing::Earlier };
    shell.commit_settings(|s| {
        if let Some(o) = old {
            if let Some(mut w) = s.chains.iter().find(|x| x.chain_id == o).cloned() {
                s.chains.retain(|x| x.chain_id != o);
                w.standing = leaves;
                s.chains.push(w);
            }
        }
        s.put_chain(Chain { standing: Standing::Write, ..target });
        s.network = None;
    })?;
    super::archive::endpoints_changed(shell);
    if let Err(f) = super::archive::remember_custom(shell) {
        shell.faults.push(f);
    }
    let at = now_secs();
    let (n, q) = crate::queue::amend(&home, |q| ids.iter().filter(|id| q.push_on(id, c, at).landed()).count())?;
    shell.queue = q;
    shell.tail_asked = None;
    tail_if_due(shell);
    shell.reread(crate::shell::Reread::Wrote);
    Ok(n)
}

pub fn moved_ids(items: &[Vec<u8>]) -> Vec<String> {
    use zikaron_glue::book::{Kind, Law};
    let mut keep: Vec<zikaron_glue::book::Entry> = items
        .iter()
        .filter_map(|b| zikaron_glue::book::check(b).ok())
        .filter(|e| (e.law == Law::Two && matches!(e.kind, Kind::Succession | Kind::Migration)) || e.closes())
        .collect();
    keep.sort_by_key(|e| (e.law, e.seq));
    keep.into_iter().map(|e| e.id_hex()).collect()
}

pub fn carried(items: &[Vec<u8>], queue: &crate::queue::Queue, chain: u64) -> Vec<String> {
    let mut q = queue.clone();
    moved_ids(items).into_iter().filter(|id| q.push_on(id, chain, 0).landed()).collect()
}

pub fn to_carry(shell: &Shell, chain: u64) -> Result<Option<usize>, Fault> {
    let Some(root) = shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return Ok(None) };
    if shell.settings.write_chain().is_none() {
        return Ok(None);
    }
    let items = crate::home::Home::bare(root).ledger()?.pile()?.items;
    if items.is_empty() {
        return Ok(None);
    }
    Ok(Some(carried(&items, &shell.queue, chain).len()))
}
