use super::*;
use crate::chainpages as cp;
use zikaron_ui::sheetparts as parts;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum CellsAt {
    Sheet,
    Wizard,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PickHit {
    Row(usize),
    Test(bool),
}

pub(super) struct CellsOut {
    pub changed: bool,
    pub tab: Option<usize>,
}

pub(super) fn with_unit(amount: &str, unit: Option<&str>) -> String {
    match unit {
        Some(unit) => format!("{amount} {unit}"),
        None => amount.to_string(),
    }
}

impl Win {
    pub(super) fn chain_page(&mut self, ui: &mut egui::Ui, now: f64) {
        let shown = cp::order(self.own_chain_ids(), |c| c.2);
        let chains: Vec<u64> = shown.iter().map(|c| c.0).collect();
        let online = cp::Online::of(&chains, |c| self.own_chain_online(c).map(|o| o.2));
        let (title, tint) = match (online.chains, online.read, online.all()) {
            (0, _, _) => (t(Key::SetNetworkNone).to_string(), card::Tint::Warn),
            (1, 0, _) => (format!("{} \u{b7} {}", t(Key::ChainOne), t(Key::SetNotRead)), card::Tint::Blue),
            (n, 0, _) => (format!("{} \u{b7} {}", fill1(Key::ChainsCount, &n.to_string()), t(Key::SetNotRead)), card::Tint::Blue),
            (1, _, true) => (t(Key::ChainOneUp).to_string(), card::Tint::Ok),
            (1, _, false) => (t(Key::ChainOneDown).to_string(), card::Tint::Warn),
            (n, _, true) => (fill1(Key::ChainsOnlineAll, &n.to_string()), card::Tint::Ok),
            (n, _, false) => (fill2(Key::ChainsOnlineSome, &n.to_string(), &online.up.to_string()), card::Tint::Warn),
        };
        let task = self.own_net_task();
        let phase = self.phase_of(task);
        let mut read = false;
        stagger(ui, 0, |ui| {
            card::form(ui, |ui, f| {
                read = f.summary(ui, Glyph::Globe, tint, &title, None, "", |ui| own_net_key(ui, chains.is_empty(), phase));
            });
            self.stage_line(ui, task);
        });
        if read {
            self.own_net_go(now);
        }
        for (i, (chain, (name, sub), _)) in shown.iter().enumerate() {
            stagger(ui, 1 + i.min(3), |ui| self.chain_group(ui, *chain, name, sub, now));
        }
        let mut open = false;
        stagger(ui, 4, |ui| card::form(ui, |ui, f| open = f.add_glyph(ui, Glyph::Plus, t(Key::ChainAddNetwork)).clicked()));
        if open {
            self.chain_sheet_open(None);
        }
    }

    pub(super) fn write_gas_words(&self, amount: &str) -> String {
        self.gas_words(self.shell.settings.chain_id(), amount)
    }

    pub(super) fn gas_words(&self, chain: Option<u64>, amount: &str) -> String {
        with_unit(amount, self.own_gas_unit(chain))
    }

    pub(super) fn fee_words(&self, chain: Option<u64>, wei: u128) -> String {
        self.gas_words(chain, &eth_cap(wei))
    }

    pub(super) fn basis_fee_words(&self, wei: u128) -> String {
        self.basis_gas_words(&eth_cap(wei))
    }

    pub(super) fn basis_gas_words(&self, amount: &str) -> String {
        let units: Vec<Option<&str>> = self.shell.settings.ground().chains().into_iter().map(|c| self.own_gas_unit(Some(c))).collect();
        let unit = match units.split_first() {
            None => self.own_gas_unit(None),
            Some((first, rest)) if rest.iter().all(|u| u == first) => *first,
            Some(_) => None,
        };
        with_unit(amount, unit)
    }

    fn chain_gas_said(&self, chain: u64, payer: &crate::key::Address) -> (Mark, zikaron_ui::layer::Amount) {
        let held = |w: u128| (if w > 0 { Mark::Ok } else { Mark::Warn }, held_amount(w, |x| self.gas_words(Some(chain), x)));
        if Some(chain) == self.shell.settings.chain_id() {
            return match self.chain_read() {
                Err(f) => (Mark::Bad, no_amount(fill1(Key::SetReadFailedNow, f.human()))),
                Ok(Some(Done::Chain { gas_wei: Some(w), .. })) => held(*w),
                _ => (Mark::Todo, no_amount(t(Key::SetNotRead))),
            };
        }
        match self.shell.chain_gas.of(chain, payer) {
            Some(crate::chainpages::Gas::Held(w)) => held(*w),
            Some(crate::chainpages::Gas::Failed(why)) => (Mark::Bad, no_amount(fill1(Key::SetReadFailedNow, why.spoken()))),
            None => (Mark::Todo, no_amount(t(Key::SetNotRead))),
        }
    }

    fn chain_group(&mut self, ui: &mut egui::Ui, chain: u64, name: &str, sub: &str, now: f64) {
        let tag = self.own_chain_tag(chain);
        let online = self.own_chain_online(chain);
        let removable = self.own_chain_removable(chain).is_ok();
        let mut pills: Vec<(&str, PillTone)> = Vec::new();
        if let Some((w, tone)) = &tag {
            pills.push((w.as_str(), *tone));
        }
        if let Some((w, tone, _)) = &online {
            pills.push((w.as_str(), *tone));
        }
        let mut remove = false;
        let gap = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        card::chain_head(ui, name, sub, &pills, |ui| {
            if removable {
                remove = key::key(ui, t(Key::KitRemove), Role::Plain, true).clicked();
            }
        });
        let nodes = self.own_chain_nodes(chain);
        let rest = self.own_chain_rest(chain);
        let registry = self.own_chain_registry(chain);
        let indexes = self.own_chain_log_indexes(chain);
        let index_err = self.ux.index_err.get(&chain).cloned();
        let (mut index_gone, mut index_add) = (None, false);
        let node_err = self.ux.node_err.get(&chain).cloned();
        let rest_err = self.ux.rest_err.get(&chain).cloned();
        let (mut node_gone, mut node_add, mut rest_gone, mut rest_add) = (None, false, None, false);
        let mut copied = None;
        let mut more = None;
        card::form(ui, |ui, f| {
            f.keep(ui);
            for (i, url) in nodes.iter().enumerate() {
                f.key(("chain-node", chain, url));
                let (row, gone) = f.line(ui, None, url, "", false, false, c(C::Ink), |ui| zikaron_ui::button::icon_key(ui, Glyph::No, 26.0, true, t(Key::KitRemove)).clicked());
                let _ = zikaron_ui::layer::tip(row, url);
                if gone {
                    node_gone = Some(i);
                }
            }
            f.key(("chain-node-add", chain));
            f.panel(ui, |ui| {
                fields::stack(ui, |ui, st| {
                    let look = fields::Look { mono: true, bad: node_err.is_some(), ..Default::default() };
                    let line = node_err.as_ref().map(|e| (e.spoken(), true));
                    let typed = self.typed.node_new.entry(chain).or_default();
                    let (resp, hit) = st.field(ui, t(Key::NetRpcAdd), None, line, |ui, w| fields::joined(ui, typed, "https://\u{2026}", w, look, Some(|ui: &mut egui::Ui| fields::inner_key(ui, t(Key::ReadNetAdd), None).clicked())));
                    if resp.changed() {
                        self.ux.node_err.remove(&chain);
                    }
                    node_add = hit.unwrap_or(false) || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                });
            });
            for (url, in_use) in &indexes {
                f.key(("chain-index", chain, url));
                f.tag_next(t(Key::NetLogIndexTitle));
                let sub = if *in_use { "" } else { t(Key::NetLogIndexIdle) };
                let (row, gone) = f.line(ui, None, url, sub, false, false, c(C::Ink), |ui| zikaron_ui::button::icon_key(ui, Glyph::No, 26.0, true, t(Key::KitRemove)).clicked());
                let _ = zikaron_ui::layer::tip(row, url);
                if gone {
                    index_gone = Some(url.clone());
                }
            }
            f.key(("chain-index-add", chain));
            f.panel(ui, |ui| {
                fields::stack(ui, |ui, st| {
                    let look = fields::Look { mono: true, bad: index_err.is_some(), ..Default::default() };
                    let line = Some(index_err.as_ref().map_or((t(Key::NetLogIndexNote), false), |e| (e.spoken(), true)));
                    let typed = self.typed.index_new.entry(chain).or_default();
                    let (resp, hit) = st.field(ui, t(Key::NetLogIndexAdd), None, line, |ui, w| fields::joined(ui, typed, "https://\u{2026}", w, look, Some(|ui: &mut egui::Ui| fields::inner_key(ui, t(Key::ReadNetAdd), None).clicked())));
                    if resp.changed() {
                        self.ux.index_err.remove(&chain);
                    }
                    index_add = hit.unwrap_or(false) || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                });
            });
            for (label, at) in &registry {
                f.key(("chain-registry", chain, label));
                if let Some(c) = f.info(ui, label, card::Show::Short(at)) {
                    copied = Some(c);
                }
            }
            if let Some(payer) = self.own_gas_payer() {
                f.key(("chain-gas", chain));
                let (m, said) = self.chain_gas_said(chain, &payer);
                let _ = f.info(ui, t(Key::IdGas), card::Show::MarkAmount(m, &said));
            }
            more = self.own_chain_more(ui, f, chain);
        });
        ui.spacing_mut().item_spacing.y = gap;
        if let Some(rows) = &rest {
            ui.add_space(gap);
            card::section(ui, t(Key::NetRestTitle), "", |ui| {
                card::form(ui, |ui, f| {
                    f.keep(ui);
                    for (base, sub, service) in rows {
                        f.key(("chain-rest", chain, base));
                        f.tag_next(service);
                        let (row, gone) = f.line(ui, None, base, sub, false, false, c(C::Ink), |ui| zikaron_ui::button::icon_key(ui, Glyph::No, 26.0, true, t(Key::KitRemove)).clicked());
                        let _ = zikaron_ui::layer::tip(row, base);
                        if gone {
                            rest_gone = Some(base.clone());
                        }
                    }
                    f.key(("chain-rest-add", chain));
                    f.panel(ui, |ui| {
                        fields::stack(ui, |ui, st| {
                            let mono = fields::Look { mono: true, ..Default::default() };
                            let at = |key: bool| rest_err.as_ref().filter(|(k, _)| *k == key).map(|(_, e)| (e.spoken(), true));
                            let (b, k) = self.typed.rest_new.entry(chain).or_default();
                            let base = st.field(ui, t(Key::NetRestBase), None, at(false), |ui, w| fields::line(ui, b, REST_HINT, w, mono));
                            let key = st.field(ui, t(Key::NetRestKey), None, at(true), |ui, w| input::secret_line_w_marked(ui, k, "", w, false));
                            if base.changed() || key.changed() {
                                self.ux.rest_err.remove(&chain);
                            }
                            let enter = key.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            rest_add = st.foot(ui, |ui| key::key(ui, t(Key::ReadNetAdd), Role::Secondary, true).clicked()) || enter;
                        });
                    });
                });
            });
        }
        ui.add_space(gap);
        tell_copied(ui.ctx(), copied);
        if remove {
            let a = self.own_chain_remove(chain);
            self.act(a, now);
            return;
        }
        if let Some(p) = more {
            self.own_chain_pressed(p, now);
            return;
        }
        if let Some(i) = node_gone {
            let left: Vec<String> = nodes.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, u)| u.clone()).collect();
            self.ux.node_err.remove(&chain);
            let a = self.own_chain_nodes_set(chain, &left);
            self.act(a, now);
            return;
        }
        if node_add {
            self.chain_node_add(chain, &nodes, now);
            return;
        }
        if let Some(url) = index_gone {
            self.ux.index_err.remove(&chain);
            let a = self.own_chain_log_index_remove(chain, &url);
            self.act(a, now);
            return;
        }
        if index_add {
            self.chain_index_add(chain, now);
            return;
        }
        if let Some(base) = rest_gone {
            self.ux.rest_err.remove(&chain);
            let a = self.own_chain_rest_remove(chain, &base);
            self.act(a, now);
            return;
        }
        if rest_add {
            self.chain_rest_add(chain, now);
        }
    }

    pub(super) fn chain_node_add(&mut self, chain: u64, nodes: &[String], now: f64) {
        let typed = self.typed.node_new.get(&chain).cloned().unwrap_or_default();
        match self.own_chain_node_refused(chain, &typed, nodes) {
            Some(_) => {
                let said = crate::lang::both_of(|| self.own_chain_node_refused(chain, &typed, nodes).unwrap_or_default());
                self.ux.node_err.insert(chain, said);
            }
            None => {
                let mut all = nodes.to_vec();
                let url = typed.trim();
                all.push(url.strip_prefix(&format!("{chain}=")).unwrap_or(url).to_string());
                let a = self.own_chain_nodes_set(chain, &all);
                let r = self.act(a, now);
                if self.own_chain_saved(&r) {
                    self.typed.node_new.remove(&chain);
                    self.ux.node_err.remove(&chain);
                }
            }
        }
    }

    pub(super) fn chain_index_add(&mut self, chain: u64, now: f64) {
        let typed = self.typed.index_new.get(&chain).cloned().unwrap_or_default();
        if typed.trim().is_empty() {
            return;
        }
        if crate::action::log_index_refused(chain, &typed).is_some() {
            let said = crate::lang::both_of(|| crate::action::log_index_refused(chain, &typed).map(|f| if f.tail().is_empty() { f.human().to_string() } else { f.tail().to_string() }).unwrap_or_default());
            self.ux.index_err.insert(chain, said);
            return;
        }
        let a = self.own_chain_log_index_add(chain, typed.trim());
        let r = self.act(a, now);
        if self.own_chain_saved(&r) {
            self.typed.index_new.remove(&chain);
            self.ux.index_err.remove(&chain);
        }
    }

    pub(super) fn chain_rest_add(&mut self, chain: u64, now: f64) {
        let (base, key) = self.typed.rest_new.get(&chain).cloned().unwrap_or_default();
        if let Some((keyed, _)) = self.own_chain_rest_refused(chain, base.trim(), &key) {
            let said = crate::lang::both_of(|| self.own_chain_rest_refused(chain, base.trim(), &key).map(|(_, e)| e).unwrap_or_default());
            self.ux.rest_err.insert(chain, (keyed, said));
            return;
        }
        let a = self.own_chain_rest_add(chain, base.trim(), key);
        let r = self.act(a, now);
        if self.own_chain_saved(&r) {
            self.typed.rest_new.remove(&chain);
            self.ux.rest_err.remove(&chain);
        }
    }

    pub(super) fn chain_sheet_open(&mut self, from: Option<Vec<String>>) {
        self.sheets_clear();
        self.ux.chain_sheet = true;
        self.ux.chain_asked = false;
        self.ux.chain_trouble = None;
        self.ux.chain_empty.clear();
        let presets = self.own_chain_presets();
        match from {
            Some(cells) => {
                self.ux.chain_tab = presets.len();
                self.chain_cells_put(CellsAt::Sheet, cells);
            }
            None => {
                self.ux.chain_tab = 0;
                let cells = presets.first().map(|(_, c)| c.clone()).unwrap_or_else(|| cp::blank(&self.chain_defaults()));
                self.chain_cells_put(CellsAt::Sheet, cells);
            }
        }
    }

    pub(super) fn chain_sheet_shut(&mut self) {
        self.ux.chain_sheet = false;
        self.ux.chain_asked = false;
        self.ux.chain_trouble = None;
        self.ux.chain_empty.clear();
    }

    pub(super) fn chain_cells_put(&mut self, at: CellsAt, cells: Vec<String>) {
        let kept = cells.get(cp::CHAIN).and_then(|c| c.trim().parse::<u64>().ok()).filter(|c| self.own_chain_record(*c).as_ref() == Some(&cells)).and_then(|c| self.shell.settings.chain(c));
        let cleared = kept.is_some_and(crate::own::index_cleared);
        let edited = cleared || crate::own::index_edited(&cells);
        match at {
            CellsAt::Sheet => (self.typed.chain_cells, self.ux.chain_index_edited, self.ux.chain_index_cleared) = (cells, edited, cleared),
            CellsAt::Wizard => (self.typed.wiz_cells, self.ux.wiz_index_edited, self.ux.wiz_index_cleared) = (cells, edited, cleared),
        }
    }

    fn chain_defaults(&self) -> Vec<String> {
        self.own_chain_contracts().into_iter().map(|(_, at)| at).collect()
    }

    pub(super) fn chain_marks(&self, at: CellsAt) -> Option<Vec<Option<String>>> {
        let cells = match at {
            CellsAt::Sheet => &self.typed.chain_cells,
            CellsAt::Wizard => &self.typed.wiz_cells,
        };
        self.own_chain_judged(cells)
    }

    pub(super) fn chain_cells_said(&self, at: CellsAt) -> Option<String> {
        let cells = match at {
            CellsAt::Sheet => &self.typed.chain_cells,
            CellsAt::Wizard => &self.typed.wiz_cells,
        };
        self.own_chain_said(cells)
    }

    pub(super) fn chain_cells(&mut self, ui: &mut egui::Ui, at: CellsAt, tabs: &[String], tab: usize, checking: bool, trouble: Option<&crate::fault::Fault>) -> CellsOut {
        let contracts = self.own_chain_contracts();
        let marks = self.chain_marks(at);
        let empty = match at {
            CellsAt::Sheet => self.ux.chain_empty.clone(),
            CellsAt::Wizard => self.ux.wiz_empty.clone(),
        };
        let locked = tab + 1 < tabs.len();
        let said = self.chain_cells_said(at);
        let bad_at = trouble.and_then(|f| self.own_chain_cell_of(f, match at {
            CellsAt::Sheet => &self.typed.chain_cells,
            CellsAt::Wizard => &self.typed.wiz_cells,
        }));
        let mut out = CellsOut { changed: false, tab: None };
        if tabs.len() > 1 {
            let cells: Vec<seg::Cell> = tabs.iter().map(|w| seg::Cell::from(w.as_str())).collect();
            out.tab = seg::seg(ui, "chain-cells-tabs", &cells, tab).filter(|i| *i != tab);
            ui.add_space(tk::S4);
        }
        if let Some(s) = said.as_deref() {
            states::banner(ui, states::Banner::Bad, s, |_| ());
            ui.add_space(tk::S2);
        } else if let Some(f) = trouble.filter(|_| bad_at.is_none()) {
            states::banner(ui, states::Banner::Bad, f.human(), |_| ());
            ui.add_space(tk::S2);
        }
        let (cells, index_edited, index_cleared) = match at {
            CellsAt::Sheet => (&mut self.typed.chain_cells, &mut self.ux.chain_index_edited, &mut self.ux.chain_index_cleared),
            CellsAt::Wizard => (&mut self.typed.wiz_cells, &mut self.ux.wiz_index_edited, &mut self.ux.wiz_index_cleared),
        };
        if cells.len() < cp::CONTRACTS + contracts.len() {
            cells.resize(cp::CONTRACTS + contracts.len(), String::new());
        }
        let bad = |i: usize| empty.contains(&i) || bad_at.as_ref().is_some_and(|(k, _)| *k == i);
        let line_of = |i: usize| -> Option<(&str, bool)> {
            if let Some((_, w)) = bad_at.as_ref().filter(|(k, _)| *k == i) {
                Some((w.as_str(), true))
            } else if empty.contains(&i) {
                Some(("", true))
            } else {
                None
            }
        };
        let (mut changed, mut index_changed) = (false, false);
        let was_chain = cells[cp::CHAIN].clone();
        let had_preset = crate::own::index_preset_in(cells);
        let (head, tail) = cells.split_at_mut(cp::CONTRACTS);
        let [name, chain_cell, from_cell, nodes_cell, _, index_cell] = head else { return out };
        fields::stack(ui, |ui, st| {
            let look = |i: usize, mono: bool, lockable: bool| fields::Look { mono, bad: bad(i), read_only: locked && lockable, ..Default::default() };
            let (a, (b, from)) = st.pair(
                ui,
                |ui, st| st.field(ui, t(Key::ReadNetName), None, line_of(cp::NAME), |ui, w| fields::line(ui, name, "", w, look(cp::NAME, false, true))),
                |ui, st| {
                    st.pair(
                        ui,
                        |ui, st| st.field(ui, t(Key::BasisChain), None, line_of(cp::CHAIN), |ui, w| fields::line(ui, chain_cell, "", w, look(cp::CHAIN, true, true))),
                        |ui, st| st.field(ui, t(Key::BasisFrom), None, line_of(cp::FROM), |ui, w| fields::line(ui, from_cell, "", w, look(cp::FROM, true, true))),
                    )
                },
            );
            changed |= a.changed() || b.changed() || from.changed();
            changed |= st.field(ui, t(Key::NetRpcTitle), Some(t(Key::OnePerLine)), line_of(cp::NODES), |ui, _| input::area_hint(ui, nodes_cell, 2, "https://\u{2026}")).changed();
            index_changed = st.field(ui, t(Key::NetLogIndexTitle), None, line_of(cp::INDEXES), |ui, w| fields::line(ui, index_cell, "https://\u{2026}", w, look(cp::INDEXES, true, false))).changed();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = tk::S2;
                let label_w = contracts.iter().map(|(l, _)| zikaron_ui::paint::galley(ui, l, Type::Note, c(C::Ink2)).size().x).fold(0.0_f32, f32::max).ceil() + tk::S3;
                for (k, ((label, _), cell)) in contracts.iter().zip(tail.iter_mut()).enumerate() {
                    let i = cp::CONTRACTS + k;
                    let m = if checking {
                        Some(Mark::Busy)
                    } else {
                        marks.as_ref().and_then(|v| v.get(k)).map(|x| if x.is_none() { Mark::Ok } else { Mark::Bad })
                    };
                    let failed = matches!(m, Some(Mark::Bad));
                    let look = fields::Look { mono: true, bad: bad(i) || failed, read_only: locked, ..Default::default() };
                    changed |= fields::marked(ui, label, label_w, cell, "0x\u{2026}", look, m).changed();
                }
            });
        });
        if cells[cp::CHAIN] != was_chain {
            crate::own::refill(cells, &was_chain);
        }
        if index_changed {
            *index_cleared = (*index_cleared || had_preset) && !crate::own::index_preset_in(cells);
            *index_edited = *index_cleared || crate::own::index_edited(cells);
        } else if changed && !*index_edited {
            cells[cp::INDEXES] = crate::own::index_prefilled(cells);
        }
        out.changed = changed || index_changed;
        out
    }

    pub(super) fn chain_add_sheet(&mut self, ctx: &egui::Context, now: f64) {
        if !self.ux.chain_sheet {
            return;
        }
        let presets = self.own_chain_presets();
        let mut tabs: Vec<String> = presets.iter().map(|(l, _)| l.clone()).collect();
        tabs.push(t(Key::U3Custom).to_string());
        let tab = self.ux.chain_tab.min(tabs.len() - 1);
        let checking = self.own_chain_checking();
        let trouble = self.ux.chain_trouble.clone();
        if self.ux.chain_asked && !checking && self.own_chain_landed(&self.typed.chain_cells) {
            self.chain_sheet_shut();
            return;
        }
        let failed_here = self.chain_marks(CellsAt::Sheet).is_some_and(|m| m.iter().any(Option::is_some));
        let why = if failed_here { self.chain_cells_said(CellsAt::Sheet).unwrap_or_default() } else { String::new() };
        let (mut go, mut close, mut picked, mut edited) = (false, false, None, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("chain-add", tk::SHEET_WIDE),
            self,
            |ui, me| {
                sheet::title(ui, t(Key::ChainAddNetwork), "");
                let o = me.chain_cells(ui, CellsAt::Sheet, &tabs, tab, checking, trouble.as_ref());
                picked = o.tab;
                edited = o.changed;
            },
            |ui, _me| {
                let phase = if checking { Phase::Busy { frac: None } } else { Phase::Idle };
                go = key::show(ui, key::Key::new(t(Key::WizardNext), Role::Primary).enabled(cp::may_next(failed_here, checking)).phase(phase).why(&why)).clicked();
                close = foot_cancel(ui, true);
            },
        );
        if let Some(i) = picked {
            self.ux.chain_tab = i;
            self.ux.chain_trouble = None;
            self.ux.chain_empty.clear();
            let cells = presets.get(i).map(|(_, c)| c.clone()).unwrap_or_else(|| cp::blank(&self.chain_defaults()));
            self.chain_cells_put(CellsAt::Sheet, cells);
            return;
        }
        if edited {
            self.ux.chain_trouble = None;
            self.ux.chain_empty.clear();
        }
        if close || out.esc {
            self.chain_sheet_shut();
        } else if go {
            let empty = self.own_chain_wanted(&self.typed.chain_cells);
            if !empty.is_empty() {
                self.ux.chain_empty = empty;
                return;
            }
            let a = self.own_chain_add(&self.typed.chain_cells, self.ux.chain_index_cleared);
            match self.act(a, now) {
                Applied::Started(_) => self.ux.chain_asked = true,
                Applied::Trouble(f) => self.ux.chain_trouble = Some(f),
                _ => {}
            }
        }
    }

    pub(super) fn chain_pick(&mut self, ui: &mut egui::Ui, rows: &[String], at: usize, test_on: bool) -> Option<PickHit> {
        let mut hit = None;
        fields::off(ui, test_on, |ui| {
            zikaron_ui::fields::rows(ui, |ui, f| {
                for (i, title) in rows.iter().enumerate() {
                    let on = i == at && !test_on;
                    let (resp, _) = f.line(ui, None, title, "", false, false, c(C::Ink), |ui| parts::radio(ui, &format!("chain-pick-{i}"), on));
                    let r = ui.interact(resp.rect, egui::Id::new(("chain-pick", i)), egui::Sense::click());
                    if r.clicked() {
                        hit = Some(PickHit::Row(i));
                    }
                    let _ = r.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
            });
        });
        zikaron_ui::fields::rows(ui, |ui, f| {
            if f.switch(ui, t(Key::ChainTagTest), "", test_on, true) {
                hit = Some(PickHit::Test(!test_on));
            }
        });
        hit
    }
}

const REST_HINT: &str = "https://api.etherscan.io/v2/api";
