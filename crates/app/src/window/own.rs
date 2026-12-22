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
        Kind::Fingerprint => Key::TaskFingerprint,
        Kind::Peek => Key::TaskPeek,
        Kind::Gate => Key::TaskGate,
        Kind::Backup => Key::WizBackupTitle,
        Kind::ChainCheck => Key::TaskChainCheck,
        Kind::ChainReads => Key::TaskChainReads,
        Kind::ChainGas => Key::TaskChainGas,
        Kind::TestChains => Key::TaskTestChains,
        Kind::BridgeTrial => Key::TaskBridgeTrial,
        Kind::BridgeSend => Key::TaskBridgeSend,
        Kind::BridgeRead => Key::TaskBridgeRead,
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
        Kind::UpdateCheck => Key::TaskUpdateCheck,
        Kind::UpdateFetch => Key::TaskUpdateFetch,
    }
}

pub(super) fn task_long(k: crate::task::Kind) -> bool {
    use crate::task::Kind;
    !matches!(k, Kind::Ledger | Kind::Grants | Kind::Held | Kind::Vet | Kind::Fingerprint | Kind::Peek | Kind::Vault | Kind::Look | Kind::Regain | Kind::Keep | Kind::UpdateCheck)
}

impl Win {
    pub(super) fn own_turn(&mut self, ctx: &egui::Context, now: f64) {
        self.update_turn(ctx, now);
    }

    pub(super) fn own_update_go(&mut self, p: super::update::Press, now: f64, quiet: bool) {
        use super::update::Press as P;
        let a = match p {
            P::Check => Action::CheckUpdate,
            P::Fetch => Action::FetchUpdate,
            P::Open => Action::OpenUpdate,
            P::Cancel => Action::CancelUpdate,
            P::AutoCheck(on) => Action::SetUpdateCheck { on },
            P::AutoFetch(on) => Action::SetUpdateFetch { on },
            P::Small(on) => Action::SetUpdateSmall { on },
        };
        if quiet {
            let _ = apply(&mut self.shell, a);
        } else {
            let _ = self.act(a, now);
        }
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

pub(super) const GAS_UNIT: &str = "ETH";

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
    pub(super) fn own_working(&self) -> Vec<(String, Option<crate::task::Kind>)> {
        Vec::new()
    }

    pub(super) fn own_net_task(&self) -> crate::task::Kind {
        crate::task::Kind::ChainReads
    }

    pub(super) fn own_net_go(&mut self, now: f64) {
        self.act(Action::ReadChains, now);
        if self.gas_readable() {
            self.act(Action::ReadChain, now);
        }
        if self.own_gas_payer().is_some() {
            self.act(Action::ReadChainGas, now);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OwnChainPress {
    MakeWrite(u64),
    Bridge(u64, u64),
    Copied,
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

    pub(super) fn own_chain_fixed(&self, chain: u64) -> bool {
        self.shell.settings.test_mode() && crate::deploy::listed(chain)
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

    pub(super) fn own_chain_log_indexes(&self, chain: u64) -> Vec<(String, bool)> {
        self.shell.settings.chain(chain).map(|c| c.log_indexes.iter().map(|u| (u.clone(), crate::chainx::log_index_in_use(c, u))).collect()).unwrap_or_default()
    }

    pub(super) fn own_chain_log_index_add(&self, chain: u64, url: &str) -> Action {
        Action::AddLogIndex { chain: chain.to_string(), url: url.to_string() }
    }

    pub(super) fn own_chain_log_index_remove(&self, chain: u64, url: &str) -> Action {
        Action::RemoveLogIndex { chain: chain.to_string(), url: url.to_string() }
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
            Some(zikaron_seal::ground::Standing::Watch) if self.shell.settings.test_mode() && crate::deploy::in_test_set(chain) => Err(t(Key::FaultWhatTestModeFixed).to_string()),
            Some(zikaron_seal::ground::Standing::Watch) => Ok(()),
            Some(_) => Err(t(Key::FaultWhatChainKept).to_string()),
            None => Err(String::new()),
        }
    }

    pub(super) fn own_chain_more(&self, ui: &mut egui::Ui, f: &mut card::Form, chain: u64) -> Option<OwnChainPress> {
        let c = self.shell.settings.chain(chain)?;
        let bridged = self.bridge_rows(ui, f, chain);
        if c.standing == zikaron_seal::ground::Standing::Write {
            self.own_write_folds(ui, f);
            return bridged;
        }
        if self.shell.settings.test_mode() {
            return bridged;
        }
        let made = f.go(ui, t(Key::ChainMakeWrite), "", true, "").clicked().then_some(OwnChainPress::MakeWrite(chain));
        bridged.or(made)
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
            OwnChainPress::Bridge(from, to) => self.bridge_open(from, to),
            OwnChainPress::Copied => self.toasts.say(t(Key::SaidCopied), Tone::Note, now),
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
        matches!(r, Applied::Endpoints(_) | Applied::RestAdded { .. } | Applied::RestKeyed { .. } | Applied::LogIndexAdded { .. })
    }

    pub(super) fn own_chain_contracts(&self) -> Vec<(String, String)> {
        crate::own::Contract::ALL.iter().map(|k| (t(k.label()).to_string(), crate::own::prefilled(*k, ""))).collect()
    }

    pub(super) fn own_chain_presets(&self) -> Vec<(String, Vec<String>)> {
        crate::deploy::of_kind(crate::deploy::Kind::Preset)
            .filter(|d| !self.own_chain_fixed(d.chain_id) && self.shell.settings.chain(d.chain_id).is_none())
            .map(|d| (t(d.label).to_string(), crate::own::preset_cells(d)))
            .collect()
    }

    pub(super) fn own_chain_record(&self, chain: u64) -> Option<Vec<String>> {
        let c = self.shell.settings.chain(chain)?;
        let mut cells = vec![c.name.clone().unwrap_or_default(), c.chain_id.to_string(), c.from_block.to_string(), c.nodes.join("\n"), c.rest.join(" "), c.log_indexes.join(" ")];
        cells.extend(crate::own::Contract::ALL.iter().map(|k| k.at(c).map(|a| zikaron::hexfmt::encode(&a)).unwrap_or_default()));
        Some(cells)
    }

    pub(super) fn own_chain_said_by(&self, chain: &str, registry: &str, from_block: &str) -> Vec<String> {
        let c = chain.trim().parse::<u64>().ok();
        let mut cells = vec![String::new(), chain.to_string(), from_block.to_string(), String::new(), String::new(), String::new(), registry.to_string()];
        let home = crate::deploy::of_kind(crate::deploy::Kind::Wizard).next().map_or(1, |d| d.chain_id);
        cells.extend(crate::own::Contract::ALL.iter().skip(1).map(|k| c.and_then(|c| k.table(c)).or_else(|| k.table(home)).map(|a| a.hex()).unwrap_or_default()));
        cells[crate::chainpages::INDEXES] = crate::own::index_prefilled(&cells);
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
        let chain = cell(cp::CHAIN).trim().parse::<u64>().unwrap_or_default();
        if let Some(e) = cell(cp::INDEXES).split_whitespace().find_map(|u| crate::action::log_index_refused(chain, u)) {
            return Some((cp::INDEXES, said(&e)));
        }
        None
    }

    pub(super) fn own_chain_add(&self, cells: &[String], index_cleared: bool) -> Action {
        let c = |i: usize| cells.get(i).cloned().unwrap_or_default();
        use crate::chainpages as cp;
        Action::AddChain { name: c(cp::NAME), chain: c(cp::CHAIN), from_block: c(cp::FROM), nodes: c(cp::NODES), rest: String::new(), log_indexes: c(cp::INDEXES), index_cleared, registry: c(cp::CONTRACTS), revocations: c(cp::CONTRACTS + 1), book: c(cp::CONTRACTS + 2) }
    }

    pub(super) fn own_chain_write(&self, cells: &[String], index_cleared: bool) -> Action {
        let c = |i: usize| cells.get(i).cloned().unwrap_or_default();
        use crate::chainpages as cp;
        Action::ChooseChain { name: c(cp::NAME), chain: c(cp::CHAIN), from_block: c(cp::FROM), nodes: c(cp::NODES), rest: String::new(), log_indexes: c(cp::INDEXES), index_cleared, registry: c(cp::CONTRACTS), revocations: c(cp::CONTRACTS + 1), book: c(cp::CONTRACTS + 2) }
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
        let labels = [crate::own::NetPick::Main.shown(), crate::own::NetPick::Custom.shown()];
        let picks = [crate::own::NetPick::Main, crate::own::NetPick::Custom];
        let test = pick == crate::own::NetPick::Test;
        let at = usize::from(pick == crate::own::NetPick::Custom);
        let items: Vec<menu::Item> = labels.iter().enumerate().map(|(i, l)| menu::Item::Row(menu::Row { label: l, check: Some(i == at && !test), ..Default::default() })).collect();
        let mut picked = None;
        let shown = pick.shown();
        f.row_with(ui, None, t(Key::SetChain), "", card::Value::None, |ui| picked = fields::off(ui, test, |ui| menu::menu_key(ui, salt, &shown, false, 160.0, &items)));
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
    pub(super) fn own_gas_payer(&self) -> Option<crate::key::Address> {
        self.shell.anchor
    }

    pub(super) fn own_gas_unit(&self, chain: Option<u64>) -> Option<&'static str> {
        match chain {
            Some(c) => (crate::readnets::known_name(c).is_some() || crate::deploy::KNOWN.iter().any(|d| d.chain_id == c)).then_some(GAS_UNIT),
            None => Some(GAS_UNIT),
        }
    }

    pub(super) fn own_id_middle(&self) -> Option<(&'static str, Mark, String)> {
        let s = &self.shell.settings;
        let said = match s.chain_id() {
            Some(id) => (Mark::Ok, crate::readnets::called(id, s.chain(id).and_then(|c| c.name.as_deref())).head().to_string()),
            None => (Mark::Warn, t(Key::SetNetworkNone).to_string()),
        };
        Some((t(Key::ChainTagWrite), said.0, said.1))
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

pub(super) fn action_word(a: &Action) -> Option<Key> {
    use crate::action::RotateStep as R;
    Some(match a {
        Action::SelfCheck => Key::DoSelfCheck,
        Action::CheckUpdate => Key::UpdateCheckGo,
        Action::FetchUpdate => Key::UpdateFetchGo,
        Action::OpenUpdate => Key::UpdateInstall,
        Action::Measure => Key::TaskArchive,
        Action::SwitchRole { to: crate::roles::Role::Author } => Key::ActToAuthor,
        Action::SwitchRole { to: crate::roles::Role::Grantee } => Key::ActToGrantee,
        Action::ConfirmIdentity { .. } | Action::MakeIdentity { .. } => Key::WizKeyTitle,
        Action::ImportIdentity { .. } => Key::IdDoImportGo,
        Action::SwitchIdentity { .. } => Key::IdSwitchTitle,
        Action::DeleteIdentity { .. } => Key::IdDoDeleteGo,
        Action::SetPin { .. } => Key::WizPinTitle,
        Action::Unlock { .. } => Key::ActUnlock,
        Action::Reseal { .. } => Key::ActReseal,
        Action::ChangePin { .. } => Key::ChangePinTitle,
        Action::RecoverWords { .. } => Key::ActRecoverWords,
        Action::RecoverKeystore { .. } => Key::PinByFile,
        Action::RevealWords { .. } => Key::IdWordsTitle,
        Action::BackupKey { .. } => Key::IdDoBackupGo,
        Action::SetPrimary { .. } => Key::PrimaryTitle,
        Action::ExportBackup { .. } => Key::ActExportBackup,
        Action::PeekBackup { .. } => Key::ActPeekBackup,
        Action::RestoreBackup { .. } => Key::ActRestoreBackup,
        Action::MigrateHome { .. } => Key::TaskMigrate,
        Action::ExportMirror { .. } => Key::DoExportMirrorGo,
        Action::Reconcile => Key::TaskReconcile,
        Action::ReadChain => Key::ActReadGas,
        Action::ReadChainTime => Key::TaskChainTime,
        Action::ReadLedger => Key::TaskLedger,
        Action::Audit => Key::StageCheckLedger,
        Action::TakeContent { .. } | Action::TakeDropped { .. } => Key::TaskTake,
        Action::RecordWork { .. } => Key::TaskRecord,
        Action::EstimateGas { .. } => Key::ActEstimateGas,
        Action::SendBatch { .. } => Key::TaskAnchor,
        Action::BumpFee { .. } => Key::ActBumpFee,
        Action::ExportKit { .. } => Key::U3UseForKit,
        Action::VetAttachments { .. } => Key::TaskVet,
        Action::Peek { .. } => Key::TaskPeek,
        Action::DraftGrant { .. } => Key::U3GrantKey,
        Action::ReadGrants => Key::TaskGrants,
        Action::Revoke { .. } => Key::PageRevoke,
        Action::MigrateGrants => Key::ActMigrateGrants,
        Action::UpgradeCost => Key::ActUpgradeCost,
        Action::Rotate { step: R::Look } => Key::ActRotLook,
        Action::Rotate { step: R::Vet { .. } } => Key::ActRotVet,
        Action::Rotate { step: R::Declare { .. } } => Key::ActRotDeclare,
        Action::Rotate { step: R::Accede { .. } } => Key::RotAccede,
        Action::Rotate { step: R::Withdraw { .. } | R::Cancel } => Key::RotWithdraw,
        Action::Rotate { step: R::Sweep { .. } } => Key::ActRotSweep,
        Action::Rotate { step: R::Enroll { .. } } => Key::PsEnter,
        Action::Rotate { step: R::Hand { .. } | R::Begin { .. } | R::Write | R::Leave { .. } | R::SweepTo { .. } } => return None,
        Action::ReadBook { .. } | Action::ReadOther { diligence: false, .. } => Key::TaskBook,
        Action::Diligence { .. } | Action::ReadOther { diligence: true, .. } => Key::TaskDiligence,
        Action::VerifyWork { .. } => Key::TaskVerify,
        Action::SeeFile { .. } => Key::TaskFingerprint,
        Action::ExtractOriginals { .. } => Key::DoExtract,
        Action::CleanExports { yes } if yes.trim().is_empty() => Key::TaskCleanList,
        Action::CleanExports { .. } => Key::CleanTitle,
        Action::CheckDelivery { .. } => Key::TaskDelivery,
        Action::CheckPayload { .. } => Key::V2TabCheckGrant,
        Action::AuditCheck | Action::AuditOthers => Key::TaskBehind,
        Action::ReviewVault => Key::TaskReview,
        Action::ListHeld => Key::TaskHeld,
        Action::ExportBadge { .. } => Key::TaskBadge,
        Action::ExportGrantFile { .. } => Key::V2ExportGrantFile,
        Action::CheckPublished { .. } => Key::DoCheckPublished,
        Action::FetchLedger { .. } => Key::DoFetchLedger,
        Action::FetchAside { .. } => Key::ActFetchAside,
        Action::CheckTail { .. } => Key::TaskCheckTail,
        Action::AddChain { .. } => Key::ChainAddNetwork,
        Action::ChooseChain { .. } => Key::ActChooseChain,
        Action::CheckChain { .. } => Key::TaskChainCheck,
        Action::ReadChains => Key::TaskChainReads,
        Action::ReadChainGas => Key::TaskChainGas,
        Action::Bridge { estimate: true, .. } => Key::TaskBridgeTrial,
        Action::Bridge { .. } => Key::TaskBridgeSend,
        Action::ReadBridges { .. } => Key::TaskBridgeRead,
        Action::SetCliPath { on: true } => Key::TaskCliPath,
        Action::SetCliPath { on: false } => Key::ActCliPathOff,
        Action::SetCliAlone { .. } => Key::ActCliAlone,
        Action::FaceReread => Key::ActFaceReread,
        Action::FaceHome { .. } => Key::ActFaceHome,
        Action::FaceKey { .. } => Key::ActFaceKey,
        Action::FaceReseat { .. } => Key::PsReseat,
        Action::FaceConsent { .. } => Key::ActFaceConsent,
        Action::CliPassAdd { .. } => Key::CliPassAddGo,
        Action::FaceBooks => Key::TaskFaceBooks,
        Action::FaceRerootMake { .. } => Key::ActRerootMake,
        Action::FaceRerootFee { go: false } => Key::ActRerootEstimate,
        Action::FaceRerootFee { go: true } => Key::ActRerootSend,
        Action::FaceJoined { .. } => Key::TaskFaceJoined,
        Action::Show(_)
        | Action::Quit
        | Action::ReadIdentities
        | Action::NewIdentity
        | Action::DropFresh
        | Action::NameIdentity { .. }
        | Action::ResetEmptyKeybox
        | Action::SetMachineAside
        | Action::Lock
        | Action::HideWords
        | Action::SetAutoLock { .. }
        | Action::Resume
        | Action::CatchUp
        | Action::ChooseNetwork { .. }
        | Action::OpenHome { .. }
        | Action::ChangeHome { .. }
        | Action::SetCap { .. }
        | Action::RecheckAll
        | Action::SetEndpoints { .. }
        | Action::SetLogAsks { .. }
        | Action::Genesis { .. }
        | Action::Adopt { .. }
        | Action::OpenEntry { .. }
        | Action::Annotate { .. }
        | Action::Retract { .. }
        | Action::MoveChain { .. }
        | Action::SetAuditEvery { .. }
        | Action::SetAutoAnchor { .. }
        | Action::SetHideLocalDeletions { .. }
        | Action::SetShowReleased { .. }
        | Action::RegisterRepo { .. }
        | Action::SetKitLink { .. }
        | Action::DropKitCopy { .. }
        | Action::CheckRepo
        | Action::PickKit { .. }
        | Action::QueueEntry { .. }
        | Action::CheckClash { .. }
        | Action::ReadStory { .. }
        | Action::Upgrade
        | Action::RememberAddress { .. }
        | Action::ForgetAddress { .. }
        | Action::SaveSnapshot { .. }
        | Action::ImportGrant { .. }
        | Action::ImportGrantDir { .. }
        | Action::SetUpstream { .. }
        | Action::NoteHeld { .. }
        | Action::SetReviewEvery { .. }
        | Action::SetLang { .. }
        | Action::SetZone { .. }
        | Action::SetAppearance { .. }
        | Action::CopyGrantCode { .. }
        | Action::SetPublish { .. }
        | Action::ViewOldData { .. }
        | Action::LeaveOldData
        | Action::TakeWriter
        | Action::RemoveChain { .. }
        | Action::ListChains
        | Action::ListKits
        | Action::ReadCliPath
        | Action::SetCliAnchor { .. }
        | Action::SetCliDesktop { .. }
        | Action::SetUpdateCheck { .. }
        | Action::SetUpdateFetch { .. }
        | Action::SetUpdateSmall { .. }
        | Action::CancelUpdate
        | Action::CliAloneOff
        | Action::SendAsked { .. }
        | Action::SetProxy { .. }
        | Action::SetRestMode { .. }
        | Action::AddRest { .. }
        | Action::RemoveRest { .. }
        | Action::AddLogIndex { .. }
        | Action::RemoveLogIndex { .. }
        | Action::FaceAccount { .. }
        | Action::FaceName { .. }
        | Action::FaceRelease { .. }
        | Action::CliPassDrop { .. }
        | Action::FaceReroot { .. }
        | Action::FaceOrigin { .. } => return None,
    })
}
