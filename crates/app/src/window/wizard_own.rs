use super::*;
use crate::own::OwnStep;

impl Win {
    pub(super) fn own_wiz_card(&mut self, ui: &mut egui::Ui, st: &mut fields::Stack, o: OwnStep, now: f64) {
        match o {
            OwnStep::Network if self.ux.wiz_own_page => {
                let tabs = self.wiz_tabs();
                let tab = self.ux.wiz_tab.min(tabs.len() - 1);
                let checking = self.own_chain_checking();
                let trouble = self.ux.wiz_trouble.clone();
                let o = self.chain_cells(ui, super::chainpages::CellsAt::Wizard, &tabs.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>(), tab, checking, trouble.as_ref());
                if let Some(i) = o.tab {
                    self.ux.wiz_tab = i;
                    self.ux.wiz_trouble = None;
                    self.ux.wiz_empty.clear();
                    self.chain_cells_put(super::chainpages::CellsAt::Wizard, tabs.get(i).map(|(_, c)| c.clone()).unwrap_or_default());
                } else if o.changed {
                    self.ux.wiz_trouble = None;
                    self.ux.wiz_empty.clear();
                }
            }
            OwnStep::Network => {
                let pick = self.wiz_pick();
                let rows = [crate::own::NetPick::Main.shown(), crate::own::NetPick::Custom.shown()];
                let at = usize::from(pick == crate::own::NetPick::Custom);
                match self.chain_pick(ui, &rows, at, pick == crate::own::NetPick::Test) {
                    Some(super::chainpages::PickHit::Row(i)) => {
                        let p = if i == 1 { crate::own::NetPick::Custom } else { crate::own::NetPick::Main };
                        self.ux.wiz_network = Some(p.name().to_string());
                    }
                    Some(super::chainpages::PickHit::Test(on)) => {
                        let p = if on { crate::own::NetPick::Test } else { crate::own::NetPick::Main };
                        self.ux.wiz_network = Some(p.name().to_string());
                        self.act(Action::ChooseNetwork { name: p.name().to_string() }, now);
                    }
                    None => {}
                }
            }
            OwnStep::Genesis => {
                match self.marked_title() {
                    Some(title) => paint::text(ui, &title, Type::Body, c(C::Ink2)),
                    None => st.field(ui, t(Key::CfWhat), Some(t(Key::U3Optional)), None, |ui, w| fields::line(ui, &mut self.ux.wiz_statement, t(Key::StatementHint), w, fields::Look::default())),
                };
                zikaron_ui::fields::rows(ui, |ui, f| {
                    if f.go(ui, t(Key::AdoptGroup), "", self.shell.home.is_some(), "").clicked() {
                        self.ux.confirm_adopt = true;
                    }
                });
            }
            OwnStep::Gas => self.gas_step_card(ui),
        }
    }

    pub(super) fn own_wiz_keys(&mut self, ui: &mut egui::Ui, o: OwnStep) -> (Option<Action>, bool) {
        match o {
            OwnStep::Network if self.ux.wiz_own_page => {
                let checking = self.own_chain_checking();
                let failed = self.chain_marks(super::chainpages::CellsAt::Wizard).is_some_and(|m| m.iter().any(Option::is_some));
                if self.long_key(ui, t(Key::WizardNext), Role::Primary, crate::chainpages::may_next(failed, checking), crate::task::Kind::ChainCheck) {
                    let empty = self.own_chain_wanted(&self.typed.wiz_cells);
                    if !empty.is_empty() {
                        self.ux.wiz_empty = empty;
                        return (None, false);
                    }
                    let a = self.own_chain_write(&self.typed.wiz_cells, self.ux.wiz_index_cleared);
                    match self.act(a, self.ux.now) {
                        Applied::Started(_) => self.ux.wiz_asked = true,
                        Applied::Trouble(f) => self.ux.wiz_trouble = Some(f),
                        _ => {}
                    }
                }
                (None, false)
            }
            OwnStep::Network => {
                if page::Page::new().primary(ui, t(Key::WizardNext)).1.clicked() {
                    return match self.wiz_pick() {
                        crate::own::NetPick::Custom => {
                            self.wiz_custom_open();
                            (None, false)
                        }
                        p => (Some(Action::ChooseNetwork { name: p.name().to_string() }), true),
                    };
                }
                (None, false)
            }
            OwnStep::Genesis => {
                if self.marked_title().is_some() {
                    if page::Guide::key(ui, t(Key::DoFetchLedger), true).clicked() {
                        self.ux.wizard = None;
                        self.go(Place::Settings(crate::nav::Section::Data), self.ux.now);
                    }
                    return (None, false);
                }
                if page::Guide::key(ui, t(Key::WizGenesisTitle), self.shell.home.is_some()).clicked() {
                    self.ux.confirm_genesis = true;
                }
                (None, false)
            }
            OwnStep::Gas => (self.gas_step_key(ui), false),
        }
    }

    pub(super) fn own_wiz_next(&mut self, o: OwnStep) -> (Option<Action>, bool) {
        if o != OwnStep::Network {
            return (None, true);
        }
        let shown = self.wiz_pick();
        if shown == crate::own::NetPick::Custom && self.ux.wiz_network.as_deref() == Some(crate::deploy::CUSTOM) {
            self.wiz_custom_open();
            return (None, false);
        }
        let held = crate::own::net_pick(self.shell.home.as_ref().map(|_| &self.shell.settings), None, &self.wiz_chosen_raw());
        ((shown != held).then(|| Action::ChooseNetwork { name: shown.name().to_string() }), true)
    }

    fn wiz_chosen_raw(&self) -> String {
        self.wiz_network_chosen().unwrap_or_else(|| crate::machine::pick(&self.shell.machine))
    }

    pub(super) fn wiz_pick(&self) -> crate::own::NetPick {
        crate::own::net_pick(self.shell.home.as_ref().map(|_| &self.shell.settings), self.ux.wiz_network.as_deref(), &self.wiz_chosen_raw())
    }

    fn wiz_tabs(&self) -> Vec<(String, Vec<String>)> {
        let mut tabs: Vec<(String, Vec<String>)> = crate::deploy::of_kind(crate::deploy::Kind::Preset)
            .map(|d| (t(d.label).to_string(), crate::own::preset_cells(d)))
            .collect();
        let own = self.shell.settings.write_chain().filter(|w| crate::own::NetPick::of_chain(w.chain_id) == crate::own::NetPick::Custom).and_then(|w| self.own_chain_record(w.chain_id));
        let blank = crate::chainpages::blank(&self.own_chain_contracts().into_iter().map(|(_, a)| a).collect::<Vec<_>>());
        tabs.push((t(Key::WizFillIn).to_string(), own.unwrap_or(blank)));
        tabs
    }

    fn wiz_custom_open(&mut self) {
        let tabs = self.wiz_tabs();
        self.ux.wiz_own_page = true;
        self.ux.wiz_asked = false;
        self.ux.wiz_trouble = None;
        self.ux.wiz_empty.clear();
        self.ux.wiz_tab = tabs.len() - 1;
        self.chain_cells_put(super::chainpages::CellsAt::Wizard, tabs.last().map(|(_, c)| c.clone()).unwrap_or_default());
    }

    pub(super) fn own_wiz_readable(&self, o: OwnStep) -> bool {
        matches!(o, OwnStep::Network | OwnStep::Gas)
    }

    pub(super) fn own_wiz_made(&self, o: OwnStep) -> Option<(Key, String)> {
        match o {
            OwnStep::Genesis => self.shell.home.as_ref().map(|h| (Key::CfWhere, h.root().display().to_string())),
            OwnStep::Network | OwnStep::Gas => None,
        }
    }

    pub(super) fn own_wiz_turn(&mut self, ctx: &egui::Context, step: crate::nav::Step, done: bool, now: f64) -> bool {
        if step == crate::nav::Step::Network && self.ux.wiz_own_page && self.ux.wiz_asked && !self.own_chain_checking() {
            let chain = self.typed.wiz_cells.get(crate::chainpages::CHAIN).and_then(|c| c.trim().parse::<u64>().ok());
            let passed = self.own_chain_judged(&self.typed.wiz_cells).is_some_and(|v| v.iter().all(Option::is_none));
            self.ux.wiz_asked = false;
            if passed && chain.is_some() && self.shell.settings.chain_id() == chain {
                self.ux.wiz_own_page = false;
                self.ux.wiz_network = None;
                return true;
            }
        }
        self.gas_step_turn(ctx, step == crate::nav::Step::Gas, done, now)
    }

    pub(super) fn genesis_sheet(&mut self, ctx: &egui::Context, now: f64) {
        if !self.ux.confirm_genesis {
            return;
        }
        let root = self.shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default();
        let blank = self.ux.wiz_statement.trim().is_empty();
        let said = if blank { t(Key::CfBlank).to_string() } else { self.ux.wiz_statement.clone() };
        let (mut go, mut close) = (false, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("create-ledger", tk::SHEET_W),
            self,
            |ui, _me| {
                sheet::title(ui, t(Key::WizGenesisTitle), "");
                fields::stack(ui, |ui, _st| {
                    let copied = zikaron_ui::fields::rows(ui, |ui, f| {
                        let _ = f.info(ui, t(Key::CfWhat), if blank { card::Show::Empty(&said) } else { card::Show::Text(&said) });
                        let _ = f.info(ui, t(Key::CfCost), card::Show::Text(t(Key::CfCostLocal)));
                        f.info(ui, t(Key::CfWhere), if root.is_empty() { card::Show::Empty(t(Key::PickNone)) } else { card::Show::Copy(&root) })
                    });
                    tell_copied(ui.ctx(), copied);
                });
            },
            |ui, _me| {
                go = page::Pen::new().press(ui, t(Key::WizGenesisTitle), true).clicked();
                close = foot_cancel(ui, true);
            },
        );
        if close || out.esc {
            self.ux.confirm_genesis = false;
        } else if go {
            self.ux.confirm_genesis = false;
            self.act(Action::Genesis { statement: self.ux.wiz_statement.clone() }, now);
        }
    }

    pub(super) fn wizard_adopt_sheet(&mut self, ctx: &egui::Context, now: f64) {
        if !self.ux.confirm_adopt {
            return;
        }
        if self.ux.wiz_adopt.trim().is_empty() {
            self.ux.wiz_adopt = self.shell.documents.clone();
        }
        let (mut go, mut close, mut picked) = (false, false, None);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("wizard-adopt", tk::SHEET_W),
            self,
            |ui, me| {
                sheet::title(ui, t(Key::AdoptGroup), "");
                zikaron_ui::fields::rows(ui, |ui, f| f.folder(ui, t(Key::WizAdoptFolder), &me.ux.wiz_adopt, t(Key::PickNone)));
            },
            |ui, me| {
                go = page::Pen::new().press(ui, t(Key::DoAdopt), !me.ux.wiz_adopt.trim().is_empty()).clicked();
                close = foot_cancel(ui, true);
                picked = foot_pick(ui, "wizard-adopt", crate::platform::Pick::Folder);
            },
        );
        if let Some(p) = picked {
            self.ux.wiz_adopt = p;
        }
        if close || out.esc {
            self.ux.confirm_adopt = false;
        } else if go {
            self.ux.confirm_adopt = false;
            self.act(Action::Adopt { dir: self.ux.wiz_adopt.trim().to_string() }, now);
        }
    }
}
