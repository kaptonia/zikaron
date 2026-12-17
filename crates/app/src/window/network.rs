use super::*;

impl Win {
    pub(super) fn set_network(&mut self, ui: &mut egui::Ui, now: f64) {
        self.bridge_auto(ui.ctx(), now);
        self.chain_page(ui, now);
        stagger(ui, 5, |ui| self.net_global(ui, now));
        stagger(ui, 6, |ui| self.set_publish(ui));
        let none = || Val::text(t(Key::SetNone));
        let s = &self.shell.settings;
        let mut rows: Vec<(&str, Val)> = Vec::new();
        for c in &s.chains {
            rows.push((t(Key::BasisChain), Val::text(crate::readnets::called(c.chain_id, c.name.as_deref()).whole())));
            rows.push((t(Key::SetRegistry), Val::mono(zikaron::hexfmt::encode(&c.registry))));
            rows.push((t(Key::BasisFrom), Val::figure(c.from_block.to_string())));
            rows.push((t(Key::SetNodes), if c.nodes.is_empty() { none() } else { Val::mono(c.nodes.join("\n")) }));
        }
        if rows.is_empty() {
            rows.push((t(Key::BasisChain), none()));
        }
        stagger(ui, 8, |ui| details_card(ui, "network-details", &rows));
    }

    fn net_global(&mut self, ui: &mut egui::Ui, now: f64) {
        let stored = self.shell.settings.log_asks().to_string();
        let rest_on = self.shell.settings.rest_on;
        let s = self.shell.settings.clone();
        let (mut asks, mut rest_flip, mut auto_flip) = (None, false, false);
        let mut proxy = None;
        card::section(ui, t(Key::NetReadAnchor), "", |ui| {
            card::form(ui, |ui, f| {
                f.keep(ui);
                f.key("log-asks");
                let words = card::SettingWords { save: t(Key::DoSetLogAsks), saved: t(Key::SettingSaved), unit: "", hint: "", key_w: 92.0 };
                let check = |x: &str| match x.parse::<u64>() {
                    Ok(n) if zikaron_anchor::action::asks_within(n) => Ok(()),
                    _ => Err(t(Key::LogAsksRange)),
                };
                asks = f.setting(ui, t(Key::SetLogAsks), &mut self.ux.asks_edit, &stored, 90.0, words, check);
                f.key("rest-mode");
                rest_flip = f.switch(ui, t(Key::NetRestMode), "", rest_on, true);
                f.key("auto-anchor");
                auto_flip = f.switch(ui, t(Key::SetAutoAnchor), "", s.auto_anchor, true);
                proxy = Some(self.proxy_rows(ui, f));
            });
        });
        if let Some(n) = asks.and_then(|x| x.parse::<u64>().ok()) {
            if matches!(self.act(Action::SetLogAsks { n }, now), Applied::LogAsks(_)) {
                self.ux.asks_edit.land();
            }
        }
        if rest_flip {
            self.act(Action::SetRestMode { on: !rest_on }, now);
        }
        if auto_flip {
            self.act(Action::SetAutoAnchor { on: !s.auto_anchor }, now);
        }
        if let Some(p) = proxy {
            self.proxy_act(p, now);
        }
    }

    fn proxy_rows(&mut self, ui: &mut egui::Ui, f: &mut card::Form) -> ProxyAsk {
        use crate::machine::proxy::{NONE, SYSTEM};
        use crate::proxycells::{self as pc, Bad};
        let written = self.shell.machine.proxy.clone();
        let cur = match written.as_deref().map(str::trim) {
            None | Some(SYSTEM) => 0,
            Some(NONE) => 1,
            Some(_) => 2,
        };
        let saved = written.as_deref().filter(|_| cur == 2).and_then(pc::of_saved);
        if cur == 2 && !self.ux.proxy_seeded {
            if let Some((cells, _)) = &saved {
                self.typed.proxy = cells.clone();
            }
            self.ux.proxy_seeded = true;
        }
        let shown = if self.ux.proxy_manual { 2 } else { cur };
        let choices: Vec<seg::Cell> = [Key::ProxySystem, Key::ProxyOff, Key::ProxyManual].iter().map(|k| seg::Cell::from(t(*k))).collect();
        let open = self.ux.proxy_manual || cur == 2;
        let c = &mut self.typed.proxy;
        let checked = pc::check(c);
        let is_bad = |b: Bad| matches!(&checked, Err(v) if v.contains(&b));
        let mut hit = false;
        let mut to_save = None;
        let pick;
        {
            f.key("proxy");
            pick = f.with(ui, t(Key::SetProxy), "", |ui| seg::seg(ui, "set-proxy", &choices, shown));
            if open {
            f.key("cells");
            f.panel(ui, |ui| {
                fields::stack(ui, |ui, st| {
                    let kinds: Vec<seg::Cell> = pc::KINDS.iter().map(|(_, w)| seg::Cell::from(*w)).collect();
                    let at = pc::KINDS.iter().position(|(k, _)| *k == c.kind).unwrap_or(0);
                    if let Some(i) = st.field(ui, t(Key::U3RawType), None, None, |ui, _| seg::seg(ui, "proxy-kind", &kinds, at)) {
                        c.kind = pc::KINDS[i].0;
                    }
                    let host_line = (is_bad(Bad::Host) && !c.host.trim().is_empty()).then(|| (t(Key::ProxyBadHost), true));
                    let port_line = (is_bad(Bad::Port) && !c.port.trim().is_empty()).then(|| (t(Key::ProxyBadPort), true));
                    let (host, _) = st.pair_w(
                        ui,
                        128.0,
                        |ui, st| st.field(ui, t(Key::ProxyCellHost), None, host_line, |ui, w| fields::line(ui, &mut c.host, t(Key::ProxyHint), w, fields::Look { mono: true, ..Default::default() })),
                        |ui, st| st.field(ui, t(Key::ProxyCellPort), None, port_line, |ui, w| fields::line(ui, &mut c.port, "", w, fields::Look { mono: true, ..Default::default() })),
                    );
                    let pasted: Option<String> = ui.input(|i| {
                        let p: String = i.events.iter().filter_map(|e| if let egui::Event::Paste(p) = e { Some(p.as_str()) } else { None }).collect();
                        (!p.is_empty()).then_some(p)
                    });
                    if let Some(split) = pc::split_in(c, pasted.as_deref(), host.has_focus()) {
                        *c = split;
                    }
                    let user_shown = !(c.user.is_empty() && c.pass.is_empty());
                    let user_line = if is_bad(Bad::UserLong) && user_shown {
                        Some((t(Key::ProxyBadUserLong), true))
                    } else if is_bad(Bad::UserMissing) && user_shown {
                        Some(("", true))
                    } else {
                        None
                    };
                    let user_label = if pc::takes_password(c.kind) { Key::ProxyCellUser } else { Key::ProxyCellUserId };
                    let takes = pc::takes_password(c.kind);
                    let saved_proxy = written.as_deref().and_then(|w| zikaron_net::proxy_of(w).ok());
                    let typed_proxy = pc::check(c).ok().and_then(|a| zikaron_net::proxy_of(&a).ok());
                    let pass_line = if is_bad(Bad::PassLong) {
                        Some((t(Key::ProxyBadPassLong), true))
                    } else if takes && matches!((&saved_proxy, &typed_proxy), (Some(s), Some(t_)) if pc::password_stays(s, t_)) {
                        Some((t(Key::ProxyPasswordSet), false))
                    } else {
                        None
                    };
                    st.pair(
                        ui,
                        |ui, st| st.field(ui, t(user_label), Some(t(Key::ProxyCellOptional)), user_line, |ui, w| fields::line(ui, &mut c.user, "", w, fields::Look::default())),
                        |ui, st| {
                            if takes {
                                st.field(ui, t(Key::IdPassword), Some(t(Key::ProxyCellOptional)), pass_line, |ui, w| input::secret_line_w_marked(ui, &mut c.pass, "", w, false));
                            }
                        },
                    );
                    let typed_pass = !c.pass.is_empty() && takes;
                    let shown_written = written.as_deref().map(|w| zikaron_net::proxy_text_shown(w).0).unwrap_or_default();
                    to_save = pc::check(c).ok().filter(|a| cur != 2 || typed_pass || zikaron_net::proxy_text_shown(a).0 != shown_written);
                    st.foot(ui, |ui| hit = key::key(ui, t(Key::ReadNetSave), Role::Secondary, to_save.is_some()).clicked());
                });
            });
            }
        }
        ProxyAsk { pick, hit, to_save, cur, shown }
    }

    fn proxy_act(&mut self, p: ProxyAsk, now: f64) {
        use crate::machine::proxy::{NONE, SYSTEM};
        let ProxyAsk { pick, hit, to_save, cur, shown } = p;
        match pick {
            Some(2) => self.ux.proxy_manual = true,
            Some(i) if i == cur => self.ux.proxy_manual = false,
            Some(i) if i != shown => {
                self.ux.proxy_manual = false;
                self.act(Action::SetProxy { choice: if i == 0 { SYSTEM } else { NONE }.to_string() }, now);
            }
            _ => {}
        }
        if let (true, Some(address)) = (hit, to_save) {
            self.act(Action::SetProxy { choice: address }, now);
            if self.shell.machine.proxy.as_deref().is_some_and(|p| p != SYSTEM && p != NONE) {
                self.ux.proxy_manual = false;
                self.ux.proxy_seeded = false;
                self.typed.proxy.pass.clear();
            }
        }
    }
}

struct ProxyAsk {
    pick: Option<usize>,
    hit: bool,
    to_save: Option<String>,
    cur: usize,
    shown: usize,
}

pub(super) fn service_label(base: &str) -> Key {
    use zikaron_anchor::rest::Service;
    match zikaron_anchor::rest::base_of(base).map(|t| Service::of(&t.host)) {
        Ok(Service::Etherscan) => Key::NetSvcEtherscan,
        Ok(Service::Blockscout) => Key::NetSvcBlockscout,
        _ => Key::NetSvcLike,
    }
}
