use crate::plan::Row as Planned;
use crate::say::{int, list, maybe, obj, text, Fault};
use crate::web::{read_value, Go, Web};
use crate::who::Who;
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_ledger::book::{self, Entry, Kind};
use zikaron_ledger::face::{shape_of, Consent, Named, Shape, Table, Unwritten, Writer};
use zikaron_ledger::facegate::read_in;
use zikaron_webread::wire::W;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Account {
    pub platform: String,
    pub handle: String,
    pub bad: Option<&'static str>,
    pub ch: Option<char>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub consent: Consent,
    pub bad: Option<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Brought {
    pub accounts: Vec<Account>,
    pub items: Vec<Item>,
}

fn there(bad: Option<&str>) -> bool {
    matches!(bad, Some("bound" | "written"))
}

impl Brought {
    fn broken(&self) -> Option<Fault> {
        let account = self.accounts.iter().find_map(|a| Some((a.bad.filter(|b| !there(Some(b)))?, a.ch)));
        if let Some((bad, ch)) = account {
            return Some(match bad {
                "platform" => Fault::new("FaceSayPlatformLabel"),
                "char" => Fault::new("FaceSayHandleChar").args(ch.map(String::from).into_iter().collect()),
                "ends" => Fault::new("FaceSayHandleEnds"),
                _ => Fault::new("FaceSayHandleLength"),
            });
        }
        self.items.iter().find_map(|i| i.bad.filter(|b| !there(Some(b)))).map(|bad| Fault::new(if bad == "root" { "FaceSayConsentRoot" } else { "FaceSayConsentSigner" }))
    }

    fn fresh(&self) -> Vec<Planned> {
        let accounts = self.accounts.iter().filter(|a| a.bad.is_none()).map(|a| Planned::Account { platform: a.platform.clone(), handle: a.handle.clone() });
        accounts.chain(self.items.iter().filter(|i| i.bad.is_none()).map(|i| Planned::Bind { consent: i.consent.text() })).collect()
    }

    fn waits(&self) -> bool {
        self.accounts.iter().map(|a| a.bad).chain(self.items.iter().map(|i| i.bad)).any(|b| b == Some("written"))
    }

    fn fields(&self) -> Vec<(&'static str, Value)> {
        let account = |a: &Account| obj(vec![("platform", text(a.platform.clone())), ("handle", text(a.handle.clone())), ("bad", maybe(a.bad, text)), ("ch", maybe(a.ch, |c| text(String::from(c))))]);
        let item = |i: &Item| obj(vec![("role", text(i.consent.role.clone())), ("address", text(hexfmt::encode(&i.consent.address))), ("bad", maybe(i.bad, text))]);
        vec![("accounts", list(&self.accounts, account)), ("items", list(&self.items, item))]
    }
}

pub(crate) fn named_in(body: &Value) -> Option<Named> {
    let t = |k: &str| body.member(k).and_then(Value::as_str).map(str::to_string);
    match shape_of(body)? {
        Shape::Account => Some(Named::Account { platform: t("platform")?, handle: t("handle")? }),
        Shape::Key => Some(Named::Key { address: t("address")?.to_ascii_lowercase(), role: t("role")? }),
        _ => None,
    }
}

pub(crate) fn named_by(row: &Planned) -> Option<Named> {
    match row {
        Planned::Account { platform, handle } => Some(Named::Account { platform: platform.clone(), handle: handle.clone() }),
        Planned::Bind { consent } => Consent::parse(consent).ok().map(|c| key_of(&c)),
    }
}

fn key_of(c: &Consent) -> Named {
    Named::Key { address: hexfmt::encode(&c.address), role: c.role.clone() }
}

pub(crate) fn bound(t: Option<&Table>, face: &Named) -> bool {
    t.is_some_and(|t| t.faces.iter().any(|r| r.bound && r.named == *face))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    Live,
    Waits,
    Unseated,
}

fn stands(who: &Who, table: Option<&Table>, e: &Entry) -> Option<Stands> {
    let id = e.id_hex();
    if table.is_some_and(|t| read_in(t, &id)) {
        return None;
    }
    let step = who.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(&id)).map(|q| q.step.in_flight());
    match step {
        Some(false) => Some(Stands::Waits),
        Some(true) => Some(Stands::Unseated),
        None => who.queue.anchored.iter().any(|(a, _)| a.eq_ignore_ascii_case(&id)).then_some(Stands::Unseated),
    }
}

pub(crate) fn faces_of(who: &Who, table: Option<&Table>) -> Vec<(Named, Stands)> {
    let live = table.into_iter().flat_map(|t| &t.faces).filter(|r| r.bound && !matches!(r.named, Named::Persona(_)));
    let mut out: Vec<(Named, Stands)> = live.map(|r| (r.named.clone(), Stands::Live)).collect();
    let mut entries: Vec<Entry> = who.items.iter().filter_map(|b| book::check(b).ok()).filter(|e| e.kind == Kind::Face).collect();
    entries.sort_by_key(|e| e.seq);
    let written = entries.iter().filter_map(|e| Some((named_in(&e.body)?, stands(who, table, e)?)));
    for (face, at) in written.chain(who.plan.0.iter().filter_map(|r| Some((named_by(r)?, Stands::Waits)))) {
        if !out.iter().any(|(f, _)| *f == face) {
            out.push((face, at));
        }
    }
    out
}

impl Web {
    fn there(&self, face: &Named) -> Option<&'static str> {
        let who = self.who.as_ref()?;
        faces_of(who, self.faces.as_ref().map(|f| &f.table)).iter().find(|(f, _)| f == face).map(|(_, at)| if *at == Stands::Live { "bound" } else { "written" })
    }

    fn account(&self, platform: &str, handle: &str) -> Account {
        let writer = self.who.as_ref().and_then(|w| Writer::of(&w.items).ok());
        let (bad, ch) = match writer.map(|w| w.account(platform, handle, None)) {
            Some(Err(Unwritten::Label { .. })) => (Some("platform"), None),
            Some(Err(Unwritten::HandleChar(c))) => (Some("char"), Some(c)),
            Some(Err(Unwritten::HandleEnds)) => (Some("ends"), None),
            Some(Err(_)) => (Some("length"), None),
            Some(Ok(_)) => (self.there(&Named::Account { platform: platform.into(), handle: handle.into() }), None),
            None => (None, None),
        };
        Account { platform: platform.into(), handle: handle.into(), bad, ch }
    }

    fn item(&self, consent: Consent) -> Item {
        let root = self.who.as_ref().map(|w| w.root);
        let bad = if root != Some(consent.root) {
            Some("root")
        } else if !consent.holds() {
            Some("signer")
        } else {
            self.there(&key_of(&consent))
        };
        Item { consent, bad }
    }

    fn brought_by_the_site(&self) -> Option<Brought> {
        let t = self.task.as_ref().filter(|t| t.act == crate::site::Do::Link && t.accounts.len() + t.consents.len() > 0)?;
        let mut b = Brought::default();
        for a in t.accounts.iter().map(|(p, h)| self.account(p, h)) {
            if !b.accounts.contains(&a) {
                b.accounts.push(a);
            }
        }
        for i in t.consents.iter().filter_map(|c| Consent::parse(c).ok()).map(|c| self.item(c)) {
            if !b.items.iter().any(|x| key_of(&x.consent) == key_of(&i.consent)) {
                b.items.push(i);
            }
        }
        Some(b)
    }

    pub(crate) fn read_faces(&mut self, then: impl FnOnce(&mut Web, Result<(), crate::chain::Missed>, crate::chain::Read) + 'static) {
        let Some((root, pile)) = self.who.as_ref().map(|w| (w.root, w.items.clone())) else { return };
        self.look_for(
            "faces",
            move |look| async move { look.faces(&root, &pile).await },
            |w, got, read| {
                let got = got.map(|f| w.faces = Some(f));
                w.mark_form();
                then(w, got, read);
            },
        );
    }

    pub(crate) fn open_link(&mut self) {
        self.set("link", "reading", vec![("read", Value::Null), ("home", Value::Null), ("accounts", Value::Arr(Vec::new())), ("rows", Value::Arr(Vec::new())), ("pending", int(0u64)), ("readTo", Value::Null)]);
        self.resume();
        self.read_faces(|w, got, read| {
            let table = got.ok().and(w.faces.as_ref());
            let Some(who) = w.who.as_ref() else { return };
            let faces = faces_of(who, table.map(|f| &f.table));
            let word = |s: &Stands| text(match s {
                Stands::Live => "live",
                Stands::Waits => "waits",
                Stands::Unseated => "unseated",
            });
            let accounts = faces.iter().filter_map(|(f, s)| match f {
                Named::Account { platform, handle } => Some(obj(vec![("platform", text(platform.clone())), ("handle", text(handle.clone())), ("state", word(s))])),
                _ => None,
            });
            let rows = faces.iter().filter_map(|(f, s)| match f {
                Named::Key { address, role } => Some(obj(vec![("role", text(role.clone())), ("address", text(address.clone())), ("state", word(s))])),
                _ => None,
            });
            let home = table.and_then(|f| f.table.home).or(who.home_elsewhere(w.chain())).map(|c| if c == w.chain() { w.site.as_ref().map(|s| s.chain_name.clone()).unwrap_or_default() } else { c.to_string() });
            let fields = vec![
                ("read", read_value(&read)),
                ("home", maybe(home, text)),
                ("accounts", Value::Arr(accounts.collect())),
                ("rows", Value::Arr(rows.collect())),
                ("pending", int(w.due(crate::sends::Road::Link).len() as u64)),
                ("readTo", maybe(table.map(|f| f.moment), int)),
            ];
            w.set("link", "", fields);
        });
    }

    fn show_form(&mut self, sub: &str, b: Brought) {
        self.set("link-form", sub, b.fields());
        self.brought = b;
    }

    pub(crate) fn open_form(&mut self) {
        match self.brought_by_the_site() {
            Some(b) => self.show_form("from-site", b),
            None => self.show_form("", Brought::default()),
        }
        if self.faces.is_none() && !self.looking("faces") {
            self.read_faces(|_, _, _| {});
        }
    }

    fn mark_form(&mut self) {
        match self.at("link-form") {
            "from-site" => {
                if let Some(b) = self.brought_by_the_site() {
                    self.show_form("from-site", b);
                }
            }
            "one" => {
                let items = self.brought.items.iter().map(|i| self.item(i.consent.clone())).collect();
                let b = Brought { items, ..Brought::default() };
                match b.items.iter().find_map(|i| i.bad) {
                    Some(sub) => self.show_form(sub, Brought::default()),
                    None => self.show_form("one", b),
                }
            }
            _ => {}
        }
    }

    pub(crate) fn act_form(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("link-form")) {
            ("read-consent", "" | "one" | "not-consent" | "other-root" | "bad-signer" | "bound" | "written") => {
                let line = args.member("text").and_then(W::as_str).unwrap_or_default();
                match Consent::parse(line).ok().map(|c| self.item(c)) {
                    None => self.show_form("not-consent", Brought::default()),
                    Some(i) => match i.bad {
                        Some("root") => self.show_form("other-root", Brought::default()),
                        Some("signer") => self.show_form("bad-signer", Brought::default()),
                        Some(there) => self.show_form(there, Brought::default()),
                        None => self.show_form("one", Brought { items: vec![i], ..Brought::default() }),
                    },
                }
            }
            ("face-write", "one" | "from-site") => {
                if let Err(f) = self.may_send() {
                    self.refuse(f);
                } else if let Some(f) = self.brought.broken() {
                    self.refuse(f);
                } else {
                    let (fresh, waits) = (self.brought.fresh(), self.brought.waits());
                    match (fresh.is_empty(), waits) {
                        (false, _) => self.agree("link-form", fresh),
                        (true, true) => self.go("link-form", "link-send"),
                        (true, false) => self.nothing_left("link-form"),
                    }
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn act_account(&mut self, name: &str, args: &W) -> bool {
        if name != "FaceAccount" {
            return false;
        }
        if let Err(f) = self.may_send() {
            self.refuse(f);
            return true;
        }
        let given = |k: &str| args.member(k).and_then(W::as_str).unwrap_or_default().to_string();
        let a = self.account(given("platform").trim(), &given("handle"));
        let sub = match a.bad {
            None => {
                self.agree("link-account", vec![Planned::Account { platform: a.platform, handle: a.handle }]);
                return true;
            }
            Some("platform") => "bad-platform",
            Some("char") => "bad-char",
            Some("ends") => "bad-ends",
            Some("length") => "bad-length",
            Some(there) => there,
        };
        self.set("link-account", sub, vec![("ch", maybe(a.ch, |c| text(String::from(c))))]);
        true
    }

    fn agree(&mut self, screen: &'static str, fresh: Vec<Planned>) {
        self.work(move |w| {
            let shelf = w.shelf.clone();
            let Some(who) = w.who.as_mut() else { return Go::Done };
            let mut plan = who.plan.clone();
            plan.0.extend(fresh);
            if let Err(t) = who.plan_for(&shelf, plan) {
                w.back();
                w.refuse(t.into());
                return Go::Done;
            }
            Web::save_then(
                move |w| {
                    w.go(screen, "link-send");
                    Go::Done
                },
                |w| {
                    w.back();
                    w.refuse(Fault::new("WNotStored").next("WNotStoredNext"));
                    Go::Done
                },
            )
        });
    }
}
