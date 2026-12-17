use super::*;
use super::own::OwnChainPress;
use crate::bridge::{self, Amount, Gate, Row, Sheet};
use zikaron_ethbridge::judge::State;
use zikaron_ethbridge::table as eb;

fn chain_name(s: &crate::settings::Settings, chain: u64) -> String {
    crate::readnets::chain_name(chain, s.chain(chain).and_then(|c| c.name.as_deref()))
}

fn targets_said(s: &crate::settings::Settings, from: u64) -> String {
    eb::targets(from).into_iter().map(|c| chain_name(s, c)).collect::<Vec<_>>().join(t(Key::BridgeOr))
}

fn state_said(s: &crate::settings::Settings, r: &Row) -> String {
    if let Some(f) = &r.unread {
        let why = match f.which() {
            Some(crate::fault::Known::BridgeUnread) => f.shown(),
            _ => f.line(),
        };
        return fill1(Key::BridgeUnreadNow, &why);
    }
    let to = chain_name(s, r.flow.to);
    match r.state {
        State::Signing => t(Key::BridgeSigning).to_string(),
        State::Sent => t(Key::BridgeSent).to_string(),
        State::Arriving => t(Key::BridgeArriving).to_string(),
        State::Late => t(Key::BridgeLate).to_string(),
        State::Unfinished => fill1(Key::BridgeUnfinished, &to),
        State::Failed => fill1(Key::BridgeFailed, &to),
    }
}

impl Win {
    fn bridge_amount(&self, chain: u64, wei: &str) -> String {
        match wei.parse::<u128>() {
            Ok(w) => self.gas_words(Some(chain), &bridge::eth_text(w)),
            Err(_) => wei.to_string(),
        }
    }

    fn bridge_lines(&self, rows: &[&Row]) -> Vec<crate::ethbridge::Line> {
        let s = &self.shell.settings;
        rows.iter()
            .map(|r| {
                let head = fill2(Key::BridgeLineHead, &self.bridge_amount(r.flow.from, &r.flow.amount), &chain_name(s, r.flow.to));
                let warn = r.unread.is_some() || matches!(r.state, State::Late | State::Failed | State::Unfinished);
                let late = bridge::hands_tx(r.state) && !r.tx().is_empty();
                crate::ethbridge::Line { id: r.flow.id.clone(), head, sub: state_said(s, r), warn, late }
            })
            .collect()
    }

    fn bridge_shown(&self) -> Option<&bridge::Shown> {
        let home = self.shell.home.as_ref()?;
        self.shell.bridge.as_ref().filter(|b| b.home == home.root())
    }

    pub(super) fn bridge_rows(&self, ui: &mut egui::Ui, f: &mut card::Form, chain: u64) -> Option<OwnChainPress> {
        let shown = self.bridge_shown()?;
        let s = &self.shell.settings;
        let busy = self.shell.tasks.in_flight(crate::task::Kind::BridgeSend);
        let mut press = None;
        for g in shown.gates_on(chain) {
            let to = g.to().unwrap_or_default();
            let here = s.chain(to).is_some();
            let (title, why) = match g {
                Gate::NotHome { .. } if !here => (fill1(Key::BridgeKeyNone, super::own::GAS_UNIT), fill1(Key::BridgeAddFirst, &targets_said(s, chain))),
                Gate::Unread { why, .. } => (fill2(Key::BridgeKey, super::own::GAS_UNIT, &chain_name(s, to)), why.line()),
                _ => (fill2(Key::BridgeKey, super::own::GAS_UNIT, &chain_name(s, to)), g.refusal().map(|f| f.human().to_string()).unwrap_or_default()),
            };
            let open = matches!(g, Gate::Open { .. }) && !busy;
            f.key(("chain-bridge", chain, to));
            if f.go(ui, &title, "", open, &why).clicked() {
                press = Some(OwnChainPress::Bridge(chain, to));
            }
        }
        let rows = shown.on(chain);
        let mut lines = self.bridge_lines(&rows);
        if let (Err(why), false) = (&shown.rows, shown.gates_on(chain).is_empty()) {
            lines.push(crate::ethbridge::Line { id: String::new(), head: fill1(Key::BridgeUnreadNow, &why.line()), sub: String::new(), warn: true, late: false });
        }
        if let Some(i) = super::ethbridge::flow_lines(ui, f, chain, &lines, t(Key::BridgeCopyTx)) {
            if let Some(r) = rows.get(i) {
                ui.ctx().copy_text(r.tx());
                press = Some(OwnChainPress::Copied);
            }
        }
        press
    }

    pub(super) fn bridge_auto(&mut self, ctx: &egui::Context, now: f64) {
        let Some(home) = self.shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return };
        let chains: Vec<u64> = self.shell.settings.chains.iter().map(|c| c.chain_id).collect();
        let reading = self.shell.tasks.in_flight(crate::task::Kind::BridgeRead);
        match bridge::reread(self.shell.bridge.as_ref(), &home, &chains, reading, crate::when::wall_secs()) {
            bridge::Reread::Now => {
                let _ = self.note(Action::ReadBridges { scan: false, find: None });
            }
            bridge::Reread::In(secs) => ctx.request_repaint_after(std::time::Duration::from_secs(secs)),
            bridge::Reread::No => {}
        }
        let _ = now;
    }

    pub(super) fn bridge_landed(&mut self, landed: &[crate::task::Outcome], now: f64) {
        for o in landed.iter().filter(|o| !o.stale) {
            if let Ok(Done::Bridges { shown, .. }) = &o.result {
                for to in &shown.arrived {
                    let said = fill1(Key::SaidBridgeArrived, &chain_name(&self.shell.settings, *to));
                    self.toasts.say_keys(said, "", "", Tone::Note, now, Vec::new());
                }
                for tx in &shown.reverted {
                    self.say_fault(&crate::fault::Fault::known(crate::fault::Known::BridgeReverted, tx.clone()), now);
                }
            }
        }
    }

    pub(super) fn bridge_shows(&self, f: &crate::fault::Fault) -> bool {
        let ux = &self.ux;
        let own = |k| self.shell.failed.get(&k) == Some(f);
        let trial = crate::task::Kind::BridgeTrial;
        let dropped = own(trial) && ux.bridge_dropped == Some(self.shell.tasks.landings(trial));
        dropped || (ux.bridge_sheet.is_some() && (ux.bridge_acting || ux.bridge_trouble.as_ref() == Some(f) || own(trial) || own(crate::task::Kind::BridgeSend)))
    }

    fn bridge_try(&mut self, amount: Amount) {
        let Some(sh) = self.ux.bridge_sheet.as_ref() else { return };
        let a = Action::Bridge { from: Some(sh.from), to: Some(sh.to), amount: match amount {
            Amount::All => bridge::ALL.to_string(),
            Amount::Wei(w) => bridge::eth_text(w),
        }, estimate: true };
        let stamp = self.shell.tasks.landings(crate::task::Kind::BridgeTrial);
        match self.note(a) {
            Applied::Started(_) => self.ux.bridge_trying = Some((amount, stamp)),
            Applied::Trouble(f) => {
                if let Some(x) = self.ux.bridge_sheet.as_mut() {
                    x.trial = Some((amount, Err(f.human().to_string())));
                }
                self.ux.bridge_trouble = Some(f);
            }
            _ => {}
        }
    }

    fn bridge_follow(&mut self) {
        let kind = crate::task::Kind::BridgeTrial;
        if let Some((amount, stamp)) = self.ux.bridge_trying {
            if self.shell.tasks.answered_since(kind, stamp) {
                self.ux.bridge_trying = None;
                let got = match (self.shell.failed.get(&kind), self.shell.bridge_tried.clone()) {
                    (Some(f), _) => Err(f.human().to_string()),
                    (None, Some(tr)) => Ok(tr),
                    (None, None) => return,
                };
                if let Some(x) = self.ux.bridge_sheet.as_mut() {
                    if let (Amount::All, Ok(tr), true) = (amount, &got, x.all) {
                        x.typed = bridge::eth_text(tr.amount);
                    }
                    x.trial = Some((amount, got));
                }
            }
        }
        let kind = crate::task::Kind::BridgeSend;
        if let Some(stamp) = self.ux.bridge_sending {
            if self.shell.tasks.answered_since(kind, stamp) {
                self.ux.bridge_sending = None;
                match self.shell.failed.get(&kind) {
                    Some(f) => {
                        let said = f.human().to_string();
                        if let Some(x) = self.ux.bridge_sheet.as_mut() {
                            x.said = Some(said);
                        }
                    }
                    None => self.ux.bridge_sheet = None,
                }
            }
        }
    }

    pub(super) fn bridge_sheet(&mut self, ctx: &egui::Context, now: f64) {
        self.bridge_follow();
        let Some(sh) = self.ux.bridge_sheet.clone() else { return };
        let trying = self.ux.bridge_trying.is_some();
        let busy = self.ux.bridge_sending.is_some();
        if !trying && !busy && sh.tried().is_none() {
            if let Ok(Some(amount)) = sh.asked() {
                self.bridge_try(amount);
            }
        }
        let settings = self.shell.settings.clone();
        let (from, to) = (sh.from, sh.to);
        let tried = sh.tried().cloned();
        let have = match &tried {
            Some(Ok(tr)) => Some(fill1(Key::BridgeHave, &self.gas_words(Some(from), &eth_held(tr.held)))),
            _ => None,
        };
        let bad = match (sh.asked(), &tried) {
            (Err(why), _) => Some(why),
            (_, Some(Err(why))) => Some(why.clone()),
            _ => None,
        };
        let fee = match &tried {
            Some(Ok(tr)) => Some(self.fee_words(Some(from), tr.fee_cap)),
            _ => None,
        };
        let expect = eb::lane(from, to).map_or(0, |l| l.expect_secs / 60).to_string();
        let mut typed = sh.typed.clone();
        let (mut all, mut go, mut back, mut edited) = (false, false, false, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("chain-bridge", tk::SHEET_WIDE),
            self,
            |ui, _| {
                sheet::title(ui, t(Key::BridgeSheetTitle), "");
                card::form(ui, |ui, f| {
                    for row in crate::ethbridge::sheet(from, to) {
                        let (head, said) = match row {
                            crate::ethbridge::SheetRow::From(c) => (t(Key::BridgeFrom).to_string(), chain_name(&settings, c)),
                            crate::ethbridge::SheetRow::To(c) => (t(Key::BridgeTo).to_string(), chain_name(&settings, c)),
                            crate::ethbridge::SheetRow::Route(c) => (t(Key::BridgeRoute).to_string(), fill1(Key::BridgeRouteOf, &chain_name(&settings, c))),
                            crate::ethbridge::SheetRow::Arrive { arb: false } => (t(Key::BridgeArrive).to_string(), fill1(Key::BridgeArriveOp, &expect)),
                            crate::ethbridge::SheetRow::Arrive { arb: true } => (t(Key::BridgeArrive).to_string(), fill1(Key::BridgeArriveArb, &expect)),
                            crate::ethbridge::SheetRow::Txs(c) => (t(Key::SendTx).to_string(), fill1(Key::BridgeTxsOne, &chain_name(&settings, c))),
                        };
                        f.key(("chain-bridge-row", head.clone()));
                        let _ = f.info(ui, &head, card::Show::Text(&said));
                    }
                    f.key("chain-bridge-fee");
                    let _ = f.info(ui, t(Key::BridgeFee), card::Show::Text(fee.as_deref().unwrap_or_default()));
                });
                ui.add_space(tk::S2);
                fields::stack(ui, |ui, st| {
                    let line = bad.as_deref().map(|b| (b, true)).or(have.as_deref().map(|h| (h, false)));
                    let look = fields::Look { mono: true, bad: bad.is_some(), ..Default::default() };
                    let (resp, hit) = st.field(ui, t(Key::BridgeAmount), None, line, |ui, w| fields::joined(ui, &mut typed, "0", w, look, Some(|ui: &mut egui::Ui| fields::inner_key(ui, t(Key::U3FilterAll), None).clicked())));
                    edited = resp.changed();
                    all = hit.unwrap_or(false);
                });
                if let Some(said) = &sh.said {
                    states::banner(ui, states::Banner::Bad, said, |_| ());
                }
            },
            |ui, _| {
                let ready = matches!(tried, Some(Ok(_))) && !busy && !trying;
                let phase = if busy { Phase::Busy { frac: None } } else { Phase::Idle };
                go = key::show(ui, key::Key::new(t(Key::BridgeGo), Role::Commit).enabled(ready).phase(phase)).clicked();
                back = key::key(ui, t(Key::CfBack), Role::Secondary, !busy).clicked();
            },
        );
        if (back || out.esc) && !busy {
            self.bridge_close();
            return;
        }
        if let Some(x) = self.ux.bridge_sheet.as_mut() {
            if edited {
                x.typed = typed;
                x.all = false;
                x.said = None;
            }
            if all {
                x.all = true;
                x.said = None;
            }
        }
        if go {
            let Some(amount) = self.ux.bridge_sheet.as_ref().and_then(|x| x.asked().ok().flatten()) else { return };
            let amount = match amount {
                Amount::All => bridge::ALL.to_string(),
                Amount::Wei(w) => bridge::eth_text(w),
            };
            let stamp = self.shell.tasks.landings(crate::task::Kind::BridgeSend);
            self.tell_faults(now);
            self.ux.bridge_acting = true;
            let applied = self.act(Action::Bridge { from: Some(from), to: Some(to), amount, estimate: false }, now);
            self.ux.bridge_acting = false;
            match applied {
                Applied::Started(_) => {
                    self.ux.bridge_sending = Some(stamp);
                    if let Some(x) = self.ux.bridge_sheet.as_mut() {
                        x.said = None;
                    }
                }
                Applied::Trouble(f) => {
                    if let Some(x) = self.ux.bridge_sheet.as_mut() {
                        x.said = Some(f.human().to_string());
                    }
                    self.ux.bridge_trouble = Some(f);
                }
                _ => {}
            }
        }
    }

    pub(super) fn bridge_close(&mut self) {
        if let Some((_, stamp)) = self.ux.bridge_trying.take() {
            self.ux.bridge_dropped = Some(stamp + 1);
        }
        self.ux.bridge_sheet = None;
    }

    pub(super) fn bridge_open(&mut self, from: u64, to: u64) {
        self.sheets_clear();
        self.ux.bridge_sheet = Some(Sheet::new(from, to));
        self.ux.bridge_trouble = None;
    }
}
