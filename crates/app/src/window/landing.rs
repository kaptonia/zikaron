use super::*;
use crate::landing::{self, Back, OnErr, OnOk, Then};

impl Win {
    pub(super) fn chain_read(&self) -> Result<Option<&Done>, &crate::fault::Fault> {
        self.seen().chain_read()
    }

    pub(super) fn gas_readable(&self) -> bool {
        turn::gas_readable(&self.shell)
    }

    pub(super) fn rotate_comes_back(&self, stage: Option<&crate::rotatex::Stage>) -> bool {
        self.ux.rot_walked
            && turn::rotation_walks(stage)
            && !self.ux.rotate_put_away
            && !self.any_sheet()
            && self.ux.wizard.is_none()
    }

    pub(super) fn land(&mut self, ctx: &egui::Context, now: f64) {
        let landed = turn::landed(&mut self.shell, now);
        if let Some(n) = turn::send_asked(&mut self.shell, self.ux.u3.confirm.is_none()) {
            self.u3_open_confirm(U3Confirm::Send { count: n });
        }
        if turn::upgrade_asked(&self.shell) && !self.ux.upgrade_put_away && !self.any_sheet() && self.ux.wizard.is_none() {
            self.upgrade_sheet_open();
            self.ux.upgrade_came_up = true;
        }
        if self.ux.upgrade_open && self.ux.upgrade_came_up && turn::upgrade_over(&self.shell, &self.beat) {
            self.ux.upgrade_open = false;
            self.ux.upgrade_came_up = false;
        }
        self.upgrade_walk(now);
        if self.ux.rot_walked && self.rotate_comes_back(crate::action::rotation_stage(&self.shell).as_ref()) {
            self.rotate_sheet_open(now);
        }
        self.paths_landed(ctx, &landed);
        let then = |w: Then| landed.iter().any(|o| o.result.is_ok() && landing::of(o.kind).then == w);
        if turn::write_gas_again(&self.shell, &landed) {
            self.auto(Action::ReadChain, now);
        }
        if turn::other_gas_again(&self.shell, &landed) {
            self.auto(Action::ReadChainGas, now);
        }
        if turn::rotation_again(&self.shell, &landed) {
            self.auto(Action::Rotate { step: crate::action::RotateStep::Look }, now);
        }
        if then(Then::CloseIssuerField) {
            self.ux.u3.ck_source_open = None;
        }
        self.sync_landed(&landed, now);
        self.bridge_landed(&landed, now);
        for o in &landed {
            if let (OnErr::Back(Back::Gate), false, Err(f)) = (landing::of(o.kind).err, o.stale, &o.result) {
                self.ux.u4.grant_in_gate = false;
                if let Some(site) = self.ux.gate_site.take() {
                    self.vault_back(site, Applied::Trouble(f.clone()), now);
                }
            }
        }
        self.say_line(said::withdrawn(&landed), now);
        let claimed: Vec<_> = landed.into_iter().filter_map(|o| self.ux.claim(o.kind).filter(|_| !landing::goes_back(o.kind, Back::Said)).map(|a| (o, a))).collect();
        for (o, asked) in claimed {
            let kind = o.kind;
            if o.renoded {
                continue;
            }
            let good = match &o.result {
                Ok(d) => !done_is_bad(d),
                Err(_) => false,
            };
            if !matches!(o.result, Ok(Done::Submitted { .. }) | Ok(Done::GatePassed { .. }) | Ok(Done::Issued { .. }) | Ok(Done::Withdrew { .. }) | Ok(Done::FaceCleared { .. })) && !(o.stale && o.result.is_ok()) {
                self.ux.landed.insert(kind, (good, now));
            }
            if o.result.is_ok() && (landing::of(kind).ok == OnOk::Quiet || o.stale) {
                continue;
            }
            if matches!(o.result, Ok(Done::Kit { .. })) {
                self.ux.u3.kit_addressed = false;
            }
            let out = match &o.result {
                Ok(Done::Kit { .. }) => Some(Out::Kit),
                Ok(Done::Badge(_)) => Some(Out::Badge),
                _ => None,
            };
            let done = match o.result {
                Ok(Done::Submitted { .. }) => {
                    self.ux.asked.push(super::Asked { kind: crate::task::Kind::Anchor, word: asked.word, rail: true });
                    continue;
                }
                Ok(d) => d,
                Err(f) => {
                    if said::landed_ill(&f) {
                        self.say_fault(&f, now);
                    }
                    continue;
                }
            };
            if let Some(f) = said::send_failed(&done) {
                self.say_fault(&f, now);
                continue;
            }
            let landing = out.and_then(|x| self.landing_note(x));
            let mut line = said::landed(&done, &said::Ctx { landing, ..said::Ctx::of(&self.shell) });
            if let Some(l) = line.as_mut().filter(|l| l.keys.is_empty() && self.task_away(kind)) {
                l.keys.push((t(Key::NavLook).to_string(), said::Press::Task(kind)));
            }
            self.say_line(line, now);
        }

        for k in crate::task::Kind::ALL.into_iter().filter(|k| landing::goes_back(*k, Back::Said)) {
            if let Some(a) = self.shell.said.remove(&k) {
                self.said_back(k, a, now);
            }
        }
        if let Some(a) = self.shell.vault_said.take() {
            let site = self.ux.vault_site.take();
            self.card_follows = site == Some(VaultSite::Persona);
            self.ux.acting = self.ux.gated.iter().find(|(k, _)| *k == crate::task::Kind::Vault).map(|(_, w)| *w);
            let a = self.told(a, None, now);
            self.ux.acting = None;
            self.card_follows = false;
            if let Some(site) = site {
                self.vault_back(site, a, now);
            }
        }
        if let Some(a) = self.shell.gate_said.take() {
            if !matches!(a, Applied::Started(_)) {
                self.ux.landed.insert(crate::task::Kind::Gate, (!matches!(a, Applied::Trouble(_) | Applied::Refused(_)), now));
            }
            self.card_follows = self.ux.gate_site == Some(VaultSite::Persona);
            self.ux.acting = self.ux.gated.iter().find(|(k, _)| *k == crate::task::Kind::Gate).map(|(_, w)| *w);
            let a = self.told(a, None, now);
            self.ux.acting = None;
            self.card_follows = false;
            if !matches!(a, Applied::Started(_)) {
                if let Some(site) = self.ux.gate_site.take() {
                    self.vault_back(site, a, now);
                }
            }
        }
    }
}
