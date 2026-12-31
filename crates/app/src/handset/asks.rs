use std::sync::mpsc::{Receiver, TryRecvError};

use super::Hand;
use crate::action::{Action, Applied};
use crate::peekx::{Ask, Got};
use crate::shell::Shell;
use crate::task::Kind;

#[derive(Default)]
pub(super) struct Asks {
    clash: String,
    see: Option<String>,
    vetting: Vec<String>,
    issuer: Option<(String, Option<String>)>,
    cleaned: bool,
    revoking: Option<(String, u8)>,
    sides: (String, String),
    side: Option<Receiver<(bool, crate::checkx::Side)>>,
    pub(super) code: Option<Code>,
    kept: Option<(String, usize, super::holds::Kept)>,
    pub(super) past: super::holds::Past,
}

pub(super) struct Code {
    pub(super) read: zikaron_glue::recordcode::Read,
    pub(super) room: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Kit,
    Grant,
    Book,
    Code,
}

impl What {
    pub const ALL: [What; 4] = [What::Kit, What::Grant, What::Book, What::Code];

    pub fn word(self) -> &'static str {
        match self {
            What::Kit => "kit",
            What::Grant => "grant",
            What::Book => "book",
            What::Code => "code",
        }
    }

    fn busy(self, sh: &Shell) -> bool {
        let any = |k: &[Kind]| k.iter().any(|k| sh.tasks.in_flight(*k));
        match self {
            What::Kit | What::Code => any(&[Kind::Verify, Kind::Fingerprint, Kind::Extract]),
            What::Grant => any(&[Kind::Check]),
            What::Book => any(&[Kind::Book, Kind::Diligence]),
        }
    }
}

pub(super) struct KitAsk {
    pub(super) from: String,
    pub(super) to: String,
    pub(super) ids: String,
    pub(super) paths: Vec<String>,
}

impl Asks {
    pub(super) fn revoking(&self) -> Option<(&str, u8)> {
        self.revoking.as_ref().map(|(id, step)| (id.as_str(), *step))
    }

    pub(super) fn revoke_before(&mut self, a: &Action) {
        if let Action::Revoke { grant, .. } = a {
            self.revoking = Some((grant.trim().to_ascii_lowercase(), 0));
        }
    }

    pub(super) fn revoke_told(&mut self, a: &Applied, gate: bool) {
        match a {
            Applied::Started(Kind::Gate) if self.revoking.as_ref().is_some_and(|(_, step)| gate && *step == 0) => {
                if let Some(x) = self.revoking.as_mut() {
                    x.1 = 2;
                }
            }
            Applied::Started(Kind::Gate) => {}
            Applied::Revoked { .. } | Applied::Refused(_) | Applied::Trouble(_) | Applied::LockedUp => self.revoking = None,
            _ if gate => self.revoking = None,
            _ => {}
        }
    }
}

impl Hand {
    fn quietly(&mut self, a: Action) -> Applied {
        crate::action::apply(&mut self.shell, a)
    }

    pub(super) fn wants_clash(&mut self, work: &str, span: &super::deals::Span) {
        if self.shell.grants.is_none() {
            return;
        }
        let key = format!("{}|{}|{}|{}", work.trim(), span.from, span.to, self.shell.grants_gen);
        if key == self.asks.clash {
            return;
        }
        self.asks.clash = key;
        if work.trim().is_empty() || span.bad() {
            self.shell.clash.clear();
            self.shell.clash_unsettled = 0;
        } else {
            let _ = self.quietly(Action::CheckClash { work: work.trim().to_string(), from: span.from.clone(), to: span.to.clone() });
        }
    }

    fn wants_peek(&mut self, ask: Ask) -> bool {
        if self.shell.peek_landed(&ask).is_some() {
            return false;
        }
        if !self.shell.tasks.in_flight(Kind::Peek) {
            let _ = self.quietly(Action::Peek { ask });
        }
        true
    }

    pub(super) fn wants_copies(&mut self) {
        if self.asks.cleaned || self.shell.kits_index.is_none() || self.shell.tasks.in_flight(Kind::CleanList) {
            return;
        }
        self.asks.cleaned = matches!(self.quietly(Action::CleanExports { yes: String::new() }), Applied::Started(_));
    }

    pub(super) fn kits_told(&mut self, a: &Applied) {
        if matches!(a, Applied::KitDropped { .. } | Applied::GrantFileExported { .. } | Applied::Mirrored { .. }) {
            self.asks.cleaned = false;
        }
    }

    pub(super) fn wants_issuer(&mut self) {
        let Some(x) = self.shell.verified.as_ref() else {
            self.asks.issuer = None;
            return;
        };
        if self.asks.issuer.as_ref().is_none_or(|(path, _)| *path != x.path) {
            self.asks.issuer = Some((x.path.clone(), super::checks::issuer_of(x)));
        }
    }

    pub(super) fn issuer_here(&self) -> Option<&str> {
        self.asks.issuer.as_ref().and_then(|(_, a)| a.as_deref())
    }

    pub(super) fn forget_code(&mut self) {
        if self.asks.code.is_some() {
            self.forget_result(What::Code);
        }
    }

    pub(super) fn wants_kit(&mut self, k: &KitAsk) {
        let Some(home) = self.shell.home.as_ref().map(|h| h.root().to_path_buf()) else { return };
        if self.shell.rows.is_none() {
            return;
        }
        if crate::kitx::Pick::parse_ids(&k.from, &k.to, &k.ids).is_ok() {
            self.wants_peek(Ask::Kit { home, pick: crate::peekx::pick_input(&k.from, &k.to, &k.ids), rows: self.shell.rows_gen });
        }
        if k.paths.is_empty() {
            return;
        }
        self.wants_peek(Ask::Names { paths: k.paths.clone() });
        let pending: Vec<String> = k.paths.iter().filter(|p| !self.shell.vetted.contains_key(*p)).cloned().collect();
        if !pending.is_empty() && !self.shell.tasks.in_flight(Kind::Vet) && self.asks.vetting != pending {
            self.asks.vetting = pending.clone();
            let _ = self.quietly(Action::VetAttachments { paths: pending });
        }
    }

    pub(super) fn wants_grant_file(&mut self, path: &str) -> Option<Option<Result<(usize, usize), crate::fault::Fault>>> {
        let ask = Ask::GrantFile { path: path.to_string() };
        self.wants_peek(ask.clone());
        match self.shell.peek_landed(&ask) {
            Some(Got::GrantFile(got)) => Some(got.clone()),
            _ => None,
        }
    }

    pub(super) fn kept_of(&mut self, id: &str) {
        let Some(h) = self.shell.held.as_ref().and_then(|all| all.iter().find(|h| h.id.eq_ignore_ascii_case(id))) else { return };
        let packs = self.shell.held.as_ref().map_or(0, Vec::len);
        if self.asks.kept.as_ref().is_none_or(|(x, n, _)| *x != h.id || *n != packs) {
            self.asks.kept = Some((h.id.clone(), packs, super::holds::read_kept(&self.shell, h)));
        }
    }

    pub(super) fn kept_here(&self, id: &str) -> Option<&super::holds::Kept> {
        self.asks.kept.as_ref().filter(|(x, _, _)| x.eq_ignore_ascii_case(id)).map(|(_, _, k)| k)
    }

    pub(super) fn kept_told(&mut self, a: &Applied) {
        if matches!(a, Applied::Held { .. } | Applied::HeldRenewed { .. } | Applied::HeldPartly { .. }) {
            self.asks.kept = None;
        }
    }

    pub fn compare(&mut self, path: &str) -> Result<(), String> {
        if !path.is_empty() && !self.rooms.brings_in(path) {
            return Err(format!("{} \u{b7} path", super::act::E_NOT_HANDED_IN));
        }
        crate::verifyx::file_turn_next();
        let v = self.shell.verified.as_mut().ok_or("nothing has been checked to compare it with")?;
        v.refile((!path.is_empty()).then(|| crate::verifyx::GivenFile::reading(path)));
        self.asks.see = (!path.is_empty()).then(|| path.to_string());
        self.see_turn();
        Ok(())
    }

    pub(super) fn see_turn(&mut self) {
        if self.shell.tasks.in_flight(Kind::Fingerprint) {
            return;
        }
        if let Some(path) = self.asks.see.take() {
            let _ = self.quietly(Action::SeeFile { path });
        }
    }

    pub(super) fn sides_before(&mut self, a: &Action) {
        if let Action::CheckPayload { file, terms, .. } = a {
            self.asks.sides = (file.clone(), terms.clone());
            self.asks.side = None;
        }
    }

    pub fn compare_side(&mut self, path: &str, terms: bool) -> Result<(), String> {
        if !path.is_empty() && !self.rooms.brings_in(path) {
            return Err(format!("{} \u{b7} path", super::act::E_NOT_HANDED_IN));
        }
        let x = self.shell.checked.as_mut().ok_or("nothing has been checked to compare it with")?;
        let want = x.judged.hops.last().map(|h| if terms { h.terms.clone() } else { h.work.clone() }).unwrap_or_default();
        *(if terms { &mut self.asks.sides.1 } else { &mut self.asks.sides.0 }) = path.to_string();
        *(if terms { &mut x.terms } else { &mut x.file }) = crate::checkx::Side::NotGiven;
        self.asks.side = None;
        self.shell.moved += 1;
        if path.is_empty() {
            return Ok(());
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (path, wake) = (path.to_string(), self.wake.clone());
        crate::task::start_named("compare-side", move || {
            let _ = tx.send((terms, crate::checkx::side(&path, &want)));
            wake();
        })
        .map_err(|e| e.to_string())?;
        self.asks.side = Some(rx);
        Ok(())
    }

    pub(super) fn side_turn(&mut self) {
        let Some(got) = self.asks.side.as_ref().map(Receiver::try_recv) else { return };
        match got {
            Ok((terms, side)) => {
                if let Some(x) = self.shell.checked.as_mut() {
                    *(if terms { &mut x.terms } else { &mut x.file }) = side;
                }
                self.asks.side = None;
                self.shell.moved += 1;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.asks.side = None,
        }
    }

    pub(super) fn sides(&self) -> (&(String, String), bool) {
        (&self.asks.sides, self.asks.side.is_some())
    }

    pub fn leave_result(&mut self, what: &str) -> Result<bool, String> {
        let what = What::ALL.into_iter().find(|w| w.word() == what).ok_or_else(|| format!("not something held: {what}"))?;
        if what.busy(&self.shell) {
            return Ok(false);
        }
        self.forget_result(what);
        Ok(true)
    }

    fn forget_result(&mut self, what: What) {
        let mut came: Vec<String> = Vec::new();
        match what {
            What::Kit | What::Code => {
                let ours = self.asks.code.as_ref().map(|c| c.room.clone());
                let holds_code = self.shell.verified.as_ref().is_some_and(|v| Some(&v.path) == ours.as_ref());
                if let Some(v) = self.shell.verified.as_ref().filter(|_| !holds_code) {
                    self.asks.past.verified(&self.shell, v);
                }
                if what == What::Code || !holds_code {
                    came.extend(self.shell.verified.take().map(|v| v.file.map(|f| f.path).into_iter().chain([v.path]).collect::<Vec<_>>()).unwrap_or_default());
                    self.asks.see = None;
                }
                if what == What::Code {
                    came.extend(self.asks.code.take().map(|c| c.room));
                }
                self.shell.failed.remove(&Kind::Verify);
            }
            What::Grant => {
                if let Some(x) = self.shell.checked.as_ref() {
                    self.asks.past.checked(&self.shell, x);
                }
                self.shell.checked = None;
                self.asks.side = None;
                let (file, terms) = std::mem::take(&mut self.asks.sides);
                came.extend([file, terms]);
                came.extend(self.shell.check_asked.take().map(|a| a.typed));
                self.shell.failed.remove(&Kind::Check);
            }
            What::Book => {
                (self.shell.book, self.shell.diligence, self.shell.others_asked) = (None, None, None);
                self.shell.failed.remove(&Kind::Book);
                self.shell.failed.remove(&Kind::Diligence);
            }
        }
        for path in came {
            let _ = self.rooms.done(&path);
        }
        self.shell.moved += 1;
    }

    pub fn set_notes(&mut self, grant: &str, note: &str, issuer_note: &str) -> Result<(), String> {
        let g = crate::lastread::grant_form(grant);
        let author = self.shell.held.as_ref().and_then(|h| h.iter().find(|h| crate::lastread::grant_form(&h.id) == g)).map(|h| crate::lastread::issuer_form(&h.author)).ok_or_else(|| super::act::not_taken("setNotes"))?;
        let (note, issuer) = (note.trim().to_string(), issuer_note.trim().to_string());
        self.shell
            .commit_settings(|s| {
                s.grant_notes.retain(|(x, _)| !x.eq_ignore_ascii_case(&g));
                s.issuer_notes.retain(|(x, _)| *x != author);
                if !note.is_empty() {
                    s.grant_notes.push((g.clone(), note.clone()));
                }
                if !issuer.is_empty() {
                    s.issuer_notes.push((author.clone(), issuer.clone()));
                }
            })
            .map_err(|f| f.human().to_string())
    }

    pub fn renew(&self, grant: &str) -> Result<zikaron::json::Value, String> {
        super::deals::renewal(&self.shell, grant, || self.rooms.room("pick")).map(|r| r.out)
    }

    pub fn what_is(&self, path: &str) -> &'static str {
        let p = std::path::Path::new(path);
        if !self.rooms.brings_in(path) || !p.is_file() {
            return "other";
        }
        if zikaron_glue::addressed::is_addressed_at(p) {
            return "sealed";
        }
        if !zikaron_glue::container::is_container_at(p) {
            return "other";
        }
        let small = std::fs::metadata(p).is_ok_and(|m| m.len() <= zikaron_glue::container::MAX_TOTAL);
        let grant = small && std::fs::read(p).ok().and_then(|b| zikaron_glue::container::decode(&b).ok()).is_some_and(|pairs| zikaron_glue::grantfile::is_package(&pairs));
        if grant { "grant" } else { "kit" }
    }
}
