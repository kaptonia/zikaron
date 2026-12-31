use super::words::{appearance_label, id_kind_key, id_name, id_seat_key, id_seat_row_key, label_human, proxy_label, size_say, zone_label};
use super::{b, details, list, marked, obj, opt, s, shade, short, state, text, width, Mark, PillTone, Seen, Val};
use crate::firstrun::{Author, Grantee};
use crate::lang::{fill1, fill2, t, Key};
use crate::roles::Role;
use crate::task::{Done, Kind};
use crate::trace::{self, Sink};
use crate::update::{shown, Phase};
use zikaron::json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpdatePress {
    Check,
    Fetch,
    Open,
    Cancel,
    AutoCheck(bool),
    AutoFetch(bool),
    Small(bool),
}

pub struct UpdateRow {
    pub lead: Option<Mark>,
    pub line: String,
    pub small: String,
    pub bar: Option<f32>,
    pub key: Option<(Key, UpdatePress, bool)>,
}

pub struct UpdateTurn {
    pub title: &'static str,
    pub sub: &'static str,
    pub on: bool,
    pub enabled: bool,
    pub press: UpdatePress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Step(crate::nav::Step),
    Backup,
    Network,
    Fetch,
}

fn rank_of(s: zikaron_seal::ground::Standing) -> u8 {
    match s {
        zikaron_seal::ground::Standing::Write => 0,
        zikaron_seal::ground::Standing::Earlier => 1,
        zikaron_seal::ground::Standing::Watch => 2,
    }
}

pub fn service_label(base: &str) -> Key {
    use zikaron_anchor::rest::Service;
    match zikaron_anchor::rest::base_of(base).map(|t| Service::of(&t.host)) {
        Ok(Service::Etherscan) => Key::NetSvcEtherscan,
        Ok(Service::Blockscout) => Key::NetSvcBlockscout,
        _ => Key::NetSvcLike,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileBackup {
    There,
    NoPlace,
    Gone,
    Never,
}

pub fn file_backup(b: &crate::identity::BackupSeen) -> FileBackup {
    match (b.at == crate::identity::NO_BACKUP_AT, b.marked, b.exists && b.opens) {
        (false, _, true) => FileBackup::There,
        (false, _, false) => FileBackup::Gone,
        (true, true, _) => FileBackup::NoPlace,
        (true, false, _) => FileBackup::Never,
    }
}

pub struct Keys {
    pub name: String,
    pub sub: String,
    pub addr: Option<String>,
    pub addr_why: &'static str,
    pub unseated: bool,
    pub current: bool,
    pub has_words: bool,
    pub can_sign: bool,
    pub backed: (Mark, String),
    pub backup_at: (Mark, String),
    pub this_primary: bool,
    pub primary_name: String,
    pub count: usize,
    pub details: Vec<(&'static str, Val)>,
}

impl Keys {
    pub fn backed_fact(&self) -> (bool, &str) {
        if self.backup_at.0 == Mark::Bad {
            (false, &self.backup_at.1)
        } else {
            (self.backed.0 == Mark::Ok, &self.backed.1)
        }
    }
}

pub struct Data {
    pub head: String,
    pub held: bool,
    pub entries: Option<String>,
    pub reconciled: Option<String>,
    pub backup: (bool, String),
    pub usage: String,
    pub over: bool,
    pub strays: Option<String>,
    pub root: Option<String>,
    pub on_chain: bool,
    pub details: Vec<(&'static str, Val)>,
}

pub struct BridgeKey {
    pub to: u64,
    pub title: String,
    pub open: bool,
    pub why: String,
}

fn state_said(seen: &Seen<'_>, r: &crate::bridge::Row) -> String {
    use zikaron_ethbridge::judge::State;
    if let Some(f) = &r.unread {
        let why = match f.which() {
            Some(crate::fault::Known::BridgeUnread) => f.shown(),
            _ => f.line(),
        };
        return fill1(Key::BridgeUnreadNow, &why);
    }
    let to = seen.chain_label(r.flow.to);
    match r.state {
        State::Signing => t(Key::BridgeSigning).to_string(),
        State::Sent => t(Key::BridgeSent).to_string(),
        State::Arriving => t(Key::BridgeArriving).to_string(),
        State::Late => t(Key::BridgeLate).to_string(),
        State::Unfinished => fill1(Key::BridgeUnfinished, &to),
        State::Failed => fill1(Key::BridgeFailed, &to),
    }
}

impl<'a> Seen<'a> {
    pub fn bridge_shown(&self) -> Option<&'a crate::bridge::Shown> {
        let home = self.shell.home.as_ref()?;
        self.shell.bridge.as_ref().filter(|b| b.home == home.root())
    }
}

impl Seen<'_> {
    pub fn own_chain_ids(&self) -> Vec<(u64, (String, String), u8)> {
        self.shell
            .settings
            .chains
            .iter()
            .map(|c| {
                let called = crate::readnets::called(c.chain_id, c.name.as_deref());
                (c.chain_id, (called.head().to_string(), called.sub().to_string()), rank_of(c.standing))
            })
            .collect()
    }

    pub fn own_chain_fixed(&self, chain: u64) -> bool {
        self.shell.settings.test_mode() && crate::deploy::listed(chain)
    }

    pub fn own_chain_tag(&self, chain: u64) -> Option<(String, PillTone)> {
        let c = self.shell.settings.chain(chain)?;
        match c.standing {
            zikaron_seal::ground::Standing::Write if self.shell.settings.test_mode() => Some((t(Key::ChainTagTest).to_string(), PillTone::Warn)),
            zikaron_seal::ground::Standing::Write => Some((t(Key::ChainTagWrite).to_string(), PillTone::Blue)),
            zikaron_seal::ground::Standing::Earlier => Some((t(Key::ChainTagEarlier).to_string(), PillTone::Grey)),
            zikaron_seal::ground::Standing::Watch => None,
        }
    }

    pub fn own_chain_online(&self, chain: u64) -> Option<(String, PillTone, bool)> {
        use crate::chainx::Checked;
        let (_, v) = self.shell.chain_reads.iter().find(|(c, _)| *c == chain)?;
        let (_, reg) = v.iter().find(|(k, _)| *k == crate::own::Contract::Registry)?;
        let up = crate::own::online(v);
        let (words, tone) = match reg {
            Checked::Pass(1) => (t(Key::SetSingleSource).to_string(), PillTone::Warn),
            Checked::Pass(n) => (fill1(Key::SetAgreed, &n.to_string()), PillTone::Ok),
            Checked::Down(_) | Checked::OtherChain(_) => (t(Key::BadgeDown).to_string(), PillTone::Bad),
            Checked::NoContract => (t(Key::CheckNoContract).to_string(), PillTone::Bad),
            Checked::NotPinned => (t(Key::CheckNotPinned).to_string(), PillTone::Bad),
        };
        Some((words, tone, up))
    }

    pub fn own_chain_nodes(&self, chain: u64) -> Vec<String> {
        self.shell.settings.chain(chain).map(|c| c.nodes.clone()).unwrap_or_default()
    }

    pub fn own_chain_log_indexes(&self, chain: u64) -> Vec<(String, bool)> {
        self.shell.settings.chain(chain).map(|c| c.log_indexes.iter().map(|u| (u.clone(), crate::chainx::log_index_in_use(c, u))).collect()).unwrap_or_default()
    }

    pub fn own_chain_rest(&self, chain: u64) -> Option<Vec<(String, String, String)>> {
        if !self.shell.settings.rest_on {
            return None;
        }
        let c = self.shell.settings.chain(chain)?;
        Some(c.rest.iter().map(|b| (b.clone(), self.shell.rest_key_said(b), t(service_label(b)).to_string())).collect())
    }

    pub fn own_chain_registry(&self, chain: u64) -> Vec<(String, String)> {
        self.shell.settings.chain(chain).map(|c| vec![(t(Key::SetRegistry).to_string(), zikaron::hexfmt::encode(&c.registry))]).unwrap_or_default()
    }

    pub fn own_chain_removable(&self, chain: u64) -> Result<(), String> {
        match self.shell.settings.chain(chain).map(|c| c.standing) {
            Some(zikaron_seal::ground::Standing::Watch) if self.shell.settings.test_mode() && crate::deploy::in_test_set(chain) => Err(t(Key::FaultWhatTestModeFixed).to_string()),
            Some(zikaron_seal::ground::Standing::Watch) => Ok(()),
            Some(_) => Err(t(Key::FaultWhatChainKept).to_string()),
            None => Err(String::new()),
        }
    }

    pub fn own_chain_node_refused(&self, chain: u64, typed: &str, nodes: &[String]) -> Option<String> {
        let text = typed.trim();
        if text.is_empty() {
            return Some(String::new());
        }
        if text.chars().any(char::is_whitespace) {
            return Some(t(Key::NetRpcSpace).to_string());
        }
        let text = text.strip_prefix(&format!("{chain}=")).unwrap_or(text);
        let e = match crate::chainx::typed(&format!("{chain}={text}")) {
            Ok(e) => e,
            Err(w) => return Some(w),
        };
        nodes.iter().any(|u| crate::chainx::typed(&format!("{chain}={u}")).is_ok_and(|x| x == e)).then(|| t(Key::NetRpcListed).to_string())
    }

    pub fn own_chain_rest_refused(&self, chain: u64, base: &str, key: &crate::secret::Secret) -> Option<(bool, String)> {
        if base.is_empty() {
            return Some((false, String::new()));
        }
        let f = crate::action::add_refused(self.shell, chain, base, key.expose())?;
        let keyed = zikaron_anchor::rest::base_of(base).is_ok() && f.which() == Some(crate::fault::Known::SettingsShape);
        let said = if keyed && key.expose().trim().is_empty() {
            ""
        } else if keyed {
            t(Key::NetRestKeySpaces)
        } else if f.human() == t(Key::FaultWhatSettingsShape) && !f.tail().is_empty() {
            f.tail()
        } else {
            f.human()
        };
        Some((keyed, said.to_string()))
    }

    pub fn own_chain_contracts(&self) -> Vec<(String, String)> {
        crate::own::Contract::ALL.iter().map(|k| (t(k.label()).to_string(), crate::own::prefilled(*k, ""))).collect()
    }

    pub fn own_chain_presets(&self) -> Vec<(String, Vec<String>)> {
        crate::deploy::of_kind(crate::deploy::Kind::Preset)
            .filter(|d| !self.own_chain_fixed(d.chain_id) && self.shell.settings.chain(d.chain_id).is_none())
            .map(|d| (t(d.label).to_string(), crate::own::preset_cells(d)))
            .collect()
    }

    pub fn own_chain_record(&self, chain: u64) -> Option<Vec<String>> {
        let c = self.shell.settings.chain(chain)?;
        let mut cells = vec![c.name.clone().unwrap_or_default(), c.chain_id.to_string(), c.from_block.to_string(), c.nodes.join("\n"), c.rest.join(" "), c.log_indexes.join(" ")];
        cells.extend(crate::own::Contract::ALL.iter().map(|k| k.at(c).map(|a| zikaron::hexfmt::encode(&a)).unwrap_or_default()));
        Some(cells)
    }

    pub fn own_chain_said_by(&self, chain: &str, registry: &str, from_block: &str) -> Vec<String> {
        let c = chain.trim().parse::<u64>().ok();
        let mut cells = vec![String::new(), chain.to_string(), from_block.to_string(), String::new(), String::new(), String::new(), registry.to_string()];
        let home = crate::deploy::of_kind(crate::deploy::Kind::Wizard).next().map_or(1, |d| d.chain_id);
        cells.extend(crate::own::Contract::ALL.iter().skip(1).map(|k| c.and_then(|c| k.table(c)).or_else(|| k.table(home)).map(|a| a.hex()).unwrap_or_default()));
        cells[crate::chainpages::INDEXES] = crate::own::index_prefilled(&cells);
        cells
    }

    pub fn own_chain_judged(&self, cells: &[String]) -> Option<Vec<Option<String>>> {
        let j = self.shell.chain_check.as_ref().filter(|j| j.stands(cells))?;
        Some(j.each.iter().map(|(_, x)| crate::own::verdict_word(x)).collect())
    }

    pub fn own_chain_said(&self, cells: &[String]) -> Option<String> {
        let j = self.shell.chain_check.as_ref().filter(|j| j.stands(cells))?;
        crate::own::said_of(&j.each).map(|(_, w)| w)
    }

    pub fn own_chain_checking(&self) -> bool {
        self.shell.tasks.in_flight(crate::task::Kind::ChainCheck)
    }

    pub fn own_chain_landed(&self, cells: &[String]) -> bool {
        let passed = self.own_chain_judged(cells).is_some_and(|v| v.iter().all(Option::is_none));
        let chain = cells.get(crate::chainpages::CHAIN).and_then(|c| c.trim().parse::<u64>().ok());
        passed && chain.is_some_and(|c| self.shell.settings.chain(c).is_some())
    }

    pub fn own_chain_wanted(&self, cells: &[String]) -> Vec<usize> {
        let mut want = vec![crate::chainpages::CHAIN, crate::chainpages::FROM, crate::chainpages::NODES];
        want.extend((0..crate::own::Contract::ALL.len()).map(|k| crate::chainpages::CONTRACTS + k));
        want.into_iter().filter(|i| cells.get(*i).is_none_or(|c| c.trim().is_empty())).collect()
    }

    pub fn own_chain_cell_of(&self, f: &crate::fault::Fault, cells: &[String]) -> Option<(usize, String)> {
        use crate::chainpages as cp;
        let cell = |i: usize| cells.get(i).map(String::as_str).unwrap_or("");
        let said = |f: &crate::fault::Fault| if f.tail().is_empty() { f.human().to_string() } else { f.tail().to_string() };
        if let Err(e) = crate::fault::whole_within_ceiling(cell(cp::CHAIN), Key::Tail024) {
            return Some((cp::CHAIN, said(&e)));
        }
        if let Err(e) = crate::fault::whole_within_ceiling(cell(cp::FROM), Key::Tail025) {
            return Some((cp::FROM, said(&e)));
        }
        for k in 0..crate::own::Contract::ALL.len() {
            if crate::key::Address::parse(cell(cp::CONTRACTS + k)).is_none() {
                return Some((cp::CONTRACTS + k, said(f)));
            }
        }
        if cell(cp::NODES).split_whitespace().any(|u| zikaron_net::parse(u).is_none()) {
            return Some((cp::NODES, said(f)));
        }
        let chain = cell(cp::CHAIN).trim().parse::<u64>().unwrap_or_default();
        if let Some(e) = cell(cp::INDEXES).split_whitespace().find_map(|u| crate::action::log_index_refused(chain, u)) {
            return Some((cp::INDEXES, said(&e)));
        }
        None
    }

    pub fn own_key_rows(&self, row: Option<&crate::identity::Row>, seat: Role) -> Vec<(&'static str, Val)> {
        let mut raw = Vec::new();
        if let Some(o) = row.and_then(|r| r.office(seat)) {
            raw.push((t(Key::IdGeneration), Val::figure(o.generation.to_string())));
        }
        if let Some(p) = self.shell.anchor_public {
            raw.push((t(Key::IdPublicKey), Val::mono(zikaron::hexfmt::encode(&p))));
        }
        raw
    }

    pub fn own_details(&self, seated: bool, seat: Role) -> Vec<(&'static str, Val)> {
        vec![
            (t(Key::SignFaces), Val::mono(crate::sign::Face::ALL.iter().map(|f| f.as_str()).collect::<Vec<_>>().join(" "))),
            (
                t(Key::SignSeatDomains),
                if seated {
                    Val::mono(crate::sign::Use::all().into_iter().filter(|u| crate::sign::seat_may(seat, *u)).map(|u| u.as_str()).collect::<Vec<_>>().join(" "))
                } else {
                    Val::text(t(Key::IdSeatEmpty))
                },
            ),
        ]
    }

    pub fn own_id_middle(&self) -> Option<(&'static str, Mark, String)> {
        let s = &self.shell.settings;
        let said = match s.chain_id() {
            Some(id) => (Mark::Ok, crate::readnets::called(id, s.chain(id).and_then(|c| c.name.as_deref())).head().to_string()),
            None => (Mark::Warn, t(Key::SetNetworkNone).to_string()),
        };
        Some((t(Key::ChainTagWrite), said.0, said.1))
    }

    pub fn backup_behind(&self) -> Option<u64> {
        crate::machine::backup_behind(self.shell.machine.backup.as_ref(), self.shell.items_now)
    }

    pub fn backup_point(&self) -> (Mark, String) {
        let last = self.shell.machine.backup.as_ref();
        match (crate::firstrun::backup_point(last, self.shell.items_now, self.shell.machine.backup_failed), last) {
            (crate::firstrun::Shade::Red, _) => (Mark::Bad, t(Key::GapBackupFailed).to_string()),
            (crate::firstrun::Shade::Amber, _) => (Mark::Warn, fill1(Key::GapBackupBehind, &self.backup_behind().unwrap_or(0).to_string())),
            (crate::firstrun::Shade::Green, Some(b)) => (Mark::Ok, crate::when::when(b.at)),
            (crate::firstrun::Shade::Grey, Some(b)) => (Mark::Todo, crate::when::when(b.at)),
            _ => (Mark::Todo, t(Key::GapBackupNever).to_string()),
        }
    }

    pub fn checklist(&self) -> Vec<(Mark, &'static str, String)> {
        let key_mark = if self.shell.anchor.is_some() { Mark::Ok } else { Mark::Bad };
        let pin_mark = if self.shell.vault.absent() { Mark::Bad } else { Mark::Ok };
        let gas = self.gas_mark();
        let (backup, backup_say) = self.backup_point();
        match self.shell.settings.role {
            Role::Author => Author::ALL
                .iter()
                .map(|a| match a {
                    Author::AnchorKey => (key_mark, t(Key::PointAnchorKey), t(Key::GuideMakeKey).to_string()),
                    Author::Pin => (pin_mark, t(Key::IdPin), t(Key::GuideSetPin).to_string()),
                    Author::GasFloat => (gas.0, t(Key::PointGasFloat), gas.1.to_string()),
                    Author::Genesis => (if self.shell.rooted { Mark::Ok } else { Mark::Bad }, t(Key::WizGenesisTitle), t(Key::GuideGenesis).to_string()),
                    Author::Backup => (backup, t(Key::WizBackupTitle), backup_say.clone()),
                })
                .collect(),
            Role::Grantee => Grantee::ALL
                .iter()
                .map(|g| match g {
                    Grantee::AnchorKey => (key_mark, t(Key::PointAnchorKey), t(Key::GuideMakeKey).to_string()),
                    Grantee::Pin => (pin_mark, t(Key::IdPin), t(Key::GuideSetPin).to_string()),
                    Grantee::Endpoints => (if self.shell.endpoints.is_empty() { Mark::Bad } else { Mark::Ok }, t(Key::PointEndpoints), t(Key::GuideEndpoints).to_string()),
                    Grantee::Ready => (gas.0, t(Key::PointReady), gas.1.to_string()),
                    Grantee::Backup => (backup, t(Key::WizBackupTitle), backup_say.clone()),
                })
                .collect(),
        }
    }

    pub fn gas_mark(&self) -> (Mark, &'static str) {
        if self.shell.endpoints.is_empty() {
            return (Mark::Todo, t(Key::NoEndpointYet));
        }
        match self.chain_read() {
            Ok(Some(Done::Chain { gas_wei: Some(w), .. })) if *w > 0 => (Mark::Ok, t(Key::Done)),
            Ok(Some(Done::Chain { gas_wei: Some(_), .. })) => (Mark::Bad, t(Key::GuideGas)),
            _ => (Mark::Todo, t(Key::GuideGas)),
        }
    }

    pub fn data_content(&self) -> String {
        match self.shell.backup_carries() {
            Some((ids, items, records)) => crate::lang::filln(Key::BackupContent, &[&ids.to_string(), &items.to_string(), &records.to_string()]),
            None => t(Key::SetNotRead).to_string(),
        }
    }

    pub fn keys(&self, more: Option<String>, key_rows: Vec<(&'static str, Val)>, own: Vec<(&'static str, Val)>, registry: String) -> Keys {
        let seat = self.shell.settings.role;
        let reg = self.shell.identities.as_ref();
        let current = reg.and_then(|r| r.now()).map(|(r, _)| r);
        let unseated = self.shell.seat_unseated();
        let has_words = current.is_some_and(|r| r.kind() == crate::identity::Kind::Words);
        let created = match current.map(|r| r.created.clone()) {
            Some(ref c) if c != crate::identity::NO_CREATED => c.get(0..10).unwrap_or(c).to_string(),
            _ => t(Key::IdCreatedNone).to_string(),
        };
        let root = current.and_then(|r| r.address(seat)).or(self.shell.anchor);
        let addr = self.shell.anchor.filter(|_| !unseated).and(root).map(|a| a.hex());
        let seen = self.shell.backup_seen.as_ref();
        let file = seen.map(file_backup);
        let backed = match current {
            Some(r) => {
                let has_file = matches!(file, Some(FileBackup::There | FileBackup::NoPlace));
                let k = match (r.backed_words, has_file) {
                    (true, true) => Key::IdBackedBoth,
                    (true, false) => Key::IdBackedWords,
                    (false, true) => Key::IdBackedFile,
                    (false, false) => Key::IdNotBacked,
                };
                (if r.backed_words || has_file { Mark::Ok } else { Mark::Warn }, t(k).to_string())
            }
            None => (Mark::Todo, t(Key::SetNotRead).to_string()),
        };
        let backup_at = match file {
            Some(FileBackup::Never) => (Mark::Todo, t(Key::IdBackupNever).to_string()),
            Some(FileBackup::There) => (Mark::Ok, t(Key::IdBackupThere).to_string()),
            Some(FileBackup::NoPlace) => (Mark::Ok, t(Key::IdBackupNoPlace).to_string()),
            Some(FileBackup::Gone) => (Mark::Bad, t(Key::IdBackupGone).to_string()),
            None => (Mark::Todo, t(Key::SetNotRead).to_string()),
        };
        let primary = self.shell.primary.as_ref();
        let this_primary = match (primary, current) {
            (Some((p, _)), Some(r)) => p.eq_ignore_ascii_case(&r.id),
            _ => false,
        };
        let mut sub = match current {
            Some(_) if this_primary => format!("{} \u{b7} {}", t(id_seat_key(seat)), t(Key::IdPrimaryTag)),
            Some(r) => format!("{} \u{b7} {}", t(id_seat_key(seat)), t(id_kind_key(r.kind()))),
            None => String::new(),
        };
        if let Some(more) = current.and(more) {
            sub = if sub.is_empty() { more } else { format!("{sub} \u{b7} {more}") };
        }
        let mut raw: Vec<(&'static str, Val)> = Vec::new();
        if let Some(a) = self.shell.anchor.filter(|_| !unseated) {
            if let Some(r) = &addr {
                raw.push((t(Key::IdRoot), Val::mono(r.clone())));
            }
            raw.push((t(Key::IdAddress), Val::mono(a.hex())));
            raw.extend(key_rows);
        }
        for which in Role::ALL {
            raw.push((t(id_seat_row_key(which)), current.and_then(|r| r.address(which)).map(|a| Val::mono(a.hex())).unwrap_or_else(|| Val::text(t(Key::IdSeatEmpty)))));
        }
        if let Some(b) = seen.filter(|b| b.at != crate::identity::NO_BACKUP_AT) {
            raw.push((t(Key::IdBackupAt), Val::figure(b.at.clone())));
        }
        raw.push((t(Key::IdBackupAt), Val::text(backup_at.1.clone())));
        raw.push((t(Key::IdCreated), Val::figure(created)));
        raw.push((t(Key::IdStore), Val::text(t(Key::IdKeybox))));
        if has_words {
            raw.push((t(Key::IdPaths), Val::mono(Role::ALL.iter().map(|r| crate::family::path_text(*r)).collect::<Vec<_>>().join(" \u{b7} "))));
        }
        raw.push((t(Key::IdRegistry), Val::mono(registry)));
        raw.extend(own);
        Keys {
            name: current.map(id_name).unwrap_or_else(|| t(Key::IdNone).to_string()),
            sub,
            addr,
            addr_why: t(if unseated {
                Key::IdSeatEmpty
            } else if current.is_some() {
                Key::IdKeyMissing
            } else {
                Key::SetNoKey
            }),
            unseated,
            current: current.is_some(),
            has_words,
            can_sign: !unseated && self.shell.anchor.is_some(),
            backed,
            backup_at,
            this_primary,
            primary_name: primary.and_then(|(p, _)| reg.and_then(|r| r.find(p))).map(id_name).unwrap_or_else(|| t(Key::IdNone).to_string()),
            count: reg.map_or(0, |r| r.rows.len()),
            details: raw,
        }
    }

    pub fn data(&self) -> Data {
        let archive = self.shell.archive_now();
        let pen = if self.shell.unfetched.is_some() {
            t(Key::SetPenHeld)
        } else if !self.shell.pen_here() {
            t(Key::SetPenReadOnly)
        } else {
            t(Key::SetPenOpen)
        };
        let last = self.shell.machine.backup.as_ref();
        let behind = self.backup_behind();
        let backup = match (last, behind) {
            (Some(b), Some(n)) if n > 0 => format!("{} \u{b7} {}", crate::when::when(b.at), fill1(Key::U3EntriesCount, &n.to_string())),
            (Some(b), _) => crate::when::when(b.at),
            (None, _) => t(Key::DataBackupNever).to_string(),
        };
        let root = self.shell.home.as_ref().map(|h| h.root().display().to_string());
        let lock = match self.shell.lock.as_ref() {
            None => t(Key::HomeNoLock).to_string(),
            Some(l) => format!("{} \u{b7} {}", l.mode().as_str(), l.holder()),
        };
        let miss = self.shell.home.as_ref().map(|h| h.missing()).unwrap_or_default();
        let details = vec![
            (t(Key::SetHomeOfSeat), root.clone().map(Val::mono).unwrap_or_else(|| Val::text(t(Key::HomeNotOpen)))),
            (t(Key::DataContent), Val::text(self.data_content())),
            (t(Key::DataEncrypt), Val::figure(t(Key::DataEncryptHow).to_string())),
            (t(Key::DataBackupFile), last.map(|b| Val::mono(b.path.clone())).unwrap_or_else(|| Val::text(t(Key::SetNone)))),
            (t(Key::DataBackupHow), Val::figure(t(Key::DataBackupHowSay).to_string())),
            (t(Key::HomeWhere), Val::text(t(Key::HomeWhereNote))),
            (t(Key::HomeInstance), Val::mono(lock)),
            (t(Key::HomeMissingRooms), if miss.is_empty() { Val::text(t(Key::Nothing)) } else { Val::mono(miss.join(" ")) }),
        ];
        Data {
            head: format!("{} \u{b7} {pen}", t(Key::DataProtectOn)),
            held: self.shell.unfetched.is_some() || !self.shell.pen_here(),
            entries: archive.map(|a| a.items.to_string()),
            reconciled: self.shell.reconciled.as_ref().map(|(label, _, n)| {
                let at = self.shell.reconciled_at.map(|at| format!("{} \u{b7} ", crate::when::clock_or_day(at, crate::when::wall_secs()))).unwrap_or_default();
                format!("{at}{} \u{b7} {}", label_human(label), fill1(Key::U3EntriesCount, &n.to_string()))
            }),
            backup: (last.is_some() && !behind.is_some_and(|n| n > 0), backup),
            usage: archive.map(|a| fill2(Key::SetUsageHuman, &size_say(a.bytes), &size_say(self.shell.settings.cap_bytes))).unwrap_or_else(|| t(Key::SetNotRead).to_string()),
            over: archive.is_some_and(|a| a.bytes > self.shell.settings.cap_bytes),
            strays: archive.filter(|a| a.skipped > 0).map(|a| fill2(Key::SetStraysSay, &a.items.to_string(), &a.skipped.to_string())),
            root,
            on_chain: self.shell.unfetched.is_some() && self.shell.chain_set(),
            details,
        }
    }

    pub fn old_data(&self) -> Vec<(String, String, std::path::PathBuf)> {
        self.shell.aside.iter().map(|a| (crate::when::day(a.at), fill2(Key::OldDataRow, &a.entries.to_string(), &a.queued.to_string()), a.path.clone())).collect()
    }

    pub fn zone_said(&self) -> String {
        if crate::when::zone() == crate::when::Zone::System && !crate::when::system_read() {
            t(Key::ZoneSystemUnread).to_string()
        } else {
            fill1(Key::ZoneExample, &crate::when::when(crate::when::wall_secs()))
        }
    }

    pub fn checks_go(&self) -> Vec<Point> {
        match self.shell.settings.role {
            Role::Author => Author::ALL
                .iter()
                .map(|a| match a {
                    Author::AnchorKey => Point::Step(crate::nav::Step::Key),
                    Author::Pin => Point::Step(crate::nav::Step::Pin),
                    Author::GasFloat => Point::Step(crate::nav::Step::Gas),
                    Author::Genesis => Point::Step(crate::nav::Step::Genesis),
                    Author::Backup => Point::Backup,
                })
                .collect(),
            Role::Grantee => Grantee::ALL
                .iter()
                .map(|g| match g {
                    Grantee::AnchorKey => Point::Step(crate::nav::Step::Key),
                    Grantee::Pin => Point::Step(crate::nav::Step::Pin),
                    Grantee::Endpoints => Point::Network,
                    Grantee::Ready => Point::Step(crate::nav::Step::Gas),
                    Grantee::Backup => Point::Backup,
                })
                .collect(),
        }
    }

    pub fn about_details(&self) -> Vec<(&'static str, Val)> {
        use super::fonts::{Place, Role as FontRole};
        let fonts: Vec<String> = FontRole::ALL
            .iter()
            .map(|role| match self.shell.fonts.face(*role) {
                Some(f) => {
                    let place = t(if f.place == Place::Embedded { Key::FontEmbedded } else { Key::FontFromSystem });
                    match f.licence() {
                        Some(l) => format!("{} {} \u{b7} {} \u{b7} {place} \u{b7} {l}", role.as_str(), f.file, f.index),
                        None => format!("{} {} \u{b7} {} \u{b7} {place}", role.as_str(), f.file, f.index),
                    }
                }
                None => format!("{} {}", role.as_str(), t(Key::Missing)),
            })
            .collect();
        let sink = match trace::sink() {
            Sink::Memory => t(Key::TraceMemory).to_string(),
            Sink::File(p) => width::file_name(&p.display().to_string()),
        };
        let flying = self.shell.tasks.flying();
        vec![
            (t(Key::SetCores), Val::mono(crate::sign::domains().join(" \u{b7} "))),
            (t(Key::BuildKind), Val::figure(crate::shell::build_kind().to_string())),
            (t(Key::FontGroup), Val::figure(fonts.join("\n"))),
            (t(Key::TraceSink), Val::mono(sink)),
            (t(Key::TaskInFlight), if flying.is_empty() { Val::text(t(Key::Nothing)) } else { Val::figure(flying.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(" ")) }),
        ]
    }

    pub fn network_details(&self) -> Vec<(&'static str, Val)> {
        let none = || Val::text(t(Key::SetNone));
        let mut rows: Vec<(&'static str, Val)> = Vec::new();
        for c in &self.shell.settings.chains {
            rows.push((t(Key::BasisChain), Val::text(crate::readnets::called(c.chain_id, c.name.as_deref()).whole())));
            rows.push((t(Key::SetRegistry), Val::mono(zikaron::hexfmt::encode(&c.registry))));
            rows.push((t(Key::BasisFrom), Val::figure(c.from_block.to_string())));
            rows.push((t(Key::SetNodes), if c.nodes.is_empty() { none() } else { Val::mono(c.nodes.join("\n")) }));
        }
        if rows.is_empty() {
            rows.push((t(Key::BasisChain), none()));
        }
        rows
    }

    pub fn network_head(&self, up: impl Fn(u64) -> Option<bool>, chains: &[u64]) -> (String, Mark) {
        let online = crate::chainpages::Online::of(chains, up);
        match (online.chains, online.read, online.all()) {
            (0, _, _) => (t(Key::SetNetworkNone).to_string(), Mark::Warn),
            (1, 0, _) => (format!("{} \u{b7} {}", t(Key::ChainOne), t(Key::SetNotRead)), Mark::Todo),
            (n, 0, _) => (format!("{} \u{b7} {}", fill1(Key::ChainsCount, &n.to_string()), t(Key::SetNotRead)), Mark::Todo),
            (1, _, true) => (t(Key::ChainOneUp).to_string(), Mark::Ok),
            (1, _, false) => (t(Key::ChainOneDown).to_string(), Mark::Warn),
            (n, _, true) => (fill1(Key::ChainsOnlineAll, &n.to_string()), Mark::Ok),
            (n, _, false) => (fill2(Key::ChainsOnlineSome, &n.to_string(), &online.up.to_string()), Mark::Warn),
        }
    }

    pub fn update_row(&self) -> UpdateRow {
        use UpdatePress as P;
        let check = Some((Key::UpdateCheckGo, P::Check, false));
        let row = |lead, line: String, small: String, key| UpdateRow { lead, line, small, bar: None, key };
        match &self.shell.update.phase {
            Phase::Unknown => row(None, String::new(), String::new(), check),
            Phase::Current => row(Some(Mark::Ok), t(Key::UpdateCurrent).to_string(), String::new(), check),
            Phase::Unreached => row(Some(Mark::Warn), t(Key::UpdateUnreached).to_string(), String::new(), Some((Key::UpdateRetry, P::Check, false))),
            Phase::NoPackage(_) => row(Some(Mark::Warn), t(Key::UpdateNoPackage).to_string(), String::new(), check),
            Phase::Found(r) => row(None, fill1(Key::UpdateFound, &shown(r.version)), fill2(Key::UpdateFoundSmall, &r.published, &size_say(r.package.size)), Some((Key::UpdateFetchGo, P::Fetch, true))),
            Phase::Fetching(r) => {
                let stage = crate::task::stage(Kind::UpdateFetch).unwrap_or_default();
                if stage.at == crate::update::VERIFYING {
                    return row(Some(Mark::Busy), fill1(Key::UpdateVerifying, &shown(r.version)), String::new(), None);
                }
                let total = if stage.total > 0 { u64::from(stage.total) << 10 } else { r.package.size };
                let done = u64::from(stage.done) << 10;
                UpdateRow {
                    lead: None,
                    line: fill1(Key::UpdateFetching, &shown(r.version)),
                    small: format!("{} / {}", size_say(done), size_say(total)),
                    bar: Some(if total > 0 { done as f32 / total as f32 } else { 0.0 }),
                    key: Some((Key::CfBack, P::Cancel, false)),
                }
            }
            Phase::Ready(r) => row(Some(Mark::Ok), fill1(Key::UpdateReady, &shown(r.version)), fill1(Key::UpdateReadySmall, &r.block.to_string()), Some((Key::UpdateInstall, P::Open, true))),
            Phase::Summed(r) => row(Some(Mark::Ok), fill1(Key::UpdateSummed, &shown(r.version)), t(Key::UpdateSummedSmall).to_string(), Some((Key::UpdateInstall, P::Open, true))),
            Phase::Failed { release, sums } => row(
                Some(Mark::Bad),
                fill1(if *sums { Key::UpdateSumsFailed } else { Key::UpdateChainFailed }, &shown(release.version)),
                t(Key::UpdateDeletedSmall).to_string(),
                Some((Key::UpdateRefetch, P::Fetch, false)),
            ),
            Phase::Unverified(r) => row(Some(Mark::Warn), fill1(Key::UpdateUnverified, &shown(r.version)), t(Key::UpdateNoMainnet).to_string(), Some((Key::UpdateRetry, P::Fetch, false))),
        }
    }

    pub fn update_turns(&self) -> [UpdateTurn; 3] {
        use UpdatePress as P;
        let unlocked = self.shell.unlocked();
        let m = &self.shell.machine;
        let (check_on, fetch_on, small_on) = (m.update_check, m.update_fetch, m.takes_small());
        [
            UpdateTurn { title: t(Key::UpdateAutoCheck), sub: "", on: check_on, enabled: unlocked, press: P::AutoCheck(!check_on) },
            UpdateTurn { title: t(Key::UpdateAutoFetch), sub: t(Key::UpdateAutoFetchSub), on: check_on && fetch_on, enabled: unlocked && check_on, press: P::AutoFetch(!fetch_on) },
            UpdateTurn { title: t(Key::UpdateSmall), sub: t(Key::UpdateSmallSub), on: small_on, enabled: unlocked, press: P::Small(!small_on) },
        ]
    }

    pub fn bridge_amount(&self, chain: u64, wei: &str) -> String {
        match wei.parse::<u128>() {
            Ok(w) => self.gas_words(Some(chain), &crate::bridge::eth_text(w)),
            Err(_) => wei.to_string(),
        }
    }

    pub fn bridge_keys(&self, chain: u64) -> Vec<BridgeKey> {
        use crate::bridge::Gate;
        let Some(shown) = self.bridge_shown() else { return Vec::new() };
        let settings = &self.shell.settings;
        let busy = self.shell.tasks.in_flight(Kind::BridgeSend);
        let unit = super::words::GAS_UNIT;
        shown
            .gates_on(chain)
            .into_iter()
            .map(|g| {
                let to = g.to().unwrap_or_default();
                let here = settings.chain(to).is_some();
                let (title, why) = match g {
                    Gate::NotHome { .. } if !here => {
                        let targets = zikaron_ethbridge::table::targets(chain).into_iter().map(|c| self.chain_label(c)).collect::<Vec<_>>().join(t(Key::BridgeOr));
                        (fill1(Key::BridgeKeyNone, unit), fill1(Key::BridgeAddFirst, &targets))
                    }
                    Gate::Unread { why, .. } => (fill2(Key::BridgeKey, unit, &self.chain_label(to)), why.line()),
                    _ => (fill2(Key::BridgeKey, unit, &self.chain_label(to)), g.refusal().map(|f| f.human().to_string()).unwrap_or_default()),
                };
                BridgeKey { to, title, open: matches!(g, Gate::Open { .. }) && !busy, why }
            })
            .collect()
    }

    pub fn bridge_lines(&self, chain: u64) -> Vec<crate::ethbridge::Line> {
        use crate::ethbridge::{Line, LineKey, LineMark};
        use zikaron_ethbridge::judge::State;
        let Some(shown) = self.bridge_shown() else { return Vec::new() };
        let mut lines: Vec<Line> = shown
            .on(chain)
            .iter()
            .map(|r| {
                let head = fill2(Key::BridgeLineHead, &self.bridge_amount(r.flow.from, &r.flow.amount), &self.chain_label(r.flow.to));
                let warn = r.unread.is_some() || matches!(r.state, State::Late | State::Failed | State::Unfinished);
                let late = crate::bridge::hands_tx(r.state) && !r.tx().is_empty();
                let mark = if warn { LineMark::Warn } else { LineMark::Busy };
                let keys = if late { vec![LineKey { word: t(Key::BridgeCopyTx).to_string(), primary: false, why: None }] } else { Vec::new() };
                Line { id: r.flow.id.clone(), head, sub: state_said(self, r), mark, keys }
            })
            .collect();
        if let (Err(why), false) = (&shown.rows, shown.gates_on(chain).is_empty()) {
            lines.push(Line { id: String::new(), head: fill1(Key::BridgeUnreadNow, &why.line()), sub: String::new(), mark: LineMark::Warn, keys: Vec::new() });
        }
        lines
    }
}

fn keys_out(seen: &Seen<'_>) -> Value {
    let shell = seen.shell;
    let seat = shell.settings.role;
    let row = shell.identities.as_ref().and_then(|r| r.now()).map(|(r, _)| r);
    let registry = crate::register::path().map(|p| p.display().to_string()).unwrap_or_default();
    let own = seen.own_details(row.is_some() && !shell.seat_unseated(), seat);
    let k = seen.keys(None, seen.own_key_rows(row, seat), own, registry);
    let (fine, said) = k.backed_fact();
    let primary = shell.primary.as_ref().map(|(p, _)| p.as_str());
    obj(vec![
        ("name", s(&k.name)),
        ("sub", s(&k.sub)),
        ("address", text(k.addr.as_ref())),
        ("addressShort", text(k.addr.as_deref().map(short))),
        ("addressWhy", text(k.addr.is_none().then_some(k.addr_why))),
        ("unseated", b(k.unseated)),
        ("current", b(k.current)),
        ("hasWords", b(k.has_words)),
        ("canSign", b(k.can_sign)),
        ("backup", marked(if fine { Mark::Ok } else { Mark::Warn }, said)),
        ("primary", s(&k.primary_name)),
        ("isPrimary", b(k.this_primary)),
        ("pinSet", b(!shell.vault.absent())),
        ("autoLock", b(shell.machine.auto_lock)),
        ("autoLockSecs", super::n(shell.machine.auto_lock_secs)),
        ("lockChoices", list(crate::machine::LOCK_CHOICES, |x| obj(vec![("secs", super::n(x)), ("said", s(fill1(Key::MinutesN, &(x / 60).to_string())))]))),
        (
            "identities",
            list(shell.identities.iter().flat_map(|r| r.rows.iter()), |r| {
                obj(vec![
                    ("id", s(&r.id)),
                    ("name", s(id_name(r))),
                    ("kind", s(t(id_kind_key(r.kind())))),
                    ("primary", b(primary.is_some_and(|p| p.eq_ignore_ascii_case(&r.id)))),
                    ("current", b(row.is_some_and(|x| x.id == r.id))),
                ])
            }),
        ),
        ("details", details(&k.details)),
    ])
}

fn chain_out(seen: &Seen<'_>, chain: u64, name: &str, sub: &str) -> Value {
    let shell = seen.shell;
    let gas = seen.own_gas_payer().map(|p| seen.chain_gas_said(chain, &p));
    let pill = |w: &str, tone: PillTone, kind: &str| state(w, shade(tone), kind);
    obj(vec![
        ("chain", super::n(chain)),
        ("name", s(name)),
        ("sub", s(sub)),
        ("tag", opt(seen.own_chain_tag(chain), |(w, tone)| pill(&w, tone, "tag"))),
        ("online", opt(seen.own_chain_online(chain), |(w, tone, up)| pill(&w, tone, if up { "up" } else { "down" }))),
        ("nodes", list(seen.own_chain_nodes(chain), s)),
        ("indexes", list(seen.own_chain_log_indexes(chain), |(url, used)| obj(vec![("url", s(url)), ("used", b(used))]))),
        ("rest", opt(seen.own_chain_rest(chain), |rows| list(rows, |(base, key, service)| obj(vec![("base", s(base)), ("key", s(key)), ("service", s(service))])))),
        ("contracts", list(seen.own_chain_registry(chain), |(k, v)| obj(vec![("title", s(k)), ("said", s(v))]))),
        ("removable", b(seen.own_chain_removable(chain).is_ok())),
        ("write", b(shell.settings.chain_id() == Some(chain))),
        ("gas", opt(gas, |(m, a)| obj(vec![("state", marked(m, &a.shown)), ("whole", s(&a.whole))]))),
        ("bridges", list(seen.bridge_keys(chain), |k| obj(vec![("to", super::n(k.to)), ("title", s(k.title)), ("open", b(k.open)), ("why", s(k.why))]))),
        (
            "moves",
            list(seen.bridge_lines(chain), |l| {
                let m = match l.mark {
                    crate::ethbridge::LineMark::Busy => Mark::Busy,
                    crate::ethbridge::LineMark::Ok => Mark::Ok,
                    crate::ethbridge::LineMark::Warn => Mark::Warn,
                };
                obj(vec![("id", s(l.id)), ("head", s(l.head)), ("sub", s(l.sub)), ("state", marked(m, ""))])
            }),
        ),
    ])
}

fn network_out(seen: &Seen<'_>) -> Value {
    let shell = seen.shell;
    let shown = crate::chainpages::order(seen.own_chain_ids(), |c| c.2);
    let chains: Vec<u64> = shown.iter().map(|c| c.0).collect();
    let (head, m) = seen.network_head(|c| seen.own_chain_online(c).map(|o| o.2), &chains);
    obj(vec![
        ("state", marked(m, head)),
        ("reading", b(shell.tasks.in_flight(Kind::ChainReads))),
        ("chains", list(&shown, |(c, (name, sub), _)| chain_out(seen, *c, name, sub))),
        ("presets", list(seen.own_chain_presets(), |(name, cells)| obj(vec![("name", s(name)), ("cells", list(cells, s))]))),
        ("logAsks", super::n(shell.settings.log_asks())),
        ("restOn", b(shell.settings.rest_on)),
        ("autoAnchor", b(shell.settings.auto_anchor)),
        ("proxy", s(proxy_label(shell.machine.proxy.as_deref().map(|p| zikaron_net::proxy_text_shown(p).0).as_deref().unwrap_or(crate::machine::proxy::SYSTEM)))),
        ("publish", text(shell.settings.publish.as_ref())),
        ("details", details(&seen.network_details())),
    ])
}

fn data_out(seen: &Seen<'_>) -> Value {
    let shell = seen.shell;
    let d = seen.data();
    obj(vec![
        ("state", marked(if d.held { Mark::Warn } else { Mark::Ok }, &d.head)),
        ("entries", text(d.entries.as_ref())),
        ("checked", text(d.reconciled.as_ref())),
        ("backup", marked(if d.backup.0 { Mark::Ok } else { Mark::Warn }, &d.backup.1)),
        ("usage", s(&d.usage)),
        ("over", b(d.over)),
        ("cap", super::n(shell.settings.cap_bytes)),
        ("strays", text(d.strays.as_ref())),
        ("content", s(seen.data_content())),
        ("fetch", text(shell.unfetched.as_ref().map(super::alerts::mark_title))),
        ("old", list(seen.old_data(), |(day, said, path)| obj(vec![("day", s(day)), ("said", s(said)), ("path", s(path.display().to_string()))]))),
        ("hideLocal", b(seen.hides_local())),
        ("details", details(&d.details)),
    ])
}

fn about_out(seen: &Seen<'_>) -> Value {
    let shell = seen.shell;
    let row = seen.update_row();
    let marked_title = seen.marked_title();
    let points = seen.checklist().into_iter().zip(seen.checks_go());
    obj(vec![
        ("version", s(crate::about::version())),
        (
            "points",
            list(points, |((m, name, _), p)| {
                let genesis = matches!(p, Point::Step(crate::nav::Step::Genesis));
                let fetch = genesis && marked_title.is_some() && m != Mark::Ok;
                let (go, step) = match p {
                    _ if fetch => ("fetch", None),
                    Point::Step(x) => ("step", crate::nav::Step::ALL.iter().position(|y| *y == x)),
                    Point::Backup => ("backup", None),
                    Point::Network => ("network", None),
                    Point::Fetch => ("fetch", None),
                };
                let name = if fetch { marked_title.clone().unwrap_or_default() } else { name.to_string() };
                obj(vec![("state", marked(m, name)), ("go", s(go)), ("step", opt(step, super::len))])
            }),
        ),
        ("selfCheck", text(shell.last.as_ref().map(|x| x.outcome()))),
        ("update", obj(vec![("state", opt(row.lead, |m| marked(m, &row.line))), ("line", s(&row.line)), ("small", s(&row.small)), ("permille", opt(row.bar, |f| super::n((f.clamp(0.0, 1.0) * 1_000.0) as u64)))])),
        ("turns", list(seen.update_turns(), |x| obj(vec![("title", s(x.title)), ("sub", s(x.sub)), ("on", b(x.on)), ("enabled", b(x.enabled))]))),
        ("details", details(&seen.about_details())),
    ])
}

pub fn out(shell: &crate::shell::Shell) -> Value {
    let seen = super::seen(shell);
    let appearance = shell.machine.appearance.as_deref().unwrap_or("light");
    obj(vec![
        (
            "language",
            obj(vec![
                ("choices", list(crate::lang::Lang::ALL, |l| obj(vec![("name", s(l.as_str())), ("said", s(l.label())), ("on", b(l == crate::lang::lang()))]))),
                ("zones", list(crate::when::Zone::ALL, |z| obj(vec![("said", s(zone_label(z))), ("on", b(z == crate::when::zone()))]))),
                ("zoneSaid", s(seen.zone_said())),
            ]),
        ),
        ("appearance", list(["light", "dark", "system"], |a| obj(vec![("name", s(a)), ("said", s(appearance_label(a))), ("on", b(a == appearance))]))),
        ("auditEvery", super::n(shell.settings.audit_every)),
        ("reviewEvery", super::n(shell.settings.review_every)),
        ("keys", keys_out(&seen)),
        ("network", network_out(&seen)),
        ("data", data_out(&seen)),
        ("about", about_out(&seen)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_files_backup_is_judged_once() {
        use crate::identity::{BackupSeen, NO_BACKUP_AT};
        let seen = |at: &str, marked: bool, there: bool| BackupSeen { at: at.to_string(), marked, exists: there, opens: there };
        assert_eq!(file_backup(&seen(NO_BACKUP_AT, true, false)), FileBackup::NoPlace, "imported from a key file");
        assert_eq!(file_backup(&seen(NO_BACKUP_AT, false, false)), FileBackup::Never);
        assert_eq!(file_backup(&seen("/k/key.json", true, true)), FileBackup::There);
        assert_eq!(file_backup(&seen("/k/key.json", true, false)), FileBackup::Gone);
        assert_eq!(file_backup(&BackupSeen { at: "/k/key.json".into(), marked: true, exists: true, opens: false }), FileBackup::Gone, "there but not opening as this key");
    }
}
