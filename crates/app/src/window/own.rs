use super::*;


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

    pub(super) fn own_card_more(&self, seat: crate::roles::Role) -> Option<String> {
        let _ = seat;
        None
    }

    pub(super) fn own_tag(&self, row: &crate::identity::Row) -> Option<&'static str> {
        let _ = row;
        None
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

impl Win {
    pub(super) fn own_chain_ids(&self) -> Vec<(u64, (String, String), u8)> {
        self.seen().own_chain_ids()
    }

    pub(super) fn own_chain_fixed(&self, chain: u64) -> bool {
        self.seen().own_chain_fixed(chain)
    }

    pub(super) fn own_chain_tag(&self, chain: u64) -> Option<(String, PillTone)> {
        self.seen().own_chain_tag(chain)
    }

    pub(super) fn own_chain_online(&self, chain: u64) -> Option<(String, PillTone, bool)> {
        self.seen().own_chain_online(chain)
    }

    pub(super) fn own_chain_nodes(&self, chain: u64) -> Vec<String> {
        self.seen().own_chain_nodes(chain)
    }

    pub(super) fn own_chain_log_indexes(&self, chain: u64) -> Vec<(String, bool)> {
        self.seen().own_chain_log_indexes(chain)
    }

    pub(super) fn own_chain_log_index_add(&self, chain: u64, url: &str) -> Action {
        Action::AddLogIndex { chain: chain.to_string(), url: url.to_string() }
    }

    pub(super) fn own_chain_log_index_remove(&self, chain: u64, url: &str) -> Action {
        Action::RemoveLogIndex { chain: chain.to_string(), url: url.to_string() }
    }

    pub(super) fn own_chain_rest(&self, chain: u64) -> Option<Vec<(String, String, String)>> {
        self.seen().own_chain_rest(chain)
    }

    pub(super) fn own_chain_registry(&self, chain: u64) -> Vec<(String, String)> {
        self.seen().own_chain_registry(chain)
    }

    pub(super) fn own_chain_removable(&self, chain: u64) -> Result<(), String> {
        self.seen().own_chain_removable(chain)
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
        self.seen().own_chain_node_refused(chain, typed, nodes)
    }

    pub(super) fn own_chain_rest_refused(&self, chain: u64, base: &str, key: &crate::secret::Secret) -> Option<(bool, String)> {
        self.seen().own_chain_rest_refused(chain, base, key)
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
        self.seen().own_chain_contracts()
    }

    pub(super) fn own_chain_presets(&self) -> Vec<(String, Vec<String>)> {
        self.seen().own_chain_presets()
    }

    pub(super) fn own_chain_record(&self, chain: u64) -> Option<Vec<String>> {
        self.seen().own_chain_record(chain)
    }

    pub(super) fn own_chain_said_by(&self, chain: &str, registry: &str, from_block: &str) -> Vec<String> {
        self.seen().own_chain_said_by(chain, registry, from_block)
    }

    pub(super) fn own_chain_judged(&self, cells: &[String]) -> Option<Vec<Option<String>>> {
        self.seen().own_chain_judged(cells)
    }

    pub(super) fn own_chain_said(&self, cells: &[String]) -> Option<String> {
        self.seen().own_chain_said(cells)
    }

    pub(super) fn own_chain_checking(&self) -> bool {
        self.seen().own_chain_checking()
    }

    pub(super) fn own_chain_landed(&self, cells: &[String]) -> bool {
        self.seen().own_chain_landed(cells)
    }

    pub(super) fn own_chain_wanted(&self, cells: &[String]) -> Vec<usize> {
        self.seen().own_chain_wanted(cells)
    }

    pub(super) fn own_chain_cell_of(&self, f: &crate::fault::Fault, cells: &[String]) -> Option<(usize, String)> {
        self.seen().own_chain_cell_of(f, cells)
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
        self.seen().own_key_rows(row, seat)
    }

    pub(super) fn own_details(&self, seated: bool, seat: crate::roles::Role) -> Vec<(&'static str, Val)> {
        self.seen().own_details(seated, seat)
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
        self.seen().own_gas_payer()
    }

    pub(super) fn own_id_middle(&self) -> Option<(&'static str, Mark, String)> {
        self.seen().own_id_middle()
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
