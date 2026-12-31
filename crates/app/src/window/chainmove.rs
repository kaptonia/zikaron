use super::*;
use zikaron_ui::sheetparts as parts;

impl Win {
    pub(super) fn chain_move_open(&mut self, chain: u64, now: f64) {
        self.sheets_clear();
        self.ux.move_trouble = None;
        let count = match crate::action::to_carry(&self.shell, chain) {
            Ok(n) => n,
            Err(f) => {
                self.ux.move_trouble = Some(f);
                None
            }
        };
        self.ux.chain_move = Some((chain, count));
        if count.is_some() && self.shell.audit_report_in_step().is_none() && !self.shell.tasks.in_flight(crate::task::Kind::Audit) {
            self.act_said(Action::Audit, Some(Key::ChainMakeWrite), now);
        }
    }

    pub(super) fn chain_move_sheet(&mut self, ctx: &egui::Context, now: f64) {
        let Some((chain, count)) = self.ux.chain_move else { return };
        let s = &self.shell.settings;
        let named = |c: &zikaron_seal::ground::Chain| crate::readnets::called(c.chain_id, c.name.as_deref()).whole();
        let from = s.write_chain().map(named).unwrap_or_else(|| t(Key::SetNone).to_string());
        let Some(target) = s.chain(chain).cloned() else {
            self.ux.chain_move = None;
            return;
        };
        let to = named(&target);
        let first = count.filter(|n| *n > 0).map(|n| fill2(Key::ChainMoveFirstSaid, &n.to_string(), &crate::readnets::chain_name(target.chain_id, target.name.as_deref())));
        let in_flight = self.shell.queue.items.iter().any(|q| q.step.in_flight());
        let auditing = self.shell.tasks.in_flight(crate::task::Kind::Audit);
        let in_step = count.is_none() || self.shell.audit_report_in_step().is_some();
        let held = in_flight.then(|| crate::fault::Fault::known(crate::fault::Known::InFlight, crate::lang::both_of(|| t(Key::TaskAnchor).to_string())));
        let behind = (!in_step && !auditing).then(|| if self.shell.audit.is_none() { crate::fault::Fault::known(crate::fault::Known::NotAudited, String::new()) } else { crate::own::behind(&self.shell) });
        let silent = behind.as_ref().filter(|_| !crate::own::silent(&self.shell).is_empty()).map(|f| [f.human(), &f.next()].join(if crate::lang::lang() == crate::lang::Lang::En { " " } else { "" }));
        let why = held.or(behind).map(|f| f.human().to_string()).unwrap_or_default();
        let trouble = self.ux.move_trouble.clone();
        let (mut go, mut close) = (false, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("chain-move", tk::SHEET_W),
            self,
            |ui, _me| {
                sheet::title(ui, t(Key::ChainMoveTitle), "");
                if let Some(f) = &trouble {
                    states::banner(ui, states::Banner::Bad, f.human(), |_| ());
                    ui.add_space(tk::S3);
                } else if let Some(said) = &silent {
                    states::banner(ui, states::Banner::Warn, said, |_| ());
                    ui.add_space(tk::S3);
                }
                let mut rows: Vec<(&str, &str)> = vec![(t(Key::ChainMoveNow), from.as_str()), (t(Key::ChainMoveTo), to.as_str())];
                if let Some(f) = first.as_deref() {
                    rows.push((t(Key::ChainMoveFirst), f));
                }
                parts::fact_box(ui, &rows);
            },
            |ui, _me| {
                let phase = if auditing && !in_step { Phase::Busy { frac: None } } else { Phase::Idle };
                go = key::show(ui, key::Key::new(t(Key::ChainMoveGo), Role::Commit).enabled(!in_flight && in_step).phase(phase).why(&why)).clicked();
                close = foot_cancel(ui, true);
            },
        );
        if close || out.esc {
            self.ux.chain_move = None;
            self.ux.move_trouble = None;
        } else if go {
            match self.act(Action::MoveChain { chain: chain.to_string() }, now) {
                Applied::Moved { .. } => {
                    self.ux.chain_move = None;
                    self.ux.move_trouble = None;
                }
                Applied::Trouble(f) => self.ux.move_trouble = Some(f),
                _ => {}
            }
        }
    }
}
