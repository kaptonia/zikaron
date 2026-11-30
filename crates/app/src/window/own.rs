use super::*;

pub(super) fn task_key(k: crate::task::Kind) -> Key {
    use crate::task::Kind;
    match k {
        Kind::SelfCheck => Key::TaskSelfCheck,
        Kind::Archive => Key::TaskArchive,
        Kind::Chain => Key::TaskChain,
        Kind::ChainTime => Key::TaskChainTime,
        Kind::Rotate => Key::TaskRotate,
        Kind::Reconcile => Key::TaskReconcile,
        Kind::Audit => Key::TaskAudit,
        Kind::Ledger => Key::TaskLedger,
        Kind::Anchor => Key::TaskAnchor,
        Kind::Kit => Key::TaskKit,
        Kind::Grants => Key::TaskGrants,
        Kind::Book => Key::TaskBook,
        Kind::Diligence => Key::TaskDiligence,
        Kind::Verify => Key::TaskVerify,
        Kind::Delivery => Key::TaskDelivery,
        Kind::Review => Key::TaskReview,
        Kind::Held => Key::TaskHeld,
        Kind::Badge => Key::TaskBadge,
        Kind::Check => Key::TaskCheck,
        Kind::Keystore => Key::TaskKeystore,
        Kind::Vault => Key::TaskVault,
        Kind::Publish => Key::DoCheckPublished,
        Kind::Fetch => Key::DoFetchLedger,
        Kind::Vet => Key::TaskVet,
        Kind::Peek => Key::PeekReading,
        Kind::Gate => Key::TaskGate,
        Kind::Backup => Key::WizBackupTitle,
        Kind::ChainCheck => Key::TaskChainCheck,
        Kind::ChainReads => Key::TaskChainReads,
        Kind::Gas => Key::U3GasEstimate,
        Kind::Take => Key::TaskTake,
        Kind::Record => Key::TaskRecord,
        Kind::Migrate => Key::TaskMigrate,
        Kind::Path => Key::TaskPath,
        Kind::CliPath => Key::TaskCliPath,
        Kind::Seat => Key::TaskSeat,
        Kind::Extract => Key::DoExtract,
        Kind::CleanList => Key::TaskCleanList,
        Kind::Clean => Key::CleanTitle,
        Kind::Persona => Key::TaskPersona,
        Kind::FaceBooks => Key::TaskFaceBooks,
        Kind::RerootFee => Key::TaskRerootFee,
        Kind::FaceJoined => Key::TaskFaceJoined,
        Kind::Behind => Key::TaskBehind,
        Kind::Look => Key::TaskLook,
        Kind::Regain => Key::TaskRegain,
        Kind::Keep => Key::TaskKeep,
    }
}

pub(super) fn task_long(k: crate::task::Kind) -> bool {
    use crate::task::Kind;
    !matches!(k, Kind::Ledger | Kind::Grants | Kind::Held | Kind::Vet | Kind::Peek | Kind::Vault | Kind::Look | Kind::Regain | Kind::Keep)
}

impl Win {
    pub(super) fn own_turn(&mut self, ctx: &egui::Context, now: f64) {
        let _ = (ctx, now);
    }

    pub(super) fn own_rang(&mut self) -> Vec<String> {
        std::mem::take(&mut self.shell.rung)
            .into_iter()
            .map(|a| match a.kind {
                crate::sentinelx::Kind::Revoked => fill1(Key::SaidAlarm, t(Key::AlarmRevoked)),
                crate::sentinelx::Kind::Handed => fill1(Key::SaidAlarm, t(Key::AlarmHandedPlain)),
            })
            .collect()
    }

    pub(super) fn own_card_more(&self, seat: crate::roles::Role) -> Option<String> {
        let _ = seat;
        None
    }

    pub(super) fn own_tag(&self, row: &crate::identity::Row) -> Option<&'static str> {
        let _ = row;
        None
    }

    pub(super) fn own_recount(&mut self) -> bool {
        crate::action::recount_audit(&mut self.shell)
    }
}

pub(super) const APP_ID: &str = "zikaron-desk";

pub(super) fn icon() -> egui::IconData {
    egui::IconData { rgba: crate::about::ICON.to_vec(), width: 256, height: 256 }
}

pub(super) const MENU_BAR: bool = true;

pub(super) const GATE_KEY: Option<Key> = None;

pub(super) fn own_start(start: &Start, ux: &mut Ux, role: crate::roles::Role) {
    if let Start::Scene(scene) = start {
        if let Scene::Page(p) | Scene::Sheet(p, _) | Scene::Data(p, _) = scene {
            ux.nav.land(crate::nav::history_of(*p, role));
        }
        ux.wizard_asked = true;
    }
}

pub(super) fn own_stage(win: &mut Win, start: &Start) {
    if let Start::Scene(scene) = start {
        super::probes::stage_scene(win, *scene);
    }
}

impl Win {
    pub(super) fn own_net_task(&self) -> crate::task::Kind {
        crate::task::Kind::ChainReads
    }

    pub(super) fn own_net_go(&mut self, now: f64) {
        self.act(Action::ReadChains, now);
        if self.gas_readable() {
            self.act(Action::ReadChain, now);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OwnChainPress {
    MakeWrite(u64),
}

fn rank_of(s: zikaron_seal::ground::Standing) -> u8 {
    match s {
        zikaron_seal::ground::Standing::Write => 0,
        zikaron_seal::ground::Standing::Earlier => 1,
        zikaron_seal::ground::Standing::Watch => 2,
    }
}

impl Win {
    pub(super) fn own_chain_ids(&self) -> Vec<(u64, (String, String), u8)> {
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

    pub(super) fn own_chain_fixed(&self) -> bool {
        self.shell.settings.test_mode()
    }

    pub(super) fn own_chain_tag(&self, chain: u64) -> Option<(String, PillTone)> {
        let c = self.shell.settings.chain(chain)?;
        match c.standing {
            zikaron_seal::ground::Standing::Write if self.shell.settings.test_mode() => Some((t(Key::ChainTagTest).to_string(), PillTone::Warn)),
            zikaron_seal::ground::Standing::Write => Some((t(Key::ChainTagWrite).to_string(), PillTone::Blue)),
            zikaron_seal::ground::Standing::Earlier => Some((t(Key::ChainTagEarlier).to_string(), PillTone::Grey)),
            zikaron_seal::ground::Standing::Watch => None,
        }
    }

    pub(super) fn own_chain_online(&self, chain: u64) -> Option<(String, PillTone, bool)> {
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

    pub(super) fn own_chain_nodes(&self, chain: u64) -> Vec<String> {
        self.shell.settings.chain(chain).map(|c| c.nodes.clone()).unwrap_or_default()
    }

    pub(super) fn own_chain_rest(&self, chain: u64) -> Option<Vec<(String, String, String)>> {
        if !self.shell.settings.rest_on {
            return None;
        }
        let c = self.shell.settings.chain(chain)?;
        Some(c.rest.iter().map(|b| (b.clone(), self.shell.rest_key_said(b), t(super::network::service_label(b)).to_string())).collect())
    }

    pub(super) fn own_chain_registry(&self, chain: u64) -> Vec<(String, String)> {
        self.shell.settings.chain(chain).map(|c| vec![(t(Key::SetRegistry).to_string(), zikaron::hexfmt::encode(&c.registry))]).unwrap_or_default()
    }

    pub(super) fn own_chain_removable(&self, chain: u64) -> Result<(), String> {
        match self.shell.settings.chain(chain).map(|c| c.standing) {
            Some(zikaron_seal::ground::Standing::Watch) => Ok(()),
            Some(_) => Err(t(Key::FaultWhatChainKept).to_string()),
            None => Err(String::new()),
        }
    }

    pub(super) fn own_chain_more(&self, ui: &mut egui::Ui, f: &mut card::Form, chain: u64) -> Option<OwnChainPress> {
        let s = &self.shell.settings;
        let c = s.chain(chain)?;
        if c.standing == zikaron_seal::ground::Standing::Write {
            self.own_write_folds(ui, f);
            return None;
        }
        if s.test_mode() {
            return None;
        }
        f.go(ui, t(Key::ChainMakeWrite), "", true, "").clicked().then_some(OwnChainPress::MakeWrite(chain))
    }

    fn own_write_folds(&self, ui: &mut egui::Ui, f: &mut card::Form) {
        if let Err(e) = self.chain_read() {
            f.note(ui, &fill1(Key::SetReadFailedNow, e.human()));
        }
        let unanswered: Vec<String> = match self.chain_read() {
            Ok(Some(Done::Chain { unanswered, .. })) => crate::chainx::plain_of(unanswered),
            _ => Vec::new(),
        };
        let differed: Vec<String> = match self.chain_read() {
            Ok(Some(Done::Chain { differed, .. })) => crate::chainx::plain_of(differed),
            _ => Vec::new(),
        };
        let unproven: Vec<String> = self.shell.audit.as_ref().map(|a| crate::chainx::plain_of(&a.unproven)).unwrap_or_default();
        let refused: Vec<String> = match self.chain_read() {
            Err(f) => crate::chainx::plain_of(f.nodes()),
            _ => Vec::new(),
        };
        if !unanswered.is_empty() {
            let _ = f.fold(ui, "chain-unanswered", t(Key::SetWhatEachSaid), &unanswered.len().to_string(), |ui, f| f.note(ui, &fill1(Key::SetUnanswered, &unanswered.join(" \u{b7} "))));
        }
        if !differed.is_empty() {
            let _ = f.fold(ui, "chain-differed", t(Key::SetWhatEachSaid), &differed.len().to_string(), |ui, f| f.note(ui, &differed.join(" \u{b7} ")));
        }
        if !unproven.is_empty() {
            let _ = f.fold(ui, "chain-unproven", t(Key::SetWhatEachSaid), &unproven.len().to_string(), |ui, f| f.note(ui, &fill1(Key::SetUnproven, &unproven.join(" \u{b7} "))));
        }
        if !refused.is_empty() {
            let _ = f.fold(ui, "chain-refused", t(Key::SetWhatEachSaid), &refused.len().to_string(), |ui, f| {
                for line in &refused {
                    f.note(ui, line);
                }
            });
        }
    }

    pub(super) fn own_chain_pressed(&mut self, p: OwnChainPress, now: f64) {
        match p {
            OwnChainPress::MakeWrite(chain) => self.chain_move_open(chain, now),
        }
    }

    pub(super) fn own_chain_remove(&self, chain: u64) -> Action {
        Action::RemoveChain { chain: chain.to_string() }
    }

    pub(super) fn own_chain_nodes_set(&self, chain: u64, urls: &[String]) -> Action {
        let specs = if urls.is_empty() { format!("{chain}=") } else { urls.iter().map(|u| format!("{chain}={u}")).collect::<Vec<_>>().join(" ") };
        Action::SetEndpoints { specs }
    }

    pub(super) fn own_chain_node_refused(&self, chain: u64, typed: &str, nodes: &[String]) -> Option<String> {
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

    pub(super) fn own_chain_rest_refused(&self, chain: u64, base: &str, key: &crate::secret::Secret) -> Option<(bool, String)> {
        if base.is_empty() {
            return Some((false, String::new()));
        }
        let f = crate::action::add_refused(&self.shell, chain, base, key.expose())?;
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

    pub(super) fn own_chain_rest_add(&self, chain: u64, base: &str, key: crate::secret::Secret) -> Action {
        Action::AddRest { chain: chain.to_string(), base: base.to_string(), key }
    }

    pub(super) fn own_chain_rest_remove(&self, chain: u64, base: &str) -> Action {
        Action::RemoveRest { chain: chain.to_string(), base: base.to_string() }
    }

    pub(super) fn own_chain_saved(&self, r: &Applied) -> bool {
        matches!(r, Applied::Endpoints(_) | Applied::RestAdded { .. } | Applied::RestKeyed { .. })
    }

    pub(super) fn own_chain_contracts(&self) -> Vec<(String, String)> {
        crate::own::Contract::ALL.iter().map(|k| (t(k.label()).to_string(), crate::own::prefilled(*k, None))).collect()
    }

    pub(super) fn own_chain_presets(&self) -> Vec<(String, Vec<String>)> {
        crate::deploy::of_kind(crate::deploy::Kind::Preset)
            .filter(|d| self.shell.settings.chain(d.chain_id).is_none())
            .map(|d| (t(d.label).to_string(), crate::own::preset_cells(d)))
            .collect()
    }

    pub(super) fn own_chain_record(&self, chain: u64) -> Option<Vec<String>> {
        let c = self.shell.settings.chain(chain)?;
        let mut cells = vec![c.name.clone().unwrap_or_default(), c.chain_id.to_string(), c.from_block.to_string(), c.nodes.join("\n"), c.rest.join(" ")];
        cells.extend(crate::own::Contract::ALL.iter().map(|k| k.at(c).map(|a| zikaron::hexfmt::encode(&a)).unwrap_or_default()));
        Some(cells)
    }

    pub(super) fn own_chain_said_by(&self, chain: &str, registry: &str, from_block: &str) -> Vec<String> {
        let c = chain.trim().parse::<u64>().ok();
        let mut cells = vec![String::new(), chain.to_string(), from_block.to_string(), String::new(), String::new(), registry.to_string()];
        let home = crate::deploy::of_kind(crate::deploy::Kind::Wizard).next().map_or(1, |d| d.chain_id);
        cells.extend(crate::own::Contract::ALL.iter().skip(1).map(|k| c.and_then(|c| k.table(c)).or_else(|| k.table(home)).map(|a| a.hex()).unwrap_or_default()));
        cells
    }

    pub(super) fn own_chain_judged(&self, cells: &[String]) -> Option<Vec<Option<String>>> {
        let j = self.shell.chain_check.as_ref().filter(|j| j.stands(cells))?;
        Some(j.each.iter().map(|(_, x)| crate::own::verdict_word(x)).collect())
    }

    pub(super) fn own_chain_said(&self, cells: &[String]) -> Option<String> {
        let j = self.shell.chain_check.as_ref().filter(|j| j.stands(cells))?;
        crate::own::said_of(&j.each).map(|(_, w)| w)
    }

    pub(super) fn own_chain_checking(&self) -> bool {
        self.shell.tasks.in_flight(crate::task::Kind::ChainCheck)
    }

    pub(super) fn own_chain_landed(&self, cells: &[String]) -> bool {
        let passed = self.own_chain_judged(cells).is_some_and(|v| v.iter().all(Option::is_none));
        let chain = cells.get(crate::chainpages::CHAIN).and_then(|c| c.trim().parse::<u64>().ok());
        passed && chain.is_some_and(|c| self.shell.settings.chain(c).is_some())
    }

    pub(super) fn own_chain_wanted(&self, cells: &[String]) -> Vec<usize> {
        let mut want = vec![crate::chainpages::CHAIN, crate::chainpages::FROM, crate::chainpages::NODES];
        want.extend((0..crate::own::Contract::ALL.len()).map(|k| crate::chainpages::CONTRACTS + k));
        want.into_iter().filter(|i| cells.get(*i).is_none_or(|c| c.trim().is_empty())).collect()
    }

    pub(super) fn own_chain_cell_of(&self, f: &crate::fault::Fault, cells: &[String]) -> Option<(usize, String)> {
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
        None
    }

    pub(super) fn own_chain_add(&self, cells: &[String]) -> Action {
        let c = |i: usize| cells.get(i).cloned().unwrap_or_default();
        use crate::chainpages as cp;
        Action::AddChain { name: c(cp::NAME), chain: c(cp::CHAIN), from_block: c(cp::FROM), nodes: c(cp::NODES), rest: String::new(), registry: c(cp::CONTRACTS), revocations: c(cp::CONTRACTS + 1), book: c(cp::CONTRACTS + 2) }
    }

    pub(super) fn own_chain_write(&self, cells: &[String]) -> Action {
        let c = |i: usize| cells.get(i).cloned().unwrap_or_default();
        use crate::chainpages as cp;
        Action::ChooseChain { name: c(cp::NAME), chain: c(cp::CHAIN), from_block: c(cp::FROM), nodes: c(cp::NODES), rest: String::new(), registry: c(cp::CONTRACTS), revocations: c(cp::CONTRACTS + 1), book: c(cp::CONTRACTS + 2) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OwnBk {
    Mirror,
}

impl Win {
    pub(super) fn own_bk_sheet(&mut self, ctx: &egui::Context, own: OwnBk, trouble: Option<crate::fault::Fault>, now: f64) -> (Option<Action>, bool, bool) {
        match own {
            OwnBk::Mirror => self.mirror_sheet(ctx, trouble, now),
        }
    }

    pub(super) fn own_bk_done(&self, r: &Applied) -> bool {
        matches!(r, Applied::Mirrored { .. })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OwnIdPress {
    Rotate,
    Consent,
}

pub(super) fn own_delete_effect(seat: crate::roles::Role) -> Key {
    match seat {
        crate::roles::Role::Author => Key::IdDeleteAuthorEffect,
        crate::roles::Role::Grantee => Key::IdDeleteGranteeEffect,
    }
}

impl Win {
    pub(super) fn own_id_rows(&self, ui: &mut egui::Ui, f: &mut card::Form, current: bool, unseated: bool, can_sign: bool) -> Option<OwnIdPress> {
        let rotate = f.go(ui, t(Key::RotTitle), "", current && !unseated, "").clicked();
        let r = f.go(ui, t(Key::SetConsentRow), "", current && !unseated && can_sign, "");
        zikaron_ui::probe::spot(ui.ctx(), "persona:consentRow", r.rect);
        if rotate {
            Some(OwnIdPress::Rotate)
        } else if r.clicked() {
            Some(OwnIdPress::Consent)
        } else {
            None
        }
    }

    pub(super) fn own_id_pressed(&mut self, p: OwnIdPress, now: f64) {
        match p {
            OwnIdPress::Rotate => {
                self.ux.rotate_put_away = false;
                self.ux.rot_walked = false;
                self.rotate_sheet_open(now);
            }
            OwnIdPress::Consent => self.consent_open(),
        }
    }

    pub(super) fn own_key_rows(&self, row: Option<&crate::identity::Row>, seat: crate::roles::Role) -> Vec<(&'static str, Val)> {
        let mut raw = Vec::new();
        if let Some(o) = row.and_then(|r| r.office(seat)) {
            raw.push((t(Key::IdGeneration), Val::figure(o.generation.to_string())));
        }
        if let Some(p) = self.shell.anchor_public {
            raw.push((t(Key::IdPublicKey), Val::mono(zikaron::hexfmt::encode(&p))));
        }
        raw
    }

    pub(super) fn own_details(&self, seated: bool, seat: crate::roles::Role) -> Vec<(&'static str, Val)> {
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

    pub(super) fn own_hold(&self, a: &Action) -> Option<crate::fault::Fault> {
        let _ = a;
        None
    }
}

impl Win {
    pub(super) fn id_network_now(&self) -> String {
        if self.ux.wizard.is_some() {
            return self.wiz_network_pick();
        }
        let raw = self.ux.id_network.clone().unwrap_or_else(|| crate::machine::pick(&self.shell.machine));
        crate::own::NetPick::of_name(&raw).name().to_string()
    }

    pub(super) fn id_import_network_now(&self) -> String {
        if self.ux.wizard.is_some() && !crate::own::OwnProgress::of(&self.shell).network {
            return crate::deploy::UNDECIDED.to_string();
        }
        self.id_network_now()
    }

    pub(super) fn own_network_row(&mut self, f: &mut card::Form, ui: &mut egui::Ui, salt: &str) {
        if self.ux.wizard.is_some() {
            return;
        }
        let pick = crate::own::NetPick::of_name(&self.id_network_now());
        let labels = [t(Key::DeployMainnet).to_string(), t(Key::U3Custom).to_string()];
        let picks = [crate::own::NetPick::Main, crate::own::NetPick::Custom];
        let test = pick == crate::own::NetPick::Test;
        let at = usize::from(pick == crate::own::NetPick::Custom);
        let items: Vec<menu::Item> = labels.iter().enumerate().map(|(i, l)| menu::Item::Row(menu::Row { label: l, check: Some(i == at && !test), ..Default::default() })).collect();
        let mut picked = None;
        f.row_with(ui, None, t(Key::SetChain), "", card::Value::None, |ui| picked = fields::off(ui, test, |ui| menu::menu_key(ui, salt, &labels[at], false, 160.0, &items)));
        if let Some(i) = picked {
            self.ux.id_network = Some(picks[i.min(1)].name().to_string());
        }
        if f.switch(ui, t(Key::ChainTagTest), "", test, true) {
            let p = if test { crate::own::NetPick::Main } else { crate::own::NetPick::Test };
            self.ux.id_network = Some(p.name().to_string());
        }
    }
}

pub(super) fn own_net_key(ui: &mut egui::Ui, bare: bool, phase: Phase) -> bool {
    key::show(ui, key::Key::new(t(Key::DoReadChain), Role::Secondary).enabled(!bare).phase(phase)).clicked()
}

pub(super) const IMPORT_TABS: &[super::identity::ImportTab] = &[super::identity::ImportTab::Words, super::identity::ImportTab::Key, super::identity::ImportTab::File];

pub(super) const IMPORT_SEAT_ROW: bool = true;

impl Win {
    pub(super) fn own_gas_fact(&self) -> Option<(Mark, zikaron_ui::layer::Amount)> {
        None
    }

    pub(super) fn own_primary_how(&self, primary: Option<&crate::identity::Row>) -> Option<(String, String)> {
        let _ = primary;
        None
    }

    pub(super) fn own_keys_after(&mut self, ui: &mut egui::Ui, now: f64) {
        let _ = (ui, now);
    }
}

impl Win {
    pub(super) fn own_backup_rows(&self, ui: &mut egui::Ui, f: &mut card::Form) -> Option<OwnBk> {
        let author = self.shell.settings.role == crate::roles::Role::Author;
        (author && f.go(ui, t(Key::MirrorTitle), "", true, "").clicked()).then_some(OwnBk::Mirror)
    }

    pub(super) fn own_backup_after(&mut self, ui: &mut egui::Ui, now: f64) {
        let _ = (ui, now);
    }
}

impl Win {
    pub(super) fn own_rail_extra(&self, ui: &mut egui::Ui) -> bool {
        let _ = ui;
        false
    }

    pub(super) fn own_rail_go(&mut self, now: f64) {
        let _ = now;
    }

    pub(super) fn own_finished_words(&self) -> Option<String> {
        None
    }

    pub(super) fn own_wiz_enter(&mut self, step: crate::nav::Step) {
        let _ = step;
    }
}

impl Win {
    pub(super) fn own_pushed(&self, place: Place, hist: &mut History) {
        let _ = (place, hist);
    }
}
