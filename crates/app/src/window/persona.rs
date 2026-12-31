use super::*;
use crate::nav::View;

pub use crate::shown::persona::{model, other_block, Block, Does, Line, Model, Press, Sheet, Value};
pub(super) use crate::shown::persona::{chain_name, hex20, pending, sent_here};

#[derive(Default)]
pub(super) struct PersonaUx {
    pub(super) sheet: Option<Sheet>,
    pub(super) name: String,
    pub(super) platform: String,
    pub(super) handle: String,
    pub(super) note: String,
    pub(super) address: String,
    pub(super) role: String,
    pub(super) sig: String,
    pub(super) pin: crate::secret::Secret,
    pub(super) home: Option<u64>,
    pub(super) trouble: Option<crate::fault::Fault>,
    pub(super) shake: Option<f64>,
    pub(super) seen: Option<[u64; 4]>,
    pub(super) consent: bool,
    pub(super) consent_id: String,
    pub(super) consent_role: String,
    pub(super) consent_pin: crate::secret::Secret,
    pub(super) consent_out: Option<String>,
    pub(super) carry_seen: Option<Option<f64>>,
    pub(super) asked_unread: bool,
}

pub const SEAT_EVERY: f64 = 12.0;

pub const SEAT_BOUND: f64 = 180.0;

pub const CARRY_LINGER: f64 = 2.0;

impl Win {
    pub(super) fn persona_page(&mut self, ui: &mut egui::Ui, tab: u8, now: f64) {
        self.ensure_rows(now);
        self.persona_follow(now);
        self.persona_follow_seat(now);
        if let Some(at) = self.seat_due(now) {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((at - now).max(0.5)));
        }
        let mut m = model(&self.shell, tab);
        if !m.sealed {
            let list = crate::nav::tabs(View::Persona, self.shell.settings.role);
            let labels: Vec<&str> = list.iter().map(|x| t(tab_key(View::Persona, *x))).collect();
            let cur = list.iter().position(|x| *x == tab).unwrap_or(0);
            if let Some(i) = stagger(ui, 0, |ui| seg::tabs(ui, "persona-tabs", &labels, cur)) {
                self.seg_tab(Place::View(View::Persona, list[i]), now);
            }
        }
        match m.carry {
            Some(false) => self.ux.persona.carry_seen = Some(None),
            Some(true) => {
                if self.ux.persona.carry_seen == Some(None) {
                    self.ux.persona.carry_seen = Some(Some(now));
                }
                let lingering = matches!(self.ux.persona.carry_seen, Some(Some(at)) if now - at < CARRY_LINGER);
                if lingering {
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(0.2));
                } else {
                    m.blocks.retain(|b| b.name != "carry");
                }
            }
            None => {}
        }
        let mut hit: Option<Does> = None;
        tab_body(ui, "persona", u64::from(tab), |ui| {
            for (i, b) in m.blocks.iter().enumerate() {
                if let Some(d) = stagger(ui, i + 1, |ui| draw_block(ui, b)) {
                    hit = Some(d);
                }
            }
        });
        if let Some(d) = hit {
            if let Does::Copy(text) = &d {
                ui.ctx().copy_text(text.clone());
                tell_copied(ui.ctx(), Some(text.clone()));
            }
            self.persona_do(d, now);
        }
    }

    pub(super) fn persona_acts(&mut self, ui: &mut egui::Ui, tab: u8, now: f64) {
        let m = model(&self.shell, tab);
        let busy = self.shell.tasks.in_flight(crate::task::Kind::Persona) || self.shell.tasks.in_flight(crate::task::Kind::FaceBooks);
        let phase = if busy { Phase::Busy { frac: None } } else { Phase::Idle };
        let r = key::show(ui, key::Key::new(&m.reread.word, Role::Secondary).enabled(m.reread.on).phase(phase));
        zikaron_ui::probe::spot(ui.ctx(), &format!("persona:{}", m.reread.name), r.rect);
        if r.clicked() && m.reread.on {
            self.persona_do(Does::Reread, now);
        }
    }

    pub(super) fn persona_do(&mut self, d: Does, now: f64) {
        match d {
            Does::Reread => {
                let _ = self.act(Action::FaceReread, now);
                let _ = self.act(Action::FaceBooks, now);
                self.ux.persona.seen = Some(self.persona_marks());
            }
            Does::Send => {
                let n = self.shell.sendable_here();
                if n > 0 {
                    self.u3_open_confirm(U3Confirm::Send { count: n });
                }
            }
            Does::Sheet(s) => self.persona_open(s),
            Does::Reroot => self.reroot_open(),
            Does::Act(_, a) => {
                let r = self.act_carded(a, now);
                self.persona_back(r, now);
            }
            Does::Released(on) => {
                let _ = self.act(Action::SetShowReleased { on }, now);
            }
            Does::Copy(_) | Does::Next => {}
        }
    }

    pub(super) fn persona_open(&mut self, s: Sheet) {
        self.sheets_clear();
        let p = &mut self.ux.persona;
        p.trouble = None;
        p.shake = None;
        p.pin.clear();
        p.note.clear();
        p.sig.clear();
        match &s {
            Sheet::Name => p.name.clear(),
            Sheet::Account { platform, handle } => {
                p.platform = platform.clone();
                p.handle = handle.clone();
            }
            Sheet::Key { address, role } => {
                p.address = address.clone();
                p.role = role.clone();
            }
            Sheet::Home => p.home = None,
            _ => {}
        }
        p.sheet = Some(s);
    }

    fn persona_marks(&self) -> [u64; 4] {
        use crate::task::Kind as K;
        [self.shell.tasks.landings(K::Anchor), self.shell.tasks.landings(K::Gate), self.shell.tasks.landings(K::Rotate), self.shell.tasks.landings(K::Audit)]
    }

    fn persona_follow(&mut self, now: f64) {
        let unread = matches!(self.shell.persona, crate::facex::State::Unread);
        if !unread {
            self.ux.persona.asked_unread = false;
        } else if !self.ux.persona.asked_unread && !self.shell.tasks.in_flight(crate::task::Kind::Persona) && !self.shell.tasks.in_flight(crate::task::Kind::FaceBooks) {
            self.ux.persona.asked_unread = true;
            self.auto(Action::FaceReread, now);
            self.auto(Action::FaceBooks, now);
            self.ux.persona.seen = Some(self.persona_marks());
            return;
        }
        let marks = self.persona_marks();
        let Some(seen) = self.ux.persona.seen else {
            self.ux.persona.seen = Some(marks);
            return;
        };
        if seen == marks || self.shell.tasks.in_flight(crate::task::Kind::Persona) {
            return;
        }
        self.ux.persona.seen = Some(marks);
        let table = match &self.shell.persona {
            crate::facex::State::Read(b) => Some(&b.table),
            _ => None,
        };
        let waiting = !pending(&self.shell, table).is_empty();
        let entered = marks[2] != seen[2];
        if waiting || entered {
            self.auto(Action::FaceReread, now);
        }
        if entered && !self.shell.tasks.in_flight(crate::task::Kind::FaceBooks) {
            self.auto(Action::FaceBooks, now);
        }
    }

    fn seat_due(&self, now: f64) -> Option<f64> {
        let table = match &self.shell.persona {
            crate::facex::State::Read(b) => Some(&b.table),
            _ => return None,
        };
        let sent = self.shell.tasks.landed_at(crate::task::Kind::Anchor)?;
        if now > sent + SEAT_BOUND || !pending(&self.shell, table).iter().any(|(r, q)| q.is_none() && sent_here(&self.shell, r)) {
            return None;
        }
        let last = self.shell.tasks.landed_at(crate::task::Kind::Persona).unwrap_or(sent);
        Some(last.max(sent) + SEAT_EVERY)
    }

    fn persona_follow_seat(&mut self, now: f64) {
        if self.shell.tasks.in_flight(crate::task::Kind::Persona) {
            return;
        }
        if self.seat_due(now).is_some_and(|at| now >= at) {
            self.auto(Action::FaceReread, now);
        }
    }

    pub(super) fn persona_back(&mut self, r: Applied, now: f64) {
        match r {
            Applied::Queued { .. } => {
                self.ux.persona.sheet = None;
                self.ux.persona.pin.clear();
            }
            Applied::Consented { text } => {
                self.ux.persona.consent_pin.clear();
                self.ux.persona.consent_out = Some(text);
            }
            Applied::Trouble(f) => {
                if f.which() == Some(crate::fault::Known::PinWrong) {
                    self.ux.persona.shake = Some(now);
                }
                self.ux.persona.pin.clear();
                self.ux.persona.consent_pin.clear();
                self.ux.persona.trouble = Some(f);
            }
            _ if self.ux.persona.consent => {}
            _ => self.ux.persona.sheet = None,
        }
    }

    pub(super) fn persona_sheets(&mut self, ctx: &egui::Context, now: f64) {
        let Some(which) = self.ux.persona.sheet.clone() else { return };
        let trouble = self.ux.persona.trouble.clone();
        let show_trouble = |ui: &mut egui::Ui| {
            if let Some(f) = &trouble {
                states::err_box(ui, "persona-trouble", f.human(), &f.next(), t(Key::U3RawError), &f.shown());
            }
        };
        let table = match &self.shell.persona {
            crate::facex::State::Read(b) => Some(b.table.clone()),
            _ => None,
        };
        let busy = self.shell.tasks.in_flight(crate::task::Kind::Vault) || self.shell.tasks.in_flight(crate::task::Kind::Gate) || self.shell.tasks.in_flight(crate::task::Kind::Rotate);
        let phase = if busy { Phase::Busy { frac: None } } else { Phase::Idle };
        let (mut go, mut close): (Option<Action>, bool) = (None, false);
        let shake = self.ux.persona.shake;
        let title = match &which {
            Sheet::Name => t(if table.as_ref().is_some_and(|tb| tb.persona.is_some()) { Key::PsChangeName } else { Key::PsSetName }),
            Sheet::Account { .. } => t(Key::PsBindAccount),
            Sheet::Key { .. } => t(Key::PsBindKey),
            Sheet::Release { .. } => t(Key::FaceSummaryRelease),
            Sheet::Reseat { .. } => t(Key::PsReseat),
            Sheet::Home => t(if table.as_ref().and_then(|tb| tb.home).is_some() { Key::PsMove } else { Key::PsOpen }),
            Sheet::Enter { .. } => t(Key::PsEnter),
        };
        let local = |a: &str| crate::key::Address::parse(a.trim()).is_some_and(|a| self.shell.identities.as_ref().is_some_and(|reg| reg.rows.iter().any(|r| r.seats().into_iter().any(|s| r.current(s) == Some(a)))));
        let address_local = local(&self.ux.persona.address);
        let root = table.as_ref().map(|tb| tb.root.clone()).unwrap_or_default();
        let marker = table.as_ref().map(|tb| tb.marker.clone()).unwrap_or_default();
        let books = self.shell.face_books.clone();
        let current_home = table.as_ref().and_then(|tb| tb.home);
        let chains: Vec<(u64, String)> = self.shell.basis_chains().iter().map(|(c, _, _)| (*c, chain_name(&self.shell, *c))).collect();
        let out = sheet::show(
            ctx,
            sheet::Spec::new(&format!("persona-{}", which.name()), tk::SHEET_NARROW).shake(shake),
            self,
            |ui, me| {
                sheet::title(ui, title, "");
                let p = &mut me.ux.persona;
                let plain = fields::Look::default();
                let mono = fields::Look { mono: true, ..Default::default() };
                match &which {
                    Sheet::Name => {
                        let n = zikaron_glue::face::nfc(&p.name).chars().count();
                        fields::stack(ui, |ui, st| {
                            st.field(ui, t(Key::FaceSummaryPersona), Some(&format!("{n} / 32")), None, |ui, w| fields::line(ui, &mut p.name, "", w, plain));
                        });
                    }
                    Sheet::Account { .. } => {
                        fields::stack(ui, |ui, st| {
                            st.field(ui, t(Key::PsPlatform), None, None, |ui, w| fields::line(ui, &mut p.platform, "", w, plain));
                            st.field(ui, t(Key::PsHandle), None, None, |ui, w| fields::line(ui, &mut p.handle, "", w, mono));
                            st.field(ui, t(Key::KitNoteLabel), Some(t(Key::U3Optional)), None, |ui, w| fields::line(ui, &mut p.note, "", w, plain));
                        });
                        zikaron_ui::fields::rows(ui, |ui, f| {
                            let _ = f.info(ui, t(Key::PsMarker), card::Show::Copy(&marker));
                        });
                        sheet::foot_note(ui, t(Key::PsSaidAccount));
                    }
                    Sheet::Key { .. } => {
                        fields::stack(ui, |ui, st| {
                            let addr_bad = crate::addressedx::not_address(&p.address, crate::addressedx::Takes::OrConsent);
                            st.field(ui, t(Key::Address), None, addr_bad.then(|| (t(Key::KitToWhyAddress), true)), |ui, w| fields::line(ui, &mut p.address, t(Key::PsAddressHint), w, fields::Look { bad: addr_bad, ..mono }));
                            st.field(ui, t(Key::PsRole), Some(t(Key::PsRoleRule)), None, |ui, w| fields::line(ui, &mut p.role, "", w, plain));
                            st.field(ui, t(Key::KitNoteLabel), Some(t(Key::U3Optional)), None, |ui, w| fields::line(ui, &mut p.note, "", w, plain));
                            if address_local {
                                let _ = pin_field(st, ui, t(Key::PsLocalKey), None, "persona-pin", &mut p.pin, shake, !busy);
                            } else {
                                st.field(ui, t(Key::PsSig), None, None, |ui, w| fields::line(ui, &mut p.sig, "0x\u{2026}", w, mono));
                            }
                        });
                        if p.address.trim().starts_with(zikaron_glue::face::CONSENT_PREFIX) {
                            match zikaron_glue::face::Consent::parse(p.address.trim()) {
                                Ok(c) if hex20(&c.root).eq_ignore_ascii_case(&root) => {
                                    p.sig = zikaron::hexfmt::encode(&c.sig);
                                    p.role = c.role.clone();
                                    p.address = hex20(&c.address);
                                    p.trouble = None;
                                }
                                Ok(_) => p.trouble = Some(crate::action::face_barred(zikaron_glue::facegate::Barred::Consent("ROOT".to_string()))),
                                Err(_) => p.trouble = Some(crate::action::face_barred(zikaron_glue::facegate::Barred::Consent("FORM".to_string()))),
                            }
                        }
                        sheet::foot_note(ui, t(Key::PsSaidKey));
                    }
                    Sheet::Release { what, .. } => {
                        zikaron_ui::fields::rows(ui, |ui, f| {
                            let _ = f.info(ui, t(Key::FaceSummaryRelease), card::Show::Text(what));
                        });
                        sheet::foot_note(ui, t(Key::PsSaidRelease));
                    }
                    Sheet::Reseat { what, .. } => {
                        zikaron_ui::fields::rows(ui, |ui, f| {
                            let _ = f.info(ui, t(Key::PsUnseated), card::Show::Text(what));
                        });
                    }
                    Sheet::Home => {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = tk::S2;
                            for (chain, name) in &chains {
                                let held = books.as_ref().and_then(|b| b.chains.iter().find(|(c, _)| c == chain)).map(|(_, b)| matches!(b, crate::facex::Book::Read { plan: Ok(crate::rotatex::Enrol::Held), .. }));
                                let open = held == Some(true) && current_home != Some(*chain);
                                let why = if current_home == Some(*chain) {
                                    t(Key::PsCurrentHome)
                                } else if held == Some(true) {
                                    ""
                                } else {
                                    t(Key::PsEnterFirst)
                                };
                                let resp = zikaron_ui::full::radio_row(ui, egui::Id::new(("persona-home", *chain)), p.home == Some(*chain), open, name, None, why);
                                zikaron_ui::probe::spot(ui.ctx(), &format!("persona:pick:{chain}"), resp.rect);
                                if open && resp.clicked() {
                                    p.home = Some(*chain);
                                }
                            }
                        });
                    }
                    Sheet::Enter { chain } => {
                        let name = chains.iter().find(|(c, _)| c == chain).map(|(_, n)| n.clone()).unwrap_or_else(|| chain.to_string());
                        zikaron_ui::fields::rows(ui, |ui, f| {
                            let _ = f.info(ui, t(Key::NetGroup), card::Show::Text(&name));
                        });
                    }
                }
                show_trouble(ui);
            },
            |ui, me| {
                let p = &me.ux.persona;
                let blank = |s: &str| s.trim().is_empty();
                let (word, need): (&str, Vec<(bool, Key)>) = match &which {
                    Sheet::Name => (t(Key::PsWrite), vec![(blank(&p.name), Key::FaceSummaryPersona)]),
                    Sheet::Account { .. } => (t(Key::PsWrite), vec![(blank(&p.platform), Key::PsPlatform), (blank(&p.handle), Key::PsHandle)]),
                    Sheet::Key { address: again, .. } => {
                        let signed = if address_local { (p.pin.chars() != crate::keybox::PIN_LEN, Key::IdPinGate) } else { (again.is_empty() && blank(&p.sig) && !p.address.trim().starts_with(zikaron_glue::face::CONSENT_PREFIX), Key::PsSig) };
                        (t(Key::PsWrite), vec![(blank(&p.address), Key::Address), (blank(&p.role), Key::PsRole), signed])
                    }
                    Sheet::Release { .. } => (t(Key::PsReleaseGo), Vec::new()),
                    Sheet::Reseat { .. } => (t(Key::PsReseat), Vec::new()),
                    Sheet::Home => (t(Key::PsWrite), vec![(p.home.is_none(), Key::NetGroup)]),
                    Sheet::Enter { .. } => (t(Key::PsEnter), Vec::new()),
                };
                let need: Vec<&str> = need.into_iter().filter(|(missing, _)| *missing).map(|(_, k)| t(k)).collect();
                let addr_bad = matches!(which, Sheet::Key { .. }) && crate::addressedx::not_address(&p.address, crate::addressedx::Takes::OrConsent);
                let ready = need.is_empty() && !addr_bad;
                let still = if addr_bad { t(Key::KitToWhyAddress).to_string() } else { fill1(Key::GrantStillNeed, &need.join(t(Key::ListJoin))) };
                let k = key::Key::new(word, Role::Primary).enabled(ready && !busy).phase(phase);
                let r = key::show(ui, if ready { k } else { k.why(&still) });
                zikaron_ui::probe::spot(ui.ctx(), "persona:go", r.rect);
                if r.clicked() && ready && !busy {
                    go = Some(match &which {
                        Sheet::Name => Action::FaceName { name: p.name.clone() },
                        Sheet::Account { .. } => Action::FaceAccount { platform: p.platform.trim().to_string(), handle: p.handle.trim().to_string(), note: p.note.clone() },
                        Sheet::Key { .. } => Action::FaceKey { address: p.address.trim().to_string(), role: p.role.trim().to_string(), note: p.note.clone(), consent: p.sig.trim().to_string(), sign_here: address_local, pin: p.pin.clone() },
                        Sheet::Release { subject, .. } => Action::FaceRelease { subject: subject.clone() },
                        Sheet::Reseat { entry, .. } => Action::FaceReseat { entry: entry.clone() },
                        Sheet::Home => Action::FaceHome { chain: p.home.unwrap_or(0) },
                        Sheet::Enter { chain } => Action::Rotate { step: crate::action::RotateStep::Enroll { chain: *chain } },
                    });
                }
                close = foot_cancel(ui, !busy);
            },
        );
        if close || (out.esc && !busy) {
            self.ux.persona.sheet = None;
            self.ux.persona.pin.clear();
            return;
        }
        if let Some(a) = go {
            self.ux.persona.trouble = None;
            let r = self.act_carded(a, now);
            self.vault_or(VaultSite::Persona, r, now);
        }
    }
}

impl Win {
    pub(super) fn consent_open(&mut self) {
        self.sheets_clear();
        let p = &mut self.ux.persona;
        p.consent = true;
        p.consent_id.clear();
        p.consent_role.clear();
        p.consent_pin.clear();
        p.consent_out = None;
        p.trouble = None;
        p.shake = None;
    }

    fn consent_close(&mut self) {
        let p = &mut self.ux.persona;
        p.consent = false;
        p.consent_pin.clear();
        p.consent_out = None;
        p.trouble = None;
    }

    pub(super) fn consent_sheet(&mut self, ctx: &egui::Context, now: f64) {
        if !self.ux.persona.consent {
            return;
        }
        let trouble = self.ux.persona.trouble.clone();
        let busy = self.shell.tasks.in_flight(crate::task::Kind::Vault);
        let len = crate::keybox::PIN_LEN;
        let shake = self.ux.persona.shake;
        let mine = self.shell.anchor.map(|a| a.hex()).unwrap_or_default();
        let out_text = self.ux.persona.consent_out.clone();
        let (mut go, mut close) = (false, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("persona-consent", tk::SHEET_NARROW).shake(shake),
            self,
            |ui, me| {
                let p = &mut me.ux.persona;
                match &out_text {
                    Some(text) => {
                        sheet::title(ui, t(Key::ConsentDone), "");
                        let mut copied = None;
                        fields::stack(ui, |ui, st| {
                            st.field(ui, t(Key::ConsentText), None, None, |ui, w| copied = card::whole(ui, text, w));
                        });
                        tell_copied(ui.ctx(), copied);
                    }
                    None => {
                        sheet::title(ui, t(Key::SetConsentRow), "");
                        let id_bad = crate::addressedx::not_address(&p.consent_id, crate::addressedx::Takes::OrMarker);
                        fields::stack(ui, |ui, st| {
                            st.field(ui, t(Key::ConsentIdentity), None, id_bad.then(|| (t(Key::ConsentIdentityWhy), true)), |ui, w| fields::line(ui, &mut p.consent_id, t(Key::ConsentIdentityHint), w, fields::Look { mono: true, bad: id_bad, ..Default::default() }));
                            st.field(ui, t(Key::PsRole), Some(t(Key::PsRoleRule)), None, |ui, w| fields::line(ui, &mut p.consent_role, "", w, fields::Look::default()));
                        });
                        zikaron_ui::fields::rows(ui, |ui, f| {
                            let _ = f.info(ui, t(Key::Address), card::Show::Mono(&mine));
                        });
                        fields::stack(ui, |ui, st| {
                            let _ = pin_field(st, ui, t(Key::IdPinGate), None, "persona-consent-pin", &mut p.consent_pin, shake, !busy);
                        });
                        sheet::foot_note(ui, t(Key::ConsentSaid));
                    }
                }
                if let Some(f) = &trouble {
                    states::err_box(ui, "persona-consent-trouble", f.human(), &f.next(), t(Key::U3RawError), &f.shown());
                }
            },
            |ui, me| {
                let p = &me.ux.persona;
                if out_text.is_some() {
                    close = page::Page::new().primary(ui, t(Key::WizFinish)).1.clicked();
                    return;
                }
                let id_bad = crate::addressedx::not_address(&p.consent_id, crate::addressedx::Takes::OrMarker);
                let still = if id_bad { t(Key::ConsentIdentityWhy).to_string() } else { still_needs(&[(p.consent_id.trim().is_empty(), Key::ConsentIdentity), (p.consent_role.trim().is_empty(), Key::PsRole), (p.consent_pin.chars() != len, Key::IdPinGate)]) };
                let ready = still.is_empty() && !busy;
                let k = key::Key::new(t(Key::ConsentGo), Role::Primary).enabled(ready).phase(if busy { Phase::Busy { frac: None } } else { Phase::Idle });
                let r = key::show(ui, k.why(&still));
                zikaron_ui::probe::spot(ui.ctx(), "persona:consentGo", r.rect);
                go = r.clicked() && ready;
                close = foot_cancel(ui, !busy);
            },
        );
        if close || (out.esc && !busy) {
            self.consent_close();
            return;
        }
        if go {
            self.ux.persona.trouble = None;
            let p = &mut self.ux.persona;
            let a = Action::FaceConsent { identity: p.consent_id.trim().to_string(), role: p.consent_role.trim().to_string(), pin: std::mem::take(&mut p.consent_pin) };
            let r = self.act_carded(a, now);
            self.vault_or(VaultSite::Persona, r, now);
        }
    }
}

pub(super) fn draw_block(ui: &mut egui::Ui, b: &Block) -> Option<Does> {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        draw_block_in(ui, b)
    })
    .inner
}

fn draw_block_in(ui: &mut egui::Ui, b: &Block) -> Option<Does> {
    let mut hit: Option<Does> = None;
    let take = |ui: &egui::Ui, p: &Press, r: &egui::Response, hit: &mut Option<Does>| {
        zikaron_ui::probe::spot(ui.ctx(), &format!("persona:{}", p.name), r.rect);
        if r.clicked() && p.on {
            *hit = Some(p.does.clone());
        }
    };
    if !b.title.is_empty() || b.head.is_some() {
        card::group_head(ui, &b.title, |ui| {
            if let Some(p) = &b.head {
                let r = key::show(ui, key::Key::new(&p.word, Role::Secondary).enabled(p.on).why(&p.why));
                take(ui, p, &r, &mut hit);
            }
        });
    }
    card::form(ui, |ui, f| {
        if b.lines.is_empty() {
            let _ = f.info(ui, &b.empty, card::Show::Empty(""));
        }
        for l in &b.lines {
            if let (Some(Value::Switch(on)), Some(p)) = (&l.value, &l.key) {
                let (_, r) = f.line(ui, None, &l.title, &l.sub, false, false, c(C::Ink), |ui| toggle::switch(ui, *on, p.on));
                take(ui, p, &r, &mut hit);
                continue;
            }
            if l.key.is_none() && l.pills.is_empty() {
                let _ = match &l.value {
                    Some(Value::Copy(v)) => f.info(ui, &l.title, card::Show::Copy(v)),
                    Some(Value::Name { lay, copy }) => f.info(ui, &l.title, card::Show::CopyAs(lay, copy)),
                    Some(Value::Mono(v)) => f.info(ui, &l.title, card::Show::Mono(v)),
                    Some(Value::Text(v)) => f.info(ui, &l.title, card::Show::Text(v)),
                    Some(Value::Quiet(v)) => f.info(ui, &l.title, card::Show::Empty(v)),
                    Some(Value::Switch(_)) | None => f.info(ui, &l.title, card::Show::Empty("")),
                };
                continue;
            }
            let _ = f.line(ui, None, &l.title, &l.sub, false, false, c(C::Ink), |ui| {
                if let Some(p) = &l.key {
                    let r = key::show(ui, key::Key::new(&p.word, Role::Secondary).enabled(p.on).why(&p.why));
                    take(ui, p, &r, &mut hit);
                }
                if let Some(p) = &l.key2 {
                    let r = key::show(ui, key::Key::new(&p.word, Role::Secondary).enabled(p.on).why(&p.why));
                    take(ui, p, &r, &mut hit);
                }
                for (w, tone) in l.pills.iter().rev() {
                    let _ = mark::pill(ui, w, *tone);
                }
                match &l.value {
                    Some(Value::Mono(v)) | Some(Value::Copy(v)) => {
                        ui.label(egui::RichText::new(v).font(Type::MonoSmall.font()).color(c(C::Ink)));
                    }
                    Some(Value::Text(v)) => {
                        ui.label(egui::RichText::new(v).font(Type::Note.font()).color(c(C::Ink2)));
                    }
                    Some(Value::Quiet(v)) => {
                        ui.label(egui::RichText::new(v).font(Type::Note.font()).color(c(C::Ink3)));
                    }
                    Some(Value::Name { lay, .. }) => {
                        ui.label(egui::RichText::new(lay).font(Type::Note.font()).color(c(C::Ink)));
                    }
                    Some(Value::Switch(_)) | None => {}
                }
            });
        }
    });
    if !b.foot.is_empty() {
        card::group_foot(ui, &b.foot);
    }
    hit
}

#[derive(Clone, Debug)]
pub enum PersonaStep {
    Tab(u8),
    Press(String),
    Fill(&'static str, String),
    Send,
    SendAll,
    Settle,
    Hook(String),
    Wait(f64),
    Opened,
}

#[derive(Clone, Debug)]
pub struct PersonaOut {
    pub step: String,
    pub pressed: Option<bool>,
    pub model: Model,
    pub sheet: Option<String>,
    pub send: Option<usize>,
    pub trouble: Option<String>,
    pub copied: Vec<String>,
    pub keys: Vec<String>,
    pub texts: Vec<String>,
    pub failed: Vec<String>,
    pub card: Option<String>,
    pub consent: Option<String>,
    pub pass_shown: bool,
    pub reroot: Option<String>,
    pub reroot_steps: Vec<String>,
    pub reroot_code: Option<String>,
    pub reroot_t0: Option<f64>,
    pub entry: u64,
    pub blank: usize,
    pub cut_short: Vec<String>,
    pub card_step: Option<(usize, usize)>,
}

pub fn probe_persona_run(ctx: &egui::Context, shell: Shell, start: Place, steps: &[PersonaStep], mut hook: impl FnMut(&mut Shell, &str), width: f32, height: f32) -> (Shell, Vec<PersonaOut>) {
    let role = shell.settings.role;
    let mut ux = Ux::default();
    ux.nav.land(crate::nav::history_of(start, role));
    ux.wizard_asked = true;
    let mut win = fresh_win(shell, Typed::default(), ux);
    win.faults_told = usize::MAX;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
    let clock = std::cell::Cell::new(0.0_f64);
    let blank = std::cell::Cell::new(0usize);
    let run = |win: &mut Win, events: Vec<egui::Event>| -> egui::FullOutput {
        clock.set(clock.get() + 0.1);
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(clock.get()), events, ..Default::default() };
        let out = ctx.run_ui(input, |ui| win.draw(ui));
        if win.ux.reroot.open && matches!(win.ux.nav.place, Some(Place::View(View::Persona, _))) && matches!(win.shell.persona, crate::facex::State::Unread) {
            blank.set(blank.get() + 1);
        }
        out
    };
    let copied_of = |out: &egui::FullOutput| -> Vec<String> {
        out.platform_output.commands.iter().filter_map(|c| match c {
            egui::OutputCommand::CopyText(s) => Some(s.clone()),
            _ => None,
        }).collect()
    };
    let mut out = run(&mut win, Vec::new());
    let first_opened = matches!(steps.first(), Some(PersonaStep::Opened));
    for _ in 0..if first_opened { 0 } else { 4 } {
        out = run(&mut win, Vec::new());
    }
    let busy_kinds = crate::task::Kind::ALL;
    let mut outs = Vec::new();
    for step in steps {
        let mut pressed = None;
        let mut copied = Vec::new();
        blank.set(0);
        const ANSWERS: [crate::task::Kind; 3] = [crate::task::Kind::Vault, crate::task::Kind::Persona, crate::task::Kind::FaceBooks];
        let before: Vec<u64> = ANSWERS.iter().map(|k| win.shell.tasks.starts(*k)).collect();
        match step {
            PersonaStep::Tab(t) => win.go(Place::View(View::Persona, *t), clock.get()),
            PersonaStep::Press(name) => {
                let want = if name.contains(':') && (name.starts_with("cli:") || name.starts_with("persona:") || name.starts_with("reroot:")) { name.clone() } else { format!("persona:{name}") };
                let at = zikaron_ui::probe::spots(ctx).into_iter().find(|(n, _)| *n == want).map(|(_, r)| r.center());
                pressed = Some(at.is_some());
                if let Some(at) = at {
                    let press = |down| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: egui::Modifiers::NONE };
                    let _ = run(&mut win, vec![egui::Event::PointerMoved(at)]);
                    let o = run(&mut win, vec![press(true), press(false)]);
                    copied.extend(copied_of(&o));
                    let o = run(&mut win, vec![egui::Event::PointerGone]);
                    copied.extend(copied_of(&o));
                }
            }
            PersonaStep::Fill(field, text) => {
                let p = &mut win.ux.persona;
                match *field {
                    "name" => p.name = text.clone(),
                    "platform" => p.platform = text.clone(),
                    "handle" => p.handle = text.clone(),
                    "note" => p.note = text.clone(),
                    "address" => p.address = text.clone(),
                    "role" => p.role = text.clone(),
                    "sig" => p.sig = text.clone(),
                    "pin" => p.pin = crate::secret::Secret::of(text),
                    "consentId" => p.consent_id = text.clone(),
                    "consentRole" => p.consent_role = text.clone(),
                    "consentPin" => p.consent_pin = crate::secret::Secret::of(text),
                    "passNote" => win.ux.pass_note = text.clone(),
                    "passPin" => win.ux.pass_pin = crate::secret::Secret::of(text),
                    "rerootName" => win.ux.reroot.name = text.clone(),
                    "rerootChain" => win.ux.reroot.chain = text.clone(),
                    "rerootCheck" => {
                        if let Some(f) = win.shell.new_words.as_ref() {
                            let words = f.words();
                            for (k, p) in f.picks.iter().enumerate() {
                                let w = words.get(*p).map(|w| w.expose().to_string()).unwrap_or_default();
                                win.ux.reroot.answers[k] = crate::secret::Secret::of(&if text == "wrong" && k == 0 { format!("{w}x") } else { w });
                            }
                        }
                    }
                    _ => {}
                }
            }
            PersonaStep::Send => {
                if let Some(U3Confirm::Send { count }) = win.ux.u3.confirm.clone() {
                    for _ in 0..600 {
                        let _ = run(&mut win, Vec::new());
                        if win.shell.gas.is_some_and(|(n, _)| n == count) && !win.shell.tasks.in_flight(crate::task::Kind::Gas) {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    pressed = Some(true);
                    win.send_go(count, clock.get());
                } else {
                    pressed = Some(false);
                }
            }
            PersonaStep::SendAll => {
                let mut sent = 0;
                for _ in 0..8 {
                    if win.shell.sendable_here() == 0 {
                        break;
                    }
                    if !matches!(win.ux.u3.confirm, Some(U3Confirm::Send { .. })) {
                        win.persona_do(Does::Send, clock.get());
                    }
                    let Some(U3Confirm::Send { count }) = win.ux.u3.confirm.clone() else { break };
                    for _ in 0..600 {
                        let _ = run(&mut win, Vec::new());
                        if win.shell.gas.is_some_and(|(n, _)| n == count) && !win.shell.tasks.in_flight(crate::task::Kind::Gas) {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    win.send_go(count, clock.get());
                    sent += 1;
                    for _ in 0..3000 {
                        let _ = run(&mut win, Vec::new());
                        if !busy_kinds.iter().any(|k| win.shell.tasks.in_flight(*k)) {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                }
                pressed = Some(sent > 0);
            }
            PersonaStep::Settle => {
                for _ in 0..3000 {
                    let o = run(&mut win, Vec::new());
                    copied.extend(copied_of(&o));
                    if !busy_kinds.iter().any(|k| win.shell.tasks.in_flight(*k)) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
            PersonaStep::Hook(label) => hook(&mut win.shell, label),
            PersonaStep::Opened => {}
            PersonaStep::Wait(secs) => {
                let until = clock.get() + secs;
                while clock.get() < until {
                    let o = run(&mut win, Vec::new());
                    copied.extend(copied_of(&o));
                    if busy_kinds.iter().any(|k| win.shell.tasks.in_flight(*k)) {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                }
            }
        }
        let asked: Vec<crate::task::Kind> = ANSWERS.iter().zip(&before).filter(|(k, n)| win.shell.tasks.starts(**k) > **n).map(|(k, _)| *k).collect();
        for _ in 0..if matches!(step, PersonaStep::Opened) { 0 } else { 4 } {
            out = run(&mut win, Vec::new());
            copied.extend(copied_of(&out));
        }
        if !matches!(step, PersonaStep::Opened) {
            let started = |win: &Win| asked.iter().any(|k| win.shell.tasks.in_flight(*k));
            for _ in 0..3000 {
                if !started(&win) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
                out = run(&mut win, Vec::new());
                copied.extend(copied_of(&out));
            }
        }
        let tab = match win.ux.nav.place {
            Some(Place::View(View::Persona, t)) => t,
            _ => 0,
        };
        let sheet = if win.ux.persona.consent {
            Some("consent".to_string())
        } else if win.ux.pass_open {
            Some("pass".to_string())
        } else {
            win.ux.persona.sheet.as_ref().map(|s| s.name().to_string())
        };
        let trouble = win.ux.persona.trouble.as_ref().or(win.ux.pass_trouble.as_ref()).map(|f| f.raw());
        let send = match &win.ux.u3.confirm {
            Some(U3Confirm::Send { count }) => Some(*count),
            _ => None,
        };
        outs.push(PersonaOut {
            step: format!("{step:?}"),
            pressed,
            model: model(&win.shell, tab),
            sheet,
            send,
            trouble,
            copied,
            keys: zikaron_ui::probe::spots(ctx).into_iter().map(|(n, _)| n).collect(),
            texts: texts_of(&out).into_iter().map(|d| d.text).collect(),
            failed: win.shell.failed.iter().map(|(k, f)| format!("{} {}", k.as_str(), f.raw())).collect(),
            card: win.ux.u3.confirm.as_ref().map(|c| format!("{c:?}")),
            consent: win.ux.persona.consent_out.clone(),
            pass_shown: win.ux.pass_out.is_some(),
            reroot: win.ux.reroot.open.then(|| {
                let f = super::reroot::flow(&win.shell);
                format!(
                    "{:?} now={} go={} why={} chain={} chainSaid={} trouble={}",
                    win.ux.reroot.part,
                    f.as_ref().map(|f| f.now).unwrap_or(0),
                    f.as_ref().map(|f| super::reroot::go_said(&f.go)).unwrap_or_default(),
                    f.as_ref().map(|f| f.why.clone()).unwrap_or_default(),
                    win.ux.reroot.chain,
                    super::reroot::chain_trouble(&win.ux.reroot.chain).unwrap_or(""),
                    win.ux.reroot.trouble.as_ref().map(|t| t.raw()).unwrap_or_default()
                )
            }),
            reroot_code: win.ux.reroot.trouble.as_ref().and_then(|t| t.which()).map(|k| k.as_str().to_string()),
            reroot_steps: super::reroot::flow(&win.shell).map(|f| f.steps.iter().enumerate().map(|(i, s)| format!("{} {}", s.name, if s.done { "done" } else if i == f.now { "now" } else { "todo" })).collect()).unwrap_or_default(),
            reroot_t0: zikaron_ui::sheet::entered_at(ctx, "reroot"),
            entry: win.ux.nav.entry_key,
            blank: blank.get(),
            cut_short: zikaron_ui::probe::cuts_short(ctx).into_iter().filter(|(l, _)| l.order == egui::Order::Foreground).map(|(_, t)| t).collect(),
            card_step: win.card_step(),
        });
    }
    (win.shell, outs)
}
