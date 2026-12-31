use std::collections::BTreeSet;

use zikaron::json::Value;

use super::answer::fault_out;
use super::asks::KitAsk;
use super::{alerts, checks, deals, facts, holds, keep, kits, options, record_code, selves, setup, turning, On, Hand};
use crate::lang::{t, Key};
use crate::peekx::{Ask, Got};
use crate::shell::{SendNow, Shell};
use crate::shown::{self, b, len, list, n, obj, opt, s, text};
use crate::turn::Card;

pub const PAGES: [&str; 16] = ["shell", "vault", "wizard", "home", "alerts", "works", "ledger", "grants", "held", "verify", "kit", "persona", "settings", "send", "record", "code"];

const ASKED_EVERY_TURN: [&str; 5] = ["shell", "vault", "wizard", "send", "record"];

struct Look<'a>(&'a Value);

impl<'a> Look<'a> {
    fn word(&self, key: &str) -> Result<&'a str, String> {
        match self.0.member(key) {
            None | Some(Value::Null) => Ok(""),
            Some(x) => x.as_str().ok_or_else(|| format!("{key} is not text")),
        }
    }

    fn named(&self, key: &str) -> Result<Option<&'a str>, String> {
        self.word(key).map(|x| Some(x).filter(|x| !x.is_empty()))
    }

    fn whole(&self, key: &str) -> Result<Option<u64>, String> {
        self.count(key).map(|x| x.map(|x| x as u64))
    }

    fn count(&self, key: &str) -> Result<Option<usize>, String> {
        match self.0.member(key) {
            None | Some(Value::Null) => Ok(None),
            Some(x) => x.as_int().and_then(|x| usize::try_from(x).ok()).map(Some).ok_or_else(|| format!("{key} is not a whole number")),
        }
    }

    fn flag(&self, key: &str) -> Result<bool, String> {
        match self.0.member(key) {
            None | Some(Value::Null) => Ok(false),
            Some(Value::Bool(on)) => Ok(*on),
            Some(_) => Err(format!("{key} is not true or false")),
        }
    }

    fn words(&self, key: &str) -> Result<Vec<String>, String> {
        match self.0.member(key) {
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(x) => x.as_arr().and_then(|all| all.iter().map(|x| x.as_str().map(str::to_string)).collect::<Option<_>>()).ok_or_else(|| format!("{key} is not a list of text")),
        }
    }

    fn range(&self) -> Result<(String, String), String> {
        Ok((self.word("from")?.to_string(), self.word("to")?.to_string()))
    }
}

fn card_of(name: &str) -> Result<Option<Card>, String> {
    Ok(Some(match name {
        "" => return Ok(None),
        "send" => Card::Send,
        "rotate" => Card::Rotate,
        "upgrade" => Card::Upgrade,
        "reroot" => Card::Reroot,
        "bridge" => Card::Bridge,
        "grant" => Card::Grant,
        other => return Err(format!("not a card: {other}")),
    }))
}

fn files_of(shell: &Shell, id: &str) -> Vec<String> {
    match shell.peek_landed(&Ask::Files { id: id.to_string(), table: shell.rows_gen }) {
        Some(Got::Files(names)) => names.clone(),
        _ => Vec::new(),
    }
}

fn kits_room(shell: &Shell) -> Value {
    opt(shell.home.as_ref(), |h| s(h.dir(crate::home::Slot::Kits).display().to_string()))
}

fn vault_out(sh: &Shell, look: &Look<'_>) -> Result<Vec<(&'static str, Value)>, String> {
    let now = sh.identities.as_ref().and_then(crate::identity::now_row).map(|(row, _)| row.id);
    let summary = |p: &Option<(String, crate::backup::Summary)>| {
        opt(p.as_ref(), |(_, x)| obj(vec![("created", n(x.created)), ("identities", len(x.identities)), ("entries", len(x.entries)), ("records", len(x.records)), ("held", len(x.held)), ("said", s(shown::said::backup_content(x)))]))
    };
    let seat = |row: &crate::identity::Row, r| text(row.current(r).map(|a| a.hex()));
    Ok(vec![
        ("anchor", text(sh.anchor.map(|a| a.hex()))),
        ("autoLock", b(sh.machine.auto_lock)),
        ("autoLockSecs", n(sh.machine.auto_lock_secs)),
        ("backupAt", opt(sh.machine.backup.as_ref(), |x| n(x.at))),
        ("backupMade", summary(&sh.backup_made)),
        ("backupPeek", summary(&sh.backup_peek)),
        (
            "damaged",
            match &sh.vault {
                crate::shell::Vault::Damaged(f) => fault_out(f),
                _ => Value::Null,
            },
        ),
        ("firstOpen", opt(crate::steps::Progress::of(sh).first_open(), |x| s(format!("{x:?}")))),
        ("fresh", opt(sh.new_words.as_ref(), |f| obj(vec![("picks", list(f.picks, len))]))),
        ("gate", shown::gate::out(sh, look.flag("recover")?, look.flag("reseal")?)),
        (
            "identities",
            list(sh.identities.iter().flat_map(|r| r.rows.iter()), |row| {
                obj(vec![
                    ("id", s(&row.id)),
                    ("label", s(&row.label)),
                    ("name", s(shown::words::id_name(row))),
                    ("kind", s(t(shown::words::id_kind_key(row.kind())))),
                    ("author", seat(row, crate::roles::Role::Author)),
                    ("grantee", seat(row, crate::roles::Role::Grantee)),
                    ("authorRoot", text(row.address(crate::roles::Role::Author).map(|a| a.hex()))),
                    ("granteeRoot", text(row.address(crate::roles::Role::Grantee).map(|a| a.hex()))),
                    ("primary", b(sh.primary.as_ref().is_some_and(|(p, _)| p.eq_ignore_ascii_case(&row.id)))),
                    ("current", b(now.as_deref() == Some(row.id.as_str()))),
                ])
            }),
        ),
        ("kept", b(crate::originals::any())),
        ("lang", s(crate::lang::lang().as_str())),
        ("look", s(sh.machine.appearance.clone().unwrap_or_default())),
        ("primaryKind", text(sh.primary.as_ref().map(|(_, k)| k.as_str()))),
        ("recoverable", b(sh.vault_recoverable)),
        ("rekeying", b(sh.rekeying)),
        ("role", s(sh.settings.role.as_str())),
        ("swapping", b(sh.swapping)),
        ("triesLeft", opt(crate::keybox::tries_left().ok(), n)),
        ("unlocked", b(sh.unlocked())),
        ("vault", s(sh.vault.as_str())),
        ("wordsShown", b(sh.words.is_some())),
    ])
}

pub(super) fn may_write(sh: &Shell) -> Option<Value> {
    let stands = |kind: &str, why: String| Some(obj(vec![("kind", s(kind)), ("why", s(why))]));
    let bare = |k: Key| t(k).trim_end_matches(['\u{3002}', '.']).to_string();
    if let Some(bar) = shown::seen(sh).bar(false) {
        return stands("ro", bar.word);
    }
    if sh.anchor.is_none() {
        return stands("key", bare(Key::U4NeedKeyWhat));
    }
    if !sh.rooted {
        return stands("book", bare(Key::U4NeedLedgerWhat));
    }
    sh.may_write_entries_shown().err().and_then(|f| stands("ro", f.human().to_string()))
}

fn send_now(sh: &Shell) -> Value {
    let (word, count) = match sh.send_now() {
        SendNow::Can(count) => ("can", count),
        SendNow::Reading => ("reading", 0),
        SendNow::Out => ("out", 0),
        SendNow::Nothing => ("nothing", 0),
    };
    obj(vec![("kind", s(word)), ("n", len(count))])
}

fn text3<const N: usize>(all: Vec<String>, key: &str) -> Result<[String; N], String> {
    if all.is_empty() {
        return Ok(std::array::from_fn(|_| String::new()));
    }
    all.try_into().map_err(|_| format!("{key} is not {N} cells"))
}

fn part<'a>(look: &Look<'a>, key: &str) -> Result<Option<Look<'a>>, String> {
    match look.0.member(key) {
        None | Some(Value::Null) => Ok(None),
        Some(x) if x.is_obj() => Ok(Some(Look(x))),
        Some(_) => Err(format!("{key} is not an object")),
    }
}

fn span_cells(f: &Look<'_>) -> Result<deals::Cells, String> {
    Ok(deals::Cells {
        days: f.count("days")?.and_then(|x| u32::try_from(x).ok()).unwrap_or_default(),
        none: f.flag("none")?,
        day: f.word("day")?.to_string(),
        at: text3(f.words("at")?, "at")?,
        lasts: text3(f.words("lasts")?, "lasts")?,
        end: f.word("end")?.to_string(),
    })
}

impl Hand {
    fn kit_page(&mut self, look: &Look<'_>) -> Result<(Value, Value), String> {
        let (from, to, ids, paths) = (look.word("from")?, look.word("to")?, look.word("ids")?, look.words("paths")?);
        self.wants_kit(&KitAsk { from: from.to_string(), to: to.to_string(), ids: ids.to_string(), paths: paths.clone() });
        if look.flag("copies")? {
            self.wants_copies();
        }
        let sh = &self.shell;
        let page = kit_view(sh, look)?;
        let ask = sh.home.as_ref().map(|h| Ask::Kit { home: h.root().to_path_buf(), pick: crate::peekx::pick_input(from, to, ids), rows: sh.rows_gen });
        let landed = ask.as_ref().and_then(|a| sh.peek_landed(a));
        let picked = match landed {
            Some(Got::Kit { preview: Ok((ids, _)), .. }) => ids.clone(),
            _ => Vec::new(),
        };
        let more = kits::out(
            sh,
            &kits::View {
                picked: &picked,
                ids,
                from,
                to,
                folder: look.flag("folder")?,
                addressed: look.flag("addressed")?,
                recipient: look.word("recipient")?,
                recipient_key: look.word("recipientKey")?,
                vetting: paths.iter().any(|p| !sh.vetted.contains_key(p)),
                read: landed.is_some() || crate::kitx::Pick::parse_ids(from, to, ids).is_err(),
            },
        );
        Ok((page, more))
    }

    fn verify_page(&mut self, look: &Look<'_>) -> Result<(Value, Value), String> {
        self.wants_issuer();
        let open = look.word("open")?;
        let (sides, siding) = self.sides();
        let code = self.asks.code.as_ref().map(|c| c.room.as_str());
        let more = checks::out(&self.shell, &checks::View { open, hop: look.count("hop")?.unwrap_or_default(), issuer: self.issuer_here(), code, sides, siding });
        let page = shown::verify::out(&self.shell, &shown::verify::View { open });
        let cells = checks::cells(look.word("url")?, look.word("hash")?, look.word("address")?, &checks::nodes_typed(&self.shell, look.word("nodes")?), look.word("registry")?, look.word("fromBlock")?);
        let mut more = more;
        if let Value::Obj(rows) = &mut more {
            rows.push(("cells".to_string(), cells));
            rows.push(("when".to_string(), text(checks::end_of(look.word("when")?).map(|t| t.to_string()))));
        }
        Ok((page, more))
    }

    fn held_page(&mut self, look: &Look<'_>) -> Result<(Value, Value), String> {
        let (open, upstream, add) = (look.word("open")?, look.word("upstream")?, look.word("add")?);
        if !open.is_empty() {
            self.kept_of(open);
        }
        let read = if add.is_empty() { None } else { self.wants_grant_file(add) };
        let sh = &self.shell;
        let page = shown::held::out(sh, &shown::held::View { query: look.word("q")?, range: look.range()?, by_issuer: look.flag("byIssuer")?, open, upstream });
        let more = holds::out(sh, &holds::View { query: look.word("q")?, range: look.range()?, open, upstream, kept: self.kept_here(open), add: read, adding: !add.is_empty() });
        Ok((page, more))
    }

    fn grants_page(&mut self, look: &Look<'_>) -> Result<(Value, Value), String> {
        let form = part(look, "form")?;
        let span = match form.as_ref() {
            None => None,
            Some(f) => {
                let span = deals::span(self.shell.chain_now(), (self.shell.clock)(), &span_cells(f)?);
                self.wants_clash(f.word("work")?, &span);
                Some(span)
            }
        };
        let sh = &self.shell;
        let seen = shown::seen(sh);
        let judged = match (form.as_ref(), span.as_ref()) {
            (Some(f), Some(x)) => {
                let typed = shown::grants::Form {
                    grantee: f.word("grantee")?,
                    work: f.word("work")?,
                    terms: f.word("terms")?,
                    upstream: f.word("upstream")?,
                    scope: f.word("scope")?,
                    exclusive: f.flag("exclusive")?,
                    from: &x.from,
                    to: &x.to,
                    days: f.count("days")?.and_then(|x| u32::try_from(x).ok()).unwrap_or_default(),
                    terms_file: f.named("termsFile")?,
                };
                let mut judged = seen.grant_form(&typed);
                if x.bad() && judged.ready {
                    judged.ready = false;
                }
                Some(judged)
            }
            _ => None,
        };
        let window = judged.as_ref().and_then(|j| j.window);
        let view = shown::grants::View { query: look.word("q")?, range: look.range()?, open: look.word("open")?, form: None };
        let mut page = shown::grants::out(sh, &view);
        if let (Value::Obj(cells), Some(j)) = (&mut page, judged.as_ref()) {
            cells.retain(|(k, _)| k != "form");
            cells.push(("form".to_string(), shown::grants::form_out(j)));
        }
        let more = deals::out(
            sh,
            &deals::View {
                query: look.word("q")?,
                range: look.range()?,
                open: look.word("open")?,
                pick: deals::Pick { query: look.word("wq")?, range: (look.word("wfrom")?.to_string(), look.word("wto")?.to_string()) },
                span: span.map(|x| (x, window)),
                revoking: self.asks.revoking(),
            },
        );
        Ok((page, more))
    }
}

fn kit_view(sh: &Shell, look: &Look<'_>) -> Result<Value, String> {
    let (from, to, ids) = (look.word("from")?, look.word("to")?, look.word("ids")?);
    let paths = look.words("paths")?;
    let off: BTreeSet<String> = look.words("off")?.into_iter().collect();
    let parsed = crate::kitx::Pick::parse_ids(from, to, ids);
    let ask = sh.home.as_ref().map(|h| Ask::Kit { home: h.root().to_path_buf(), pick: crate::peekx::pick_input(from, to, ids), rows: sh.rows_gen });
    let read = ask.as_ref().filter(|_| parsed.is_ok()).and_then(|a| sh.peek_landed(a));
    let human = |f: &crate::fault::Fault| f.human().to_string();
    let (picked, trouble, originals, admit, withdrawn) = match (read, &parsed) {
        (_, Err(f)) => (Vec::new(), Some(human(f)), None, None, Vec::new()),
        (Some(Got::Kit { preview, originals, admit, withdrawn }), _) => {
            let (picked, trouble) = match preview {
                Ok((ids, _)) => (ids.clone(), None),
                Err(f) => (Vec::new(), Some(human(f))),
            };
            (picked, trouble, Some(originals.clone().map_err(|f| human(&f))), admit.clone(), withdrawn.iter().flatten().map(|o| o.name.clone()).collect())
        }
        _ => (Vec::new(), None, None, None, Vec::new()),
    };
    let names = match sh.peek_landed(&Ask::Names { paths: paths.clone() }) {
        Some(Got::Names(read)) if !paths.is_empty() => shown::kit::names_said(read.clone()),
        _ => Vec::new(),
    };
    let attach = paths.join("\n");
    let view = shown::kit::View {
        ids,
        from,
        to,
        picked: &picked,
        trouble: trouble.as_deref(),
        originals: originals.as_ref(),
        admit: admit.as_ref(),
        withdrawn: &withdrawn,
        off: &off,
        attach: &attach,
        names: &names,
        addressed: look.flag("addressed")?,
        recipient: look.word("recipient")?,
        recipient_key: look.word("recipientKey")?,
    };
    Ok(shown::kit::out(sh, &view))
}

impl Hand {
    pub fn snapshot(&mut self, page: &str, look: &Value) -> Result<Value, String> {
        if !PAGES.contains(&page) {
            return Err(format!("not a page: {page}"));
        }
        if !look.is_obj() {
            return Err("the look is not an object".to_string());
        }
        let look = Look(look);
        let card = card_of(look.word("card")?)?;
        if self.shell.unlocked() && !ASKED_EVERY_TURN.contains(&page) {
            self.on = On { page: page.to_string(), card };
            self.read_here();
        }
        if self.shell.unlocked() && page == "wizard" && look.flag("up")? {
            for a in crate::turn::due(&mut self.shell, page) {
                let _ = crate::action::apply(&mut self.shell, a);
            }
        }
        let mut asked = match page {
            "grants" => Some(self.grants_page(&look)?),
            "held" => Some(self.held_page(&look)?),
            "kit" => Some(self.kit_page(&look)?),
            "verify" => Some(self.verify_page(&look)?),
            _ => None,
        };
        let mut moving = match look.flag("move")? {
            true if page == "settings" => Some(self.wants_moving(look.whole("chain")?.unwrap_or_default())),
            _ => None,
        };
        let bridge = match part(&look, "bridge")? {
            Some(x) if page == "settings" => Some((x.whole("from")?.unwrap_or_default(), x.whole("to")?.unwrap_or_default(), x.word("amount")?.to_string())),
            _ => None,
        };
        let sh = &self.shell;
        let recent: Vec<String> = sh.rows.as_ref().map(|(r, _)| r.iter().take(5).map(|r| r.id.to_ascii_lowercase()).collect()).unwrap_or_default();
        let open = look.word("open")?;
        let (mut rows, view): (Vec<(&'static str, Value)>, Option<Value>) = match page {
            "vault" => (vault_out(sh, &look)?, None),
            "shell" => {
                let (name, kind) = shown::seen(sh).me();
                (
                    vec![
                        ("alerts", len(alerts::alerts(sh).len())),
                        ("auto", b(sh.settings.auto_anchor)),
                        ("banner", opt(shown::seen(sh).bar(false).as_ref(), shown::alerts::bar_out)),
                        ("documents", s(&sh.documents)),
                        ("flying", list(sh.tasks.flying(), |k| s(k.as_str()))),
                        ("me", obj(vec![("name", s(name)), ("kind", s(kind))])),
                        ("oldView", opt(sh.old_view.as_ref(), |v| n(v.at))),
                        ("role", s(sh.settings.role.as_str())),
                        ("seatWish", text(sh.seat_wish.map(|r| r.as_str()))),
                        ("noNodes", b(facts::no_nodes(sh))),
                        ("reading", b(!self.beat.syncing.is_empty())),
                        ("seat", facts::seat_out(sh)),
                        ("sendNow", send_now(sh)),
                        ("status", shown::home::status_out(sh, &self.beat, self.last_input)),
                        ("maySend", facts::may_out(sh.may_send_entries())),
                        ("mayWrite", opt(may_write(sh), |v| v)),
                        ("unqueued", facts::unqueued(sh)),
                        ("vault", s(sh.vault.as_str())),
                    ],
                    None,
                )
            }
            "wizard" => (
                vec![
                    ("carries", opt(sh.backup_carries(), |(ids, items, records)| list([ids, items, records], len))),
                    ("chainSaved", opt(sh.chain_saved.as_ref(), |x| obj(vec![("ok", b(x.is_ok())), ("fault", opt(x.as_ref().err(), fault_out))]))),
                    ("backing", setup::backup_steps(sh)),
                    ("checking", b(sh.tasks.in_flight(crate::task::Kind::ChainCheck))),
                    ("own", setup::cells_out(sh, &look.words("cells")?)),
                ],
                Some(shown::wizard::out(sh, &shown::wizard::View { step: look.count("step")?, checking: look.flag("checking")?, network: look.named("network")? })),
            ),
            "home" => (
                vec![
                    ("lately", if sh.settings.role == crate::roles::Role::Grantee { holds::recent(sh, &self.asks.past) } else { Value::Null }),
                    ("more", facts::briefs(sh, |r| recent.contains(&r.id.to_ascii_lowercase()))),
                    ("readBad", facts::read_bad(sh)),
                    ("seat", facts::seat_out(sh)),
                ],
                Some(shown::home::out(sh)),
            ),
            "alerts" => (vec![("phone", alerts::out(sh))], Some(shown::alerts::out(sh))),
            "works" => (
                vec![
                    ("last", facts::last_out(sh)),
                    ("more", facts::briefs(sh, |r| r.kind == zikaron_glue::book::Kind::History || r.lamp.in_queue() || r.lamp == crate::ledgerx::Lamp::Included)),
                    ("one", facts::one(sh, open)),
                    ("open", text(look.named("open")?)),
                    ("queueBad", facts::queue_bad(sh)),
                    ("readBad", facts::read_bad(sh)),
                    ("sendNow", send_now(sh)),
                ],
                Some(shown::works::out(sh, &shown::works::View { query: look.word("q")?, range: look.range()?, open, files: &files_of(sh, open) })),
            ),
            "ledger" => (
                vec![
                    ("audit", facts::check_out(sh, self.last_input)),
                    ("more", facts::briefs(sh, |_| true)),
                    ("one", facts::one(sh, open)),
                    ("open", text(look.named("open")?)),
                    ("readBad", facts::read_bad(sh)),
                    ("reconciled", opt(sh.reconciled.as_ref(), |(label, whole, entries)| obj(vec![("label", s(label)), ("complete", b(*whole)), ("entries", len(*entries))]))),
                    ("upgrade", text(sh.upgrade.as_ref().map(|x| x.as_str()))),
                ],
                Some(shown::ledger::out(sh, &shown::ledger::View { query: look.word("q")?, range: look.range()?, filter: look.count("filter")?.unwrap_or_default(), open, files: &files_of(sh, open), now: self.last_input })),
            ),
            "grants" => {
                let (page, more) = asked.take().unwrap_or((Value::Null, Value::Null));
                (vec![("more", more), ("room", kits_room(sh))], Some(page))
            }
            "held" => {
                let (page, more) = asked.take().unwrap_or((Value::Null, Value::Null));
                (vec![("more", more), ("rows", held_rows(sh))], Some(page))
            }
            "verify" => {
                let (page, more) = asked.take().unwrap_or((Value::Null, Value::Null));
                (vec![("more", more)], Some(page))
            }
            "kit" => {
                let (page, more) = asked.take().unwrap_or((Value::Null, Value::Null));
                (vec![("copies", crate::cli_local::kits(&sh.kits_here().unwrap_or_default())), ("more", more), ("room", kits_room(sh))], Some(page))
            }
            "code" => (vec![("shown", opt(self.asks.code.as_ref(), |c| record_code::out(sh, &c.read, &c.room)))], None),
            "persona" => (vec![("carries", selves::carries(sh)), ("more", selves::facts(sh, open)), ("reroot", selves::reroot_more(sh))], Some(shown::persona::out(sh, look.count("tab")?.and_then(|x| u8::try_from(x).ok()).unwrap_or_default()))),
            "settings" => (
                vec![
                    ("chains", crate::cli_local::chains(&sh.settings)),
                    ("conflict", facts::conflict(sh)),
                    ("update", self.update_out()),
                    ("watch", self.watch_out()),
                    ("more", options::out(sh, &options::View { chain: look.whole("chain")?, moving: moving.take(), bridge: bridge.as_ref().map(|(from, to, typed)| (*from, *to, typed.as_str())) })),
                ],
                Some(shown::settings::out(sh)),
            ),
            "record" => {
                let made_for = match look.0.member("for") {
                    None | Some(Value::Null) => Look(&Value::Null),
                    Some(x) if x.is_obj() => Look(x),
                    Some(_) => return Err("for is not an object".to_string()),
                };
                let made_for = [made_for.word("app")?, made_for.word("identity")?, made_for.word("ref")?, made_for.word("seat")?];
                (vec![("shown", keep::out(sh, &self.keep, &keep::View { made_for, asked: look.flag("asked")? }))], None)
            }
            _ => {
                let view = shown::send::View { count: look.count("count")?, follow: look.named("follow")?, upgrading: self.beat.upgrade_auto, walked: self.cards.walked(), revoke: look.named("revoke")? };
                let (lots, next) = facts::lots(sh);
                let rows = vec![
                    ("estimateFailed", opt(sh.failed.get(&crate::task::Kind::Gas), |f| super::answer::fault_here(sh, f))),
                    ("following", b(self.cards.following())),
                    ("gasLimit", opt(sh.stuck.as_ref(), |x| n(x.sent.gas_limit))),
                    ("lots", len(lots)),
                    ("next", text(next)),
                    ("rotation", turning::out(sh, &turning::View { walked: self.cards.walked(), undoing: self.cards.undoing(), asks_new_words: look.flag("newWords")? })),
                    ("sendNow", send_now(sh)),
                    ("stuckTxs", opt(sh.stuck.as_ref(), |x| list(&x.txs, s))),
                ];
                (rows, Some(shown::send::out(sh, &view)))
            }
        };
        rows.extend(view.map(|v| ("shown", v)));
        rows.sort_by_key(|(k, _)| *k);
        Ok(obj(rows))
    }
}

fn held_rows(sh: &Shell) -> Value {
    use zikaron_glue::door::Reply;
    match crate::cli_local::held_rows(sh.held.as_deref().unwrap_or_default(), &sh.held_rejected) {
        Reply::Done { answer } => zikaron::json::parse(answer.as_bytes()).ok().and_then(|v| v.member("held").cloned()).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}
