use crate::say::{maybe, obj, text, Fault};
use crate::web::{Go, Text, Web};
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_vault::keybox;
use zikaron_webread::wire::W;
use zikaron_webunlock::{self as copy, Fresh, Head, NONCE, SALT, SECRET};

pub const KEY: &str = "zikaron-web-unlock";
pub const PRODUCT: &str = "zikaron";

struct Secret([u8; SECRET]);

impl Drop for Secret {
    fn drop(&mut self) {
        zikaron_vault::wipe::wipe(&mut self.0);
    }
}

fn bytes_of(args: &W, k: &str) -> Option<Vec<u8>> {
    hexfmt::decode(args.member(k)?.as_str()?)
}

fn secret_of(args: &W) -> Option<Secret> {
    let mut out = Secret([0; SECRET]);
    let given = args.member("secret")?.as_arr().filter(|a| a.len() == SECRET)?;
    for (to, from) in out.0.iter_mut().zip(given) {
        *to = u8::try_from(from.as_u64()?).ok()?;
    }
    Some(out)
}

impl Web {
    fn quick_able(&self) -> bool {
        self.site.as_ref().is_some_and(|s| s.quick)
    }

    pub(crate) fn offer_quick(&mut self, way: &'static str) -> bool {
        let offered = self.quick_able() && self.shelf.get(KEY).is_none();
        self.hold.quick_way = offered.then_some(way);
        offered
    }

    pub(crate) fn quick_head(&self) -> Option<Head> {
        copy::head(&self.shelf.get(KEY).filter(|_| self.quick_able())?).ok()
    }

    pub(crate) fn quick_gate(&self) -> Value {
        maybe(self.quick_head(), |h| obj(vec![("id", text(hexfmt::encode(&h.credential))), ("salt", text(hexfmt::encode(&h.input)))]))
    }

    pub(crate) fn open_quick(&mut self, way: Option<&str>) {
        if way == Some("settings") && self.unlocked() {
            self.offer_quick("settings");
        }
        let Some(way) = self.hold.quick_way.filter(|_| self.unlocked()) else {
            let to = if way == Some("settings") && self.unlocked() { "settings" } else { self.arrive() };
            return self.go("quick", to);
        };
        self.set("quick", if way == "settings" { "pin" } else { "" }, vec![("way", text(way)), ("left", Value::Null), ("detail", Value::Null)]);
    }

    pub(crate) fn act_quick(&mut self, name: &str, args: &W) -> bool {
        let detail = || args.member("detail").and_then(W::as_str).map(str::to_string);
        match (name, self.at("quick")) {
            ("quick-pin", "pin" | "wrong") => {
                let pin = Text::of(args, "pin");
                self.set("quick", "checking", Vec::new());
                self.work(move |w| {
                    w.with_pin(pin, false, |w, said| {
                        match said {
                            Ok(()) => w.set("quick", "", vec![("left", Value::Null)]),
                            Err(t) => w.missed("quick", "wrong", t),
                        }
                        Go::Done
                    })
                });
            }
            ("quick-on", "" | "missed") => self.set("quick", "asking", vec![("detail", Value::Null)]),
            ("quick-skip", "" | "asking" | "missed" | "no-seal" | "done") => {
                let to = match self.hold.quick_way.take() {
                    Some("new") => "new-done",
                    Some("import") => "import-check",
                    _ => "settings",
                };
                self.go("quick", to);
            }
            ("quick-refused", "asking") => {
                let sub = if args.member("why").and_then(W::as_str) == Some("no-seal") { "no-seal" } else { "missed" };
                self.set("quick", sub, vec![("detail", maybe(detail(), text))]);
            }
            ("quick-made", "asking") => {
                let (Some(secret), Some(credential), Some(input)) = (secret_of(args), bytes_of(args, "id"), bytes_of(args, "salt").and_then(|b| b.try_into().ok())) else {
                    self.set("quick", "no-seal", Vec::new());
                    return true;
                };
                self.work(move |w| w.seal_copy(secret, Head { credential, input }));
            }
            _ => return false,
        }
        true
    }

    fn seal_copy(&mut self, secret: Secret, head: Head) -> Go {
        let mut fresh = Fresh { salt: [0; SALT], nonce: [0; NONCE] };
        let made = self.shelf.fill(&mut fresh.salt).and_then(|()| self.shelf.fill(&mut fresh.nonce)).and_then(|()| keybox::with_master(|mk| copy::seal(PRODUCT, &secret.0, &head, &fresh, mk)));
        match made {
            Ok(Ok(b)) => self.shelf.set(KEY, b),
            Ok(Err(why)) => {
                self.set("quick", "no-seal", vec![("detail", text(format!("{why:?}")))]);
                return Go::Done;
            }
            Err(t) => return self.failed("quick", "", t),
        }
        Web::save_then(
            |w| {
                w.set("quick", "done", Vec::new());
                Go::Done
            },
            |w| {
                w.set("quick", "", Vec::new());
                w.refuse(Fault::new("WNotStored").next("WNotStoredNext"));
                Go::Done
            },
        )
    }

    pub(crate) fn quick_off(&mut self) {
        self.work(|w| {
            w.shelf.drop_key(KEY);
            Web::save_then(
                |_| Go::Done,
                |w| {
                    w.refuse(Fault::new("WNotStored").next("WNotStoredNext"));
                    Go::Done
                },
            )
        });
    }

    pub(crate) fn act_quick_gate(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("unlock")) {
            ("use-pin", "" | "asking") => self.set("unlock", "pin", Vec::new()),
            ("quick-open", "" | "pin" | "wrong" | "missed") if self.quick_head().is_some() => self.set("unlock", "asking", vec![("detail", Value::Null)]),
            ("quick-refused", "asking") if args.member("why").and_then(W::as_str) == Some("no-seal") => self.work(|w| w.copy_gone()),
            ("quick-refused", "asking") => {
                let detail = args.member("detail").and_then(W::as_str).map(str::to_string);
                self.set("unlock", "missed", vec![("detail", maybe(detail, text))]);
            }
            ("quick-secret", "asking") => {
                let secret = secret_of(args);
                self.set("unlock", "busy", Vec::new());
                self.work(move |w| w.open_by_copy(secret));
            }
            _ => return false,
        }
        true
    }

    fn open_by_copy(&mut self, secret: Option<Secret>) -> Go {
        let sealed = self.shelf.get(KEY).unwrap_or_default();
        let opened = secret.and_then(|s| copy::open(PRODUCT, &s.0, &sealed).ok());
        let mine = opened.and_then(|b| <[u8; 32]>::try_from(b.bytes()).ok()).is_some_and(|mut mk| {
            keybox::hold_master(&mk);
            zikaron_vault::wipe::wipe(&mut mk);
            keybox::master_is_this(&crate::who::vault(&self.shelf)).unwrap_or(false)
        });
        if mine && self.look().is_ok() && self.unlocked() {
            self.entered();
            return Go::Done;
        }
        self.copy_gone()
    }

    fn copy_gone(&mut self) -> Go {
        self.close();
        self.shelf.drop_key(KEY);
        Go::Save(Box::new(|w, _| {
            w.set("unlock", "gone", vec![("quick", Value::Null), ("left", Value::Null)]);
            Go::Done
        }))
    }
}
