use std::path::Path;

pub fn home_follows(from: &Path, to: &Path) -> Result<(), crate::fault::Fault> {
    let _ = (from, to);
    Ok(())
}

const DOOR_READS: [&str; 17] = [
    "kit-verify", "face-table", "face-joined", "key-list", "vault-backup-peek", "home-measure", "anchor-estimate", "reconcile", "tail-check", "self-check", "chain-list", "chain-test", "chain-bridge-list", "publish-check", "kit-copies", "repo-check", "held-list",
];

const DOOR_LOOK: [(&str, &str); 24] = [
    ("anchor", "anchor-resume"),
    ("anchor-resume", "anchor-resume"),
    ("anchor-bump", "anchor-resume"),
    ("chain-bridge", "chain-bridge-list"),
    ("chain-add", "chain-list"),
    ("chain-remove", "chain-list"),
    ("chain-move", "chain-list"),
    ("rest-add", "chain-list"),
    ("rest-remove", "chain-list"),
    ("endpoints-set", "chain-list"),
    ("log-index-add", "chain-list"),
    ("log-index-remove", "chain-list"),
    ("key-new", "key-list"),
    ("key-import", "key-list"),
    ("key-label", "key-list"),
    ("identity-switch", "key-list"),
    ("role-switch", "key-list"),
    ("kit-export", "kit-copies"),
    ("kit-link", "kit-copies"),
    ("kit-drop", "kit-copies"),
    ("held-import", "held-list"),
    ("held-note", "held-list"),
    ("held-upstream", "held-list"),
    ("repo-add", "repo-check"),
];

pub fn door_cut(verb: &str, args: &[(String, String)]) -> crate::door::Cut {
    let given = |f: &str| args.iter().any(|(k, v)| k == f && !v.is_empty());
    let reads = DOOR_READS.contains(&verb) && !given("originals-to");
    let face = verb.starts_with("face-").then_some("face-table");
    let look = DOOR_LOOK.iter().find(|(v, _)| *v == verb).map(|(_, l)| *l).or(face);
    crate::door::Cut { reads, look: look.map(|l| crate::lang::both_of(|| crate::lang::fill1(crate::lang::Key::DoorLookWith, l))) }
}

pub fn on_chain(shell: &crate::shell::Shell, rows: &[crate::ledgerx::Row]) -> Vec<(String, u64)> {
    use crate::ledgerx::Lamp;
    let report = shell.audit.as_ref().map(|a| a.report.clone()).unwrap_or(zikaron::json::Value::Null);
    let mut on_chain: Vec<(String, u64)> = Vec::new();
    for q in shell.queue.items.iter().filter(|q| !q.step.in_flight()) {
        if rows.iter().any(|r| r.id == q.id && r.lamp == Lamp::Anchored && crate::auditx::held_on(&report, q.chain, &q.id, &r.author)) {
            on_chain.push((q.id.clone(), q.chain));
        }
    }
    on_chain
}

pub fn owed(shell: &crate::shell::Shell, rows: &[crate::ledgerx::Row]) -> Vec<(String, bool)> {
    use crate::ledgerx::Lamp;
    let table_read = matches!(shell.persona, crate::facex::State::Read(_));
    let homes = |r: &crate::ledgerx::Row| r.kind == zikaron_glue::book::Kind::Face && r.facts.face.as_ref().is_some_and(|(s, _, _)| *s == "home");
    let last_home = rows.iter().filter(|r| homes(r)).map(|r| r.seq).max();
    let superseded = |r: &crate::ledgerx::Row| homes(r) && Some(r.seq) != last_home;
    let ledger_unanchored = shell.audit.as_ref().map(|a| crate::auditx::entry_ids(&a.report, zikaron::v2::tokens::Key::Unanchored)).unwrap_or_default();
    let noticed: Vec<String> = rows.iter().filter(|r| r.kind == zikaron_glue::book::Kind::Grant && r.facts.member).map(|r| r.id.to_ascii_lowercase()).collect();
    let by_notice = |r: &crate::ledgerx::Row| r.kind == zikaron_glue::book::Kind::Revocation && r.facts.subject.as_deref().is_some_and(|g| noticed.contains(&g.to_ascii_lowercase()));
    rows.iter()
        .filter(|r| r.lamp == Lamp::Landed && ledger_unanchored.contains(&r.id.to_ascii_lowercase()) && !by_notice(r))
        .filter(|r| table_read || r.kind != zikaron_glue::book::Kind::Face)
        .filter(|r| !superseded(r))
        .map(|r| (r.id.clone(), r.kind.goes_alone()))
        .collect()
}

fn names_node(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(i, _)| {
        let mut after = line[i + name.len()..].chars();
        match after.next() {
            Some(':' | '.' | '-') => !after.next().is_some_and(|c| c.is_ascii_alphanumeric()),
            Some(c) => !c.is_ascii_alphanumeric(),
            None => true,
        }
    })
}

fn unread_chain(line: &str) -> Option<u64> {
    let rest = line.split_once("chainId=")?.1;
    rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())].parse().ok()
}

pub fn silent_among(nodes: &[crate::chainx::Endpoint], unanswered: &[String]) -> Vec<String> {
    let table: Vec<(u64, String)> = nodes.iter().map(|e| (e.chain, e.url.said())).collect();
    let host = |name: &str| name.split_once("://").map_or(name, |(_, host)| host).to_string();
    let mut out: Vec<String> = Vec::new();
    for line in unanswered {
        let own: Vec<String> = table.iter().filter(|(_, name)| names_node(line, name)).map(|(_, name)| host(name)).collect();
        let named = match unread_chain(line).filter(|_| own.is_empty() || line.starts_with("chainId=")) {
            Some(chain) => {
                let all: Vec<String> = table.iter().filter(|(c, _)| *c == chain).map(|(_, name)| host(name)).collect();
                if all.is_empty() { vec![crate::readnets::chain_name(chain, None)] } else { all }
            }
            None if own.is_empty() => vec![line.clone()],
            None => own,
        };
        for n in named {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

pub fn silent_in(a: &crate::shell::AuditRead) -> Vec<String> {
    silent_among(&a.nodes, &a.unanswered)
}

pub fn silent(shell: &crate::shell::Shell) -> Vec<String> {
    shell.audit.as_ref().map(silent_in).unwrap_or_default()
}

pub fn behind(shell: &crate::shell::Shell) -> crate::fault::Fault {
    use crate::lang::{both_of, fill1, t, Key};
    let silent = silent(shell);
    let f = crate::fault::Fault::known(crate::fault::Known::AuditBehind, String::new());
    if silent.is_empty() {
        return f;
    }
    f.said_as(Some(both_of(|| fill1(Key::AuditSilent, &silent.join(t(Key::ListJoin)))))).worded(None, Some(Key::AuditSilentNext))
}

pub fn receipts_behind(shell: &crate::shell::Shell) -> Vec<String> {
    let Some(a) = shell.audit.as_ref().filter(|_| !shell.queue.blocks.is_empty()) else { return Vec::new() };
    let unanchored = crate::auditx::entry_ids(&a.report, zikaron::v2::tokens::Key::Unanchored);
    let mut ids: Vec<String> = shell.queue.blocks.iter().map(|b| b.id.to_ascii_lowercase()).filter(|id| unanchored.contains(id)).collect();
    ids.sort();
    ids.dedup();
    ids
}

pub const DEPLOYMENTS: [crate::deploy::Deployment; 7] = [
    deploy_row("mainnet", crate::lang::Key::DeployMainnet, crate::deploy::Kind::Wizard),
    deploy_row("sepolia", crate::lang::Key::DeploySepolia, crate::deploy::Kind::TestOnly),
    deploy_row("arbitrum-one", crate::lang::Key::ChainArbitrumOne, crate::deploy::Kind::Legacy),
    deploy_row("op-mainnet", crate::lang::Key::ChainOpMainnet, crate::deploy::Kind::Preset),
    deploy_row("base", crate::lang::Key::ChainBase, crate::deploy::Kind::Preset),
    deploy_row("op-sepolia", crate::lang::Key::ChainOpSepolia, crate::deploy::Kind::TestOnly),
    deploy_row("base-sepolia", crate::lang::Key::ChainBaseSepolia, crate::deploy::Kind::TestOnly),
];

pub const UPDATE_PAGE: &str = "https://api.github.com";

pub const UPDATE_REPO: &str = "kaptonia/zikaron";

pub const UPDATE_PUBLISHER: &str = "0x3be672658efa08b9820bbebaf7c4f0e77433f878";

pub const UPDATE_DEPLOY: &str = "mainnet";

pub const UPDATE_REGISTRY: &str = registry_of(UPDATE_DEPLOY);

pub const UPDATE_PACKAGES: [crate::update::Package; 8] = [
    update_row(crate::update::Form::Dmg, "macos", "aarch64", "ZIKARON-{v}-macos-arm64.dmg"),
    update_row(crate::update::Form::Pkg, "macos", "aarch64", "ZIKARON-{v}-macos-arm64.pkg"),
    update_row(crate::update::Form::Deb, "linux", "x86_64", "zikaron-desk_{v}_amd64.deb"),
    update_row(crate::update::Form::AppImage, "linux", "x86_64", "ZIKARON-{v}-x86_64.AppImage"),
    update_row(crate::update::Form::Zip, "windows", "x86_64", "ZIKARON-{v}-windows-x86_64.zip"),
    update_row(crate::update::Form::Msi, "windows", "x86_64", "ZIKARON-{v}-windows-x86_64.msi"),
    update_row(crate::update::Form::Apk, "android", "aarch64", "ZIKARON-{v}-android-arm64.apk"),
    update_row(crate::update::Form::Source, "", "", "zikaron-{v}-src.tar.gz"),
];

const fn update_row(form: crate::update::Form, os: &'static str, arch: &'static str, name: &'static str) -> crate::update::Package {
    crate::update::Package { form, os, arch, name }
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn registry_of(name: &str) -> &'static str {
    let mut i = 0;
    while !same(DEPLOYMENTS[i].name, name) {
        i += 1;
    }
    DEPLOYMENTS[i].registry
}

const fn deploy_row(name: &str, label: crate::lang::Key, kind: crate::deploy::Kind) -> crate::deploy::Deployment {
    let rows = zikaron_anchor::deploy::ROWS;
    let mut i = 0;
    while !same(rows[i].name, name) {
        i += 1;
    }
    let r = rows[i];
    crate::deploy::Deployment { name: r.name, label, kind, chain_id: r.chain_id, registry: r.registry, from_block: r.from_block, nodes: r.nodes, log_indexes: r.log_indexes, own: zikaron_anchor::revoke::row(r.chain_id) }
}

pub type DeployOwn = Option<zikaron_anchor::revoke::Row>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contract {
    Registry,
    Revocations,
    Book,
}

impl Contract {
    pub const ALL: [Contract; 3] = [Contract::Registry, Contract::Revocations, Contract::Book];

    pub fn pin(self) -> &'static str {
        match self {
            Contract::Registry => zikaron_anchor::deploy::CODE_HASH,
            Contract::Revocations => zikaron_anchor::revoke::CODE_HASH,
            Contract::Book => zikaron_anchor::book::CODE_HASH,
        }
    }

    pub fn label(self) -> crate::lang::Key {
        match self {
            Contract::Registry => crate::lang::Key::SetRegistry,
            Contract::Revocations => crate::lang::Key::SetRevocation,
            Contract::Book => crate::lang::Key::SetBook,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Contract::Registry => "registry",
            Contract::Revocations => "revocations",
            Contract::Book => "book",
        }
    }

    pub fn at(self, c: &zikaron_seal::ground::Chain) -> Option<[u8; 20]> {
        match self {
            Contract::Registry => Some(c.registry),
            Contract::Revocations => c.revocations,
            Contract::Book => c.book,
        }
    }

    pub fn table(self, chain: u64) -> Option<crate::key::Address> {
        let sites = zikaron_anchor::revoke::Sites::table(chain);
        match self {
            Contract::Registry => zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == chain).and_then(|r| crate::key::Address::parse(r.registry)),
            Contract::Revocations => sites.revocations.map(crate::key::Address),
            Contract::Book => sites.book.map(crate::key::Address),
        }
    }
}

pub type Verdicts = Vec<(Contract, crate::chainx::Checked)>;

pub fn check_contracts(c: &zikaron_seal::ground::Chain, nodes: &[String]) -> Verdicts {
    crate::chainpages::each(&Contract::ALL, |k| match k.at(c) {
        Some(at) => crate::chainx::contract_check(c.chain_id, &at, nodes, k.pin()),
        None => crate::chainx::Checked::NoContract,
    })
}

fn chain_said(served: &str) -> String {
    let bare = served.trim().strip_prefix("0x").unwrap_or(served.trim());
    u64::from_str_radix(bare, 16).map(|n| n.to_string()).unwrap_or_else(|_| served.to_string())
}

pub fn verdict_word(x: &crate::chainx::Checked) -> Option<String> {
    use crate::chainx::Checked;
    use crate::lang::{fill1, t, Key};
    match x {
        Checked::Pass(_) => None,
        Checked::NoContract => Some(t(Key::CheckNoContract).to_string()),
        Checked::NotPinned => Some(t(Key::CheckNotPinned).to_string()),
        Checked::OtherChain(said) => Some(fill1(Key::CheckOtherChain, &chain_said(said))),
        Checked::Down(_) => Some(t(Key::CheckDown).to_string()),
    }
}

pub fn verdict_kind(x: &crate::chainx::Checked) -> &'static str {
    use crate::chainx::Checked;
    match x {
        Checked::Pass(_) => "pass",
        Checked::NoContract => "noContract",
        Checked::NotPinned => "notPinned",
        Checked::OtherChain(_) => "otherChain",
        Checked::Down(_) => "down",
    }
}

pub fn served_chain(x: &crate::chainx::Checked) -> Option<u64> {
    match x {
        crate::chainx::Checked::OtherChain(said) => chain_said(said).parse().ok(),
        _ => None,
    }
}

pub fn said_of(v: &Verdicts) -> Option<(crate::fault::Known, String)> {
    use crate::chainx::Checked;
    use crate::fault::Known;
    let failed: Vec<&(Contract, Checked)> = v.iter().filter(|(_, x)| !x.passed()).collect();
    if failed.is_empty() {
        return None;
    }
    if failed.iter().all(|(_, x)| matches!(x, Checked::Down(_) | Checked::OtherChain(_))) {
        let one = failed.iter().map(|(_, x)| x).find(|x| matches!(x, Checked::OtherChain(_))).unwrap_or(&failed[0].1);
        return Some((Known::Unreachable, verdict_word(one).unwrap_or_default()));
    }
    let words: Vec<(String, String)> = failed.iter().filter_map(|(k, x)| verdict_word(x).map(|w| (crate::lang::t(k.label()).to_string(), w))).collect();
    Some((Known::ContractCheck, crate::chainpages::said(&words).unwrap_or_default()))
}

pub fn check_said(v: &Verdicts) -> Option<crate::fault::Fault> {
    let (known, _) = said_of(v)?;
    let f = crate::fault::Fault::known(known, crate::lang::both_of(|| said_of(v).map(|(_, w)| w).unwrap_or_default()));
    let other = v.iter().any(|(_, x)| matches!(x, crate::chainx::Checked::OtherChain(_)));
    Some(if known == crate::fault::Known::Unreachable && other { f.worded(Some(crate::lang::Key::FaultWhatWrongChain), Some(crate::lang::Key::FaultNextWrongChain)) } else { f })
}

pub fn prefilled(k: Contract, typed_chain: &str) -> String {
    let home = crate::deploy::of_kind(crate::deploy::Kind::Wizard).next().map_or(1, |d| d.chain_id);
    typed_chain.trim().parse::<u64>().ok().and_then(|c| k.table(c)).or_else(|| k.table(home)).map(|a| a.hex()).unwrap_or_default()
}

pub fn refill(cells: &mut [String], was_chain: &str) {
    let now = cells.get(crate::chainpages::CHAIN).cloned().unwrap_or_default();
    for (i, k) in Contract::ALL.iter().enumerate() {
        if let Some(cell) = cells.get_mut(crate::chainpages::CONTRACTS + i) {
            if cell.trim() == prefilled(*k, was_chain) {
                *cell = prefilled(*k, &now);
            }
        }
    }
}

pub fn log_index_for(chain: &str, registry: &str, nodes: &str) -> String {
    let Some(row) = crate::deploy::of_chain(chain.trim().parse::<u64>().ok(), crate::key::Address::parse(registry)) else { return String::new() };
    let nodes: Vec<String> = nodes.split_whitespace().filter(|u| zikaron_net::parse(u).is_some()).map(str::to_string).collect();
    if !nodes.is_empty() && !zikaron_anchor::deploy::keeps_its_nodes(row.chain_id, &row.registry_address().0, &nodes) {
        return String::new();
    }
    row.log_indexes.join(" ")
}

pub fn index_prefilled(cells: &[String]) -> String {
    use crate::chainpages as cp;
    let cell = |i: usize| cells.get(i).map(String::as_str).unwrap_or("");
    log_index_for(cell(cp::CHAIN), cell(cp::CONTRACTS), cell(cp::NODES))
}

pub fn index_preset_in(cells: &[String]) -> bool {
    use crate::chainpages as cp;
    let cell = |i: usize| cells.get(i).map(String::as_str).unwrap_or("");
    let (Ok(chain), Some(registry)) = (cell(cp::CHAIN).trim().parse::<u64>(), crate::key::Address::parse(cell(cp::CONTRACTS))) else { return false };
    cell(cp::INDEXES).split_whitespace().any(|x| zikaron_anchor::deploy::preset_index(chain, &registry.0, x).is_some())
}

pub fn index_spelled(chain: u64, registry: &[u8; 20], url: String) -> String {
    zikaron_anchor::deploy::preset_index(chain, registry, &url).map_or(url, str::to_string)
}

fn holds_index(c: &zikaron_seal::ground::Chain, preset: &str) -> bool {
    c.log_indexes.iter().any(|x| zikaron_anchor::deploy::preset_index(c.chain_id, &c.registry, x) == Some(preset))
}

pub fn index_edited(cells: &[String]) -> bool {
    cells.get(crate::chainpages::INDEXES).is_some_and(|x| x.trim() != index_prefilled(cells))
}

pub fn preset_cells(d: &crate::deploy::Deployment) -> Vec<String> {
    let mut cells = vec![crate::lang::t(d.label).to_string(), d.chain_id.to_string(), d.from_block.to_string(), d.nodes.join("\n"), String::new(), d.log_indexes.join(" ")];
    cells.extend(Contract::ALL.iter().map(|k| k.table(d.chain_id).map(|a| a.hex()).unwrap_or_default()));
    cells
}

static ROW_NODES: std::sync::Mutex<Vec<(u64, Vec<String>)>> = std::sync::Mutex::new(Vec::new());

pub fn set_row_nodes(chain: u64, nodes: Option<Vec<String>>) {
    let mut held = ROW_NODES.lock().unwrap_or_else(|e| e.into_inner());
    held.retain(|(c, _)| *c != chain);
    if let Some(n) = nodes {
        held.push((chain, n));
    }
}

pub fn row_nodes(d: &crate::deploy::Deployment) -> Vec<String> {
    let held = ROW_NODES.lock().unwrap_or_else(|e| e.into_inner());
    match held.iter().find(|(c, _)| *c == d.chain_id) {
        Some((_, n)) => n.clone(),
        None => d.nodes.iter().map(|u| u.to_string()).collect(),
    }
}

pub fn row_watch(d: &crate::deploy::Deployment) -> zikaron_seal::ground::Chain {
    zikaron_seal::ground::Chain {
        nodes: row_nodes(d),
        revocations: Contract::Revocations.table(d.chain_id).map(|a| a.0),
        book: Contract::Book.table(d.chain_id).map(|a| a.0),
        ..zikaron_seal::ground::Chain::new(d.chain_id, zikaron_seal::ground::Standing::Watch, d.registry_address().0, d.from_block)
    }
}

pub fn laid_untouched(c: &zikaron_seal::ground::Chain) -> bool {
    crate::deploy::KNOWN.iter().flat_map(crate::deploy::watched_beside).find(|d| d.chain_id == c.chain_id).is_some_and(|d| {
        let mut laid = row_watch(d);
        seed_log_indexes(&mut laid);
        mark_nodes(&mut laid);
        *c == laid
    })
}

pub fn seed_log_indexes(c: &mut zikaron_seal::ground::Chain) -> bool {
    let Some(row) = crate::deploy::of_chain(Some(c.chain_id), Some(crate::key::Address(c.registry))) else { return false };
    if !zikaron_anchor::deploy::keeps_its_nodes(c.chain_id, &c.registry, &c.nodes) {
        return false;
    }
    let mut changed = false;
    for u in row.log_indexes {
        if c.log_indexes_seeded.iter().any(|x| x == u) {
            continue;
        }
        if !holds_index(c, u) {
            c.log_indexes.push(u.to_string());
        }
        c.log_indexes_seeded.push(u.to_string());
        changed = true;
    }
    changed
}

pub fn mark_nodes(c: &mut zikaron_seal::ground::Chain) {
    let Some(row) = crate::deploy::of_chain(Some(c.chain_id), Some(crate::key::Address(c.registry))) else { return };
    for u in row.nodes {
        if !c.nodes_seeded.iter().any(|x| x == u) {
            c.nodes_seeded.push(u.to_string());
        }
    }
}

pub fn renew_nodes(c: &mut zikaron_seal::ground::Chain) -> bool {
    let Some(row) = crate::deploy::of_chain(Some(c.chain_id), Some(crate::key::Address(c.registry))) else { return false };
    let as_given = zikaron_anchor::deploy::shipped(c.chain_id, &c.registry, &c.nodes) && c.nodes_seeded.iter().all(|u| c.nodes.contains(u));
    if !as_given {
        return false;
    }
    c.nodes = row_nodes(row);
    c.nodes_seeded.clear();
    mark_nodes(c);
    true
}

fn mark_indexes(c: &mut zikaron_seal::ground::Chain, all: bool) {
    let Some(row) = crate::deploy::of_chain(Some(c.chain_id), Some(crate::key::Address(c.registry))) else { return };
    for u in row.log_indexes {
        if (all || holds_index(c, u)) && !c.log_indexes_seeded.iter().any(|x| x == u) {
            c.log_indexes_seeded.push(u.to_string());
        }
    }
}

pub fn index_listed(c: &mut zikaron_seal::ground::Chain) {
    mark_indexes(c, false);
}

pub fn index_offered(c: &mut zikaron_seal::ground::Chain, cleared: bool) {
    let shown = cleared || zikaron_anchor::deploy::keeps_its_nodes(c.chain_id, &c.registry, &c.nodes);
    mark_indexes(c, shown);
}

pub fn index_cleared(c: &zikaron_seal::ground::Chain) -> bool {
    crate::deploy::of_chain(Some(c.chain_id), Some(crate::key::Address(c.registry))).is_some_and(|row| row.log_indexes.iter().any(|u| c.log_indexes_seeded.iter().any(|x| x == u) && !holds_index(c, u)))
}

pub fn online(v: &Verdicts) -> bool {
    v.iter().any(|(k, x)| *k == Contract::Registry && x.passed())
}

pub fn chain_before_add(shell: &crate::shell::Shell, chain: u64) -> crate::chainpages::Next {
    let _ = (shell, chain);
    crate::chainpages::Next::Save
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetPick {
    Main,
    Custom,
    Test,
}

impl NetPick {
    pub fn of_name(name: &str) -> NetPick {
        if name == crate::deploy::CUSTOM {
            NetPick::Custom
        } else if crate::deploy::is_test_row(name) {
            NetPick::Test
        } else {
            NetPick::Main
        }
    }

    pub fn of_chain(chain: u64) -> NetPick {
        if crate::deploy::of_kind(crate::deploy::Kind::Wizard).any(|d| d.chain_id == chain) {
            NetPick::Main
        } else {
            NetPick::Custom
        }
    }

    pub fn shown(self) -> String {
        match self {
            NetPick::Main => match crate::deploy::of_kind(crate::deploy::Kind::Wizard).next() {
                Some(head) => std::iter::once(head).chain(crate::deploy::watched_beside(head)).map(|d| crate::lang::t(d.label)).collect::<Vec<_>>().join("/"),
                None => crate::lang::t(crate::lang::Key::DeployMainnet).to_string(),
            },
            NetPick::Custom => crate::lang::t(crate::lang::Key::U3Custom).to_string(),
            NetPick::Test => crate::lang::t(crate::deploy::test_row().map_or(crate::lang::Key::ChainTagTest, |d| d.label)).to_string(),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            NetPick::Main => crate::deploy::of_kind(crate::deploy::Kind::Wizard).next().map_or(crate::deploy::DEFAULT, |d| d.name),
            NetPick::Custom => crate::deploy::CUSTOM,
            NetPick::Test => crate::deploy::test_row().map_or(crate::deploy::DEFAULT, |d| d.name),
        }
    }
}

pub fn net_pick(settings: Option<&crate::settings::Settings>, pending: Option<&str>, chosen: &str) -> NetPick {
    if let Some(p) = pending {
        return NetPick::of_name(p);
    }
    match settings.and_then(|s| s.chain_id().map(|c| (c, s.test_mode()))) {
        Some((_, true)) => NetPick::Test,
        Some((c, false)) => NetPick::of_chain(c),
        None => NetPick::of_name(chosen),
    }
}

pub const DEPLOY_DEFAULT: &str = "mainnet";

pub const DEPLOY_CODE_HASH: &str = zikaron_anchor::deploy::CODE_HASH;

#[cfg(test)]
mod deploy_own {
    use crate::deploy::{named, KNOWN};

    #[test]
    fn the_revocation_contract_stands_on_the_rows_that_deploy_it() {
        for d in KNOWN {
            assert_eq!(d.own, zikaron_anchor::revoke::row(d.chain_id), "{}", d.name);
        }
        let sepolia = named("sepolia").and_then(|d| d.own).expect("Sepolia's row names the revocation contract");
        assert_eq!((sepolia.at, sepolia.from_block), ("0x506E536d4b463f48BB053Fe7C3DF265BC21B02Fe", 12_101_379));
        for (name, block) in [("mainnet", 26_387_028), ("arbitrum-one", 523_089_554), ("op-mainnet", 159_372_720)] {
            let r = named(name).and_then(|d| d.own).unwrap_or_else(|| panic!("{name}'s row names the revocation contract"));
            assert_eq!((r.at, r.from_block), ("0x0Af771f809358FcC2afd13Bdff98fb7cd6c9Fe42", block), "{name}");
        }
    }

    #[test]
    fn the_prefilled_contracts_follow_the_chain_typed_and_keep_a_cell_the_user_changed() {
        use crate::chainpages::{blank, CHAIN, CONTRACTS};
        let row = |id: u64| zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == id).map(|r| r.registry.to_ascii_lowercase()).expect("a deployed row");
        let own = |name: &str| named(name).and_then(|d| d.own).map(|o| o.at.to_ascii_lowercase()).expect("a revocation contract");
        let pair = |cells: &[String]| (cells[CONTRACTS].to_ascii_lowercase(), cells[CONTRACTS + 1].to_ascii_lowercase());
        let defaults: Vec<String> = super::Contract::ALL.iter().map(|k| super::prefilled(*k, "")).collect();
        let mut cells = blank(&defaults);
        assert_eq!(pair(&cells), (row(1), own("mainnet")), "an empty chain cell: the wizard's row");
        let typed = |cells: &mut Vec<String>, text: &str| {
            for n in 1..=text.len() {
                let was = cells[CHAIN].clone();
                cells[CHAIN] = text[..n].to_string();
                super::refill(cells, &was);
            }
        };
        typed(&mut cells, "11155111");
        assert_eq!(pair(&cells), (row(11_155_111), own("sepolia")), "Sepolia typed key by key: Sepolia's pair");
        let mut kept = blank(&defaults);
        kept[CONTRACTS + 1] = "0x00000000000000000000000000000000000000aa".to_string();
        typed(&mut kept, "11155111");
        assert_eq!(pair(&kept), (row(11_155_111), "0x00000000000000000000000000000000000000aa".to_string()), "a cell the user changed stays as the user left it");
        let mut off = blank(&defaults);
        typed(&mut off, "424242");
        assert_eq!(pair(&off), (row(1), own("mainnet")), "a chain off the table keeps the wizard's row");
        let was = cells[CHAIN].clone();
        cells[CHAIN].clear();
        super::refill(&mut cells, &was);
        assert_eq!(pair(&cells), (row(1), own("mainnet")), "the chain cleared: back to the wizard's row");
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnStep {
    Network,
    Genesis,
    Gas,
}

impl OwnStep {
    pub fn title(self) -> crate::lang::Key {
        match self {
            OwnStep::Network => crate::lang::Key::SetChain,
            OwnStep::Gas => crate::lang::Key::WizGasTitle,
            OwnStep::Genesis => crate::lang::Key::WizGenesisTitle,
        }
    }

    pub fn deferrable(self, _role: crate::roles::Role) -> bool {
        match self {
            OwnStep::Network => false,
            OwnStep::Gas | OwnStep::Genesis => true,
        }
    }

    pub fn opens(self, role: crate::roles::Role) -> bool {
        self == OwnStep::Genesis && role == crate::roles::Role::Author
    }
}

pub const WALK: [crate::steps::Step; 6] = [
    crate::steps::Step::Pin,
    crate::steps::Step::Key,
    crate::steps::Step::Own(OwnStep::Network),
    crate::steps::Step::Own(OwnStep::Genesis),
    crate::steps::Step::Own(OwnStep::Gas),
    crate::steps::Step::Backup,
];

#[allow(non_upper_case_globals)]
impl crate::steps::Step {
    pub const Network: crate::steps::Step = crate::steps::Step::Own(OwnStep::Network);
    pub const Genesis: crate::steps::Step = crate::steps::Step::Own(OwnStep::Genesis);
    pub const Gas: crate::steps::Step = crate::steps::Step::Own(OwnStep::Gas);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OwnProgress {
    pub network: bool,
    pub gas: bool,
    pub genesis: bool,
}

impl OwnProgress {
    pub fn of(shell: &crate::shell::Shell) -> OwnProgress {
        OwnProgress {
            network: shell.machine.network.is_some(),
            gas: matches!(shell.chain_reading(), Ok(Some(crate::task::Done::Chain { gas_wei: Some(w), .. })) if *w > 0),
            genesis: shell.rooted,
        }
    }

    pub fn done(&self, s: OwnStep) -> bool {
        match s {
            OwnStep::Network => self.network,
            OwnStep::Gas => self.gas,
            OwnStep::Genesis => self.genesis,
        }
    }
}

pub const ASKS_OUT: &str = "ZIKARON_ASKS_OUT";

pub const ASKS_CAP_BYTES: u64 = 8 << 20;

static ASKS_TOLD: std::sync::OnceLock<fn(&crate::lang::Words)> = std::sync::OnceLock::new();

pub fn tell_asks_later(f: fn(&crate::lang::Words)) {
    let _ = ASKS_TOLD.set(f);
}

pub fn asks_out() {
    static ON: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ON.get_or_init(|| {
        let Some(at) = std::env::var_os(ASKS_OUT).filter(|v| !v.is_empty()).map(std::path::PathBuf::from) else { return };
        let turn = std::sync::Mutex::new(());
        let said = std::sync::atomic::AtomicBool::new(false);
        zikaron_anchor::rpc::watch_asks(move |a| {
            let line = asks_line(a);
            let _one = turn.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(why) = append_ask(&at, &line) {
                if !said.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    let path = at.display().to_string();
                    let told = crate::lang::both_of(|| {
                        let why = match &why {
                            Unwritten::Full => crate::lang::fill1(crate::lang::Key::AsksOutFull, &ASKS_CAP_BYTES.to_string()),
                            Unwritten::Io(e) => e.clone(),
                        };
                        crate::lang::fill2(crate::lang::Key::AsksOutUnwritable, &path, &why)
                    });
                    match ASKS_TOLD.get() {
                        Some(f) => f(&told),
                        None => eprintln!("{}", told.spoken()),
                    }
                }
            }
        });
    });
}

pub fn node_digest(place: &str) -> String {
    zikaron::hexfmt::encode(&zikaron::cryptox::sha256(place.as_bytes())).trim_start_matches("0x").to_string()
}

pub fn asks_line(a: &zikaron_anchor::rpc::Asked<'_>) -> Vec<u8> {
    use zikaron::json::Value;
    use zikaron_anchor::rpc::Ended;
    let ms = |d: std::time::Duration| Value::Int(u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    let mut row: Vec<(&str, Value)> = vec![
        ("at", ms(a.at.duration_since(std::time::UNIX_EPOCH).unwrap_or_default())),
        ("pid", Value::Int(u64::from(std::process::id()))),
        ("node", Value::Str(node_digest(a.place))),
        ("lane", Value::Str(a.lane.word().to_string())),
        ("method", Value::Str(a.method.to_string())),
        ("from", a.from.clone()),
        ("to", a.to.clone()),
        ("ms", ms(a.took)),
    ];
    if !a.methods.is_empty() {
        let mut methods: Vec<&str> = a.methods.to_vec();
        methods.sort_unstable();
        methods.dedup();
        row.push(("batch", Value::Int(a.methods.len() as u64)));
        row.push(("methods", Value::Arr(methods.into_iter().map(|m| Value::Str(m.to_string())).collect())));
    }
    let (word, extra): (&str, Vec<(&str, Value)>) = match &a.ended {
        Ended::Answered { logs, bytes } => ("answered", vec![("logs", logs.map_or(Value::Null, |n| Value::Int(n as u64))), ("bytes", Value::Int(*bytes as u64))]),
        Ended::Rejected(words) => ("rejected", vec![("words", Value::Str((*words).to_string()))]),
        Ended::Deadline => ("deadline", Vec::new()),
        Ended::Closed => ("closed", Vec::new()),
        Ended::Status(code) => ("status", vec![("status", Value::Int(u64::from(*code)))]),
        Ended::Broke(kind) => ("broke", vec![("kind", Value::Str((*kind).to_string()))]),
        Ended::Unserved => ("unserved", Vec::new()),
        Ended::Contradiction => ("contradiction", Vec::new()),
    };
    row.push(("ended", Value::Str(word.to_string())));
    row.extend(extra);
    let mut line = zikaron::json::canon_bytes(&Value::Obj(row.into_iter().map(|(k, v)| (k.to_string(), v)).collect()));
    line.push(b'\n');
    line
}

enum Unwritten {
    Full,
    Io(String),
}

fn append_ask(at: &std::path::Path, line: &[u8]) -> Result<(), Unwritten> {
    use std::io::Write;
    let io = |e: std::io::Error| Unwritten::Io(e.to_string());
    let open = || std::fs::OpenOptions::new().append(true).open(at);
    let mut f = match open() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            zikaron_os::owner_only(zikaron_os::Options::new().write(true).create(true)).open(at).map_err(io)?;
            open().map_err(io)?
        }
        other => other.map_err(io)?,
    };
    let size = f.metadata().map_err(io)?.len();
    if size + line.len() as u64 > ASKS_CAP_BYTES {
        return Err(Unwritten::Full);
    }
    f.write_all(line).map_err(io)
}
