use super::words::hhmm_of;
use super::{b, list, obj, opt, s, text, width, Seen};
use crate::kitx::{Listed, Originals};
use crate::lang::{fill1, fill2, fill3, t, Key};
use crate::ledgerx::Row;
use std::collections::{BTreeMap, BTreeSet};
use zikaron::json::Value;

pub type Named = Result<Option<(String, bool)>, String>;

pub struct Chosen {
    pub range: String,
    pub unread: Vec<String>,
    pub unanchored: Option<String>,
    pub sendable: Vec<(String, bool)>,
}

pub struct Recipient {
    pub ok: bool,
    pub why: &'static str,
    pub to_bad: bool,
    pub key_bad: bool,
}

pub fn attaching(originals: Option<&Result<Vec<Listed>, String>>, off: &BTreeSet<String>, typed: &str) -> Vec<String> {
    let mut attach: Vec<String> = match originals {
        Some(Ok(list)) => list.iter().filter(|o| o.present && !off.contains(&o.path)).map(|o| o.path.clone()).collect(),
        _ => Vec::new(),
    };
    for x in typed.lines().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()) {
        if !attach.contains(&x) {
            attach.push(x);
        }
    }
    attach
}

pub fn removed(originals: Option<&Result<Vec<Listed>, String>>, off: &BTreeSet<String>) -> Vec<String> {
    match originals {
        Some(Ok(list)) => list.iter().filter(|o| off.contains(&o.path)).map(|o| o.id.clone()).collect(),
        _ => Vec::new(),
    }
}

pub fn range_said(ids: &str, from: &str, to: &str, n: usize) -> String {
    match (ids.trim(), from.trim(), to.trim()) {
        ("", "", "") => fill1(Key::KitEntriesAll, &n.to_string()),
        ("", a, b) => fill3(Key::KitEntriesRange, a, b, &n.to_string()),
        _ => fill1(Key::KitPickCount, &n.to_string()),
    }
}

pub fn names_said(read: Vec<(String, Result<Vec<(String, Option<String>)>, crate::fault::Fault>)>) -> Vec<(String, Named)> {
    read.into_iter()
        .map(|(x, got)| match got {
            Ok(v) if v.iter().any(|(_, n)| n.is_none()) => (x, Ok(None)),
            Ok(v) => {
                let folder = v.is_empty() || v.iter().any(|(o, _)| o.contains('/'));
                let renamed = v.iter().any(|(o, n)| n.as_deref() != Some(o.as_str()));
                let base = width::file_name(&x);
                let said = if folder { format!("{}/ \u{b7} {}", crate::kitx::kit_segment(&base).unwrap_or(base.clone()), v.len()) } else { v.first().and_then(|(_, n)| n.clone()).unwrap_or_default() };
                (x, Ok(Some((said, renamed))))
            }
            Err(f) => (x, Err(f.human().to_string())),
        })
        .collect()
}

pub fn recipient(addressed: bool, to: &str, key: &str) -> Recipient {
    let (to, key) = (to.trim(), key.trim());
    let to_bad = crate::addressedx::not_address(to, crate::addressedx::Takes::Address);
    let key_bad = !key.is_empty() && crate::addressedx::key_of(key).is_none();
    let ok = !addressed || (to.is_empty() != key.is_empty() && !to_bad && !key_bad);
    let why = if ok {
        ""
    } else if to_bad {
        t(Key::KitToWhyAddress)
    } else if key_bad {
        t(Key::KitToWhyKey)
    } else {
        t(Key::KitToWhy)
    };
    Recipient { ok, why, to_bad, key_bad }
}

impl Seen<'_> {
    pub fn landing_names(&self, attach: Vec<String>, with_grants: bool) -> BTreeMap<String, String> {
        let wanted: Vec<(String, Result<Vec<String>, String>)> = attach
            .iter()
            .map(|p| {
                let read = match self.shell.vetted.get(p) {
                    Some(Ok(d)) => Ok(d.clone()),
                    _ => Err(p.clone()),
                };
                (width::file_name(p), read)
            })
            .collect();
        attach.into_iter().zip(crate::kitx::landing_names(&wanted, with_grants, &[])).map(|(p, (n, _))| (p, n)).collect()
    }

    pub fn kit_chosen(&self, picked: &[&Row], range: String) -> Chosen {
        let unread = match self.shell.audit.as_ref() {
            Some(a) => crate::kitx::unread_chains(&self.shell.basis_chains().iter().map(|(c, _, _)| *c).collect::<Vec<_>>(), &a.report),
            None => Vec::new(),
        };
        let (unanchored, sendable, on_unread) = crate::kitx::unanchored_where(picked, &unread);
        Chosen {
            range,
            unread: unread
                .iter()
                .filter(|c| on_unread.iter().any(|(_, x)| x == *c))
                .map(|chain| fill2(Key::KitOnUnread, &on_unread.iter().filter(|(_, x)| x == chain).count().to_string(), &self.chain_label(*chain)))
                .collect(),
            unanchored: (!unanchored.is_empty()).then(|| fill1(Key::KitUnanchored, &unanchored.len().to_string())),
            sendable,
        }
    }

    pub fn bare_said(&self, bare: &[zikaron_glue::pack::Bare]) -> Option<String> {
        const NAMED: usize = 3;
        let mut names: Vec<String> = bare.iter().take(NAMED).map(|b| self.record_say(&b.id)).collect();
        if bare.len() > NAMED {
            names.push(format!("+{}", bare.len() - NAMED));
        }
        (!names.is_empty()).then(|| fill1(Key::KitBareRow, &names.join(t(Key::ListJoin))))
    }

    pub fn original_said(&self, one: &Listed, admit: Option<&Originals>) -> &'static str {
        let changed = matches!((self.shell.vetted.get(&one.path), admit), (Some(Ok(d)), Some(a)) if !a.admits_any_hex(d));
        if !one.present {
            t(Key::KitOriginalGone)
        } else if changed {
            t(Key::KitNotAnOriginalRow)
        } else {
            ""
        }
    }

    pub fn attached_said(&self, path: &str, named: &Named, admit: Option<&Originals>, landing: &BTreeMap<String, String>) -> (String, bool) {
        let said = match (self.shell.vetted.get(path), named) {
            (None, _) => t(Key::KitVetting).to_string(),
            (Some(Err(e)), _) => e.human().to_string(),
            (Some(Ok(d)), _) if admit.map(|a| !a.admits_any_hex(d)).unwrap_or(false) => t(Key::KitNotAnOriginalRow).to_string(),
            (Some(Ok(_)), Ok(Some((n, _)))) => {
                let shown = match landing.get(path).filter(|l| **l != width::file_name(path)).and_then(|l| crate::kitx::kit_segment(l)) {
                    Some(seg) => match n.split_once("/ \u{b7} ") {
                        Some((_, count)) => format!("{seg}/ \u{b7} {count}"),
                        None => seg,
                    },
                    None => n.clone(),
                };
                fill1(Key::KitExportAs, &shown)
            }
            (Some(Ok(_)), Ok(None)) => return (t(Key::KitNameRefused).to_string(), true),
            (Some(Ok(_)), Err(e)) => e.clone(),
        };
        (said, false)
    }

    pub fn kits_none(&self) -> &'static str {
        if self.shell.kits_index.is_none() || self.shell.kits_root.is_none() { t(Key::WbNotRead) } else { t(Key::KitsNone) }
    }
}

pub struct View<'a> {
    pub ids: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub picked: &'a [String],
    pub trouble: Option<&'a str>,
    pub originals: Option<&'a Result<Vec<Listed>, String>>,
    pub admit: Option<&'a Originals>,
    pub withdrawn: &'a [String],
    pub off: &'a BTreeSet<String>,
    pub attach: &'a str,
    pub names: &'a [(String, Named)],
    pub addressed: bool,
    pub recipient: &'a str,
    pub recipient_key: &'a str,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let rows = shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
    let picked: Vec<&Row> = rows.iter().filter(|r| v.picked.iter().any(|i| i.eq_ignore_ascii_case(&r.id))).collect();
    let chosen = seen.kit_chosen(&picked, range_said(v.ids, v.from, v.to, picked.len()));
    let landing = seen.landing_names(attaching(v.originals, v.off, v.attach), picked.iter().any(|r| r.kind == zikaron_glue::book::Kind::Grant));
    let to = recipient(v.addressed, v.recipient, v.recipient_key);
    let attached: Vec<(String, (String, bool))> = v.names.iter().map(|(p, named)| (p.clone(), seen.attached_said(p, named, v.admit, &landing))).collect();
    let (originals, trouble) = match v.originals {
        Some(Ok(l)) => (l.as_slice(), v.trouble),
        Some(Err(e)) => (&[][..], Some(e.as_str())),
        None => (&[][..], v.trouble),
    };
    let made = match shell.kit.as_ref() {
        Some(crate::task::Done::Kit { path, entries, files, .. }) => obj(vec![("path", s(path)), ("said", s(fill2(Key::KitMadeBanner, &entries.to_string(), &files.to_string())))]),
        _ => Value::Null,
    };
    obj(vec![
        ("read", b(shell.rows.is_some())),
        ("picked", super::len(picked.len())),
        ("range", s(&chosen.range)),
        ("trouble", text(trouble)),
        ("unread", list(&chosen.unread, s)),
        ("unanchored", text(chosen.unanchored.as_ref())),
        ("canSend", b(!chosen.sendable.is_empty())),
        (
            "originals",
            list(originals.iter(), |o| {
                obj(vec![
                    ("path", s(&o.path)),
                    ("name", s(landing.get(&o.path).unwrap_or(&o.name))),
                    ("no", s(format!("#{}", o.seq))),
                    ("said", s(seen.original_said(o, v.admit))),
                    ("off", b(v.off.contains(&o.path))),
                ])
            }),
        ),
        ("withdrawn", list(v.withdrawn, s)),
        ("attached", list(&attached, |(p, (said, blocked))| obj(vec![("path", s(p)), ("name", s(width::file_name(p))), ("said", s(said)), ("blocked", b(*blocked))]))),
        ("recipientOk", b(to.ok)),
        ("recipientWhy", s(to.why)),
        ("ready", b(!picked.is_empty() && to.ok && !attached.iter().any(|(_, (_, blocked))| *blocked))),
        ("making", b(shell.tasks.in_flight(crate::task::Kind::Kit))),
        ("made", opt(Some(made), |v| v)),
        ("failed", opt(shell.failed.get(&crate::task::Kind::Kit).map(super::words::fault_out), |v| v)),
        (
            "copies",
            list(shell.kits_here().unwrap_or_default().iter().rev(), |r| {
                obj(vec![("path", s(&r.path)), ("name", s(width::file_name(&r.path))), ("id", s(&r.id)), ("day", s(crate::when::day(r.created))), ("at", s(hhmm_of(r.created))), ("link", text(r.link.as_ref()))])
            }),
        ),
        ("copiesNone", s(seen.kits_none())),
    ])
}
