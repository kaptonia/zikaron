use std::path::{Path, PathBuf};

use zikaron::json::Value;

use super::{deals, facts};
use crate::kitsindex::Row as Copy;
use crate::lang::{fill1, fill2, t, Key};
use crate::shell::Shell;
use crate::shown::{self, b, len, list, obj, opt, s, text};
use crate::task::{Done, Kind};
use zikaron_seal::exports::Why;

pub const AT_ONCE: u64 = 256 << 20;

fn size_at(p: &Path) -> u64 {
    let Ok(m) = std::fs::symlink_metadata(p) else { return 0 };
    if !m.is_dir() {
        return m.len();
    }
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| size_at(&e.path())).sum()
}

fn count_in(manifest: &[u8], field: zikaron_glue::names::Field) -> Option<usize> {
    zikaron::json::parse(manifest).ok()?.member(field.as_str())?.as_arr().map(Vec::len)
}

fn state_of(sh: &Shell, r: &Copy) -> &'static str {
    if std::fs::symlink_metadata(&r.path).is_err() {
        return "gone";
    }
    let changed = sh.cleaned.as_ref().is_some_and(|(p, _)| p.keep.iter().any(|(i, why)| i.path == r.path && matches!(why, Why::Changed)));
    if changed { "changed" } else { "here" }
}

fn copy_out(sh: &Shell, r: &Copy) -> Value {
    use zikaron_glue::names::Field;
    let at = Path::new(&r.path);
    let state = state_of(sh, r);
    let here = state != "gone";
    let sealed = r.one_time.is_some();
    let manifest = if here && !sealed { crate::chainx::kitsindex::manifest_of(at).ok() } else { None };
    let entries = manifest.as_deref().and_then(|m| count_in(m, Field::Entries));
    let files = manifest.as_deref().and_then(|m| count_in(m, Field::Contents)).unwrap_or(r.contents.len());
    let folder = here && at.is_dir();
    let kits = sh.home.as_ref().map(|h| h.dir(crate::home::Slot::Kits));
    let set = kits.and_then(|room| crate::chainx::kitsindex::default_for(sh.settings.publish.as_deref(), &room, at)).filter(|_| here);
    obj(vec![
        ("id", s(&r.id)),
        ("path", s(&r.path)),
        ("name", s(shown::width::file_name(&r.path))),
        ("day", s(crate::when::day(r.created))),
        ("state", s(state)),
        ("folder", b(folder)),
        ("sealed", b(sealed)),
        ("entries", opt(entries, len)),
        ("files", len(files)),
        ("size", s(if here { shown::words::size_say(size_at(at)) } else { String::new() })),
        ("note", text(Some(r.note_md.trim()).filter(|n| !n.is_empty()))),
        ("typed", text(r.link.as_ref().filter(|l| Some(*l) != set.as_ref()))),
        ("link", text(r.link.clone().or_else(|| set.clone()))),
        ("byDefault", b(folder && set.is_some())),
    ])
}

fn clean_out(sh: &Shell) -> Value {
    let Some((p, done)) = sh.cleaned.as_ref() else { return Value::Null };
    let kind = |i: &zikaron_seal::exports::Item| {
        use zikaron_seal::exports::Kind as K;
        let said = t(match i.kind {
            K::Kit => Key::PageKit,
            K::GrantPackage => Key::KindGrantPackage,
            K::Mirror => Key::PageMirror,
            K::Proofs => Key::CleanProofs,
        });
        if i.link.is_some() { format!("{said} \u{b7} {}", t(Key::CleanPublished)) } else { said.to_string() }
    };
    let why = |w: &Why| {
        t(match w {
            Why::Changed => Key::CleanChanged,
            Why::Missing => Key::CleanMissing,
            Why::Unremoved(_) => Key::CleanUnremoved,
            Why::Foreign => Key::CleanForeign,
        })
    };
    obj(vec![
        ("done", b(*done)),
        ("remove", list(&p.remove, |i| obj(vec![("name", s(shown::width::file_name(&i.path))), ("said", s(kind(i)))]))),
        ("keep", list(&p.keep, |(i, w)| obj(vec![("name", s(shown::width::file_name(&i.path))), ("said", s(why(w))), ("bad", b(matches!(w, Why::Unremoved(_))))]))),
    ])
}

pub fn published_out(sh: &Shell) -> Value {
    let Some((local, p)) = sh.published.as_ref() else { return Value::Null };
    let whole = p.complete();
    obj(vec![
        ("local", s(local)),
        ("ok", b(whole)),
        ("said", s(if whole { fill1(Key::PublishOkSay, &p.total.to_string()) } else { fill2(Key::PublishPartialSay, &p.missing.len().to_string(), &p.differ.len().to_string()) })),
        ("missing", list(&p.missing, s)),
        ("differ", list(&p.differ, s)),
    ])
}

pub struct View<'a> {
    pub picked: &'a [String],
    pub ids: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub folder: bool,
    pub addressed: bool,
    pub recipient: &'a str,
    pub recipient_key: &'a str,
    pub vetting: bool,
    pub read: bool,
}

fn landing(sh: &Shell, v: &View<'_>) -> Option<PathBuf> {
    let room = sh.home.as_ref()?.dir(crate::home::Slot::Kits);
    let rows = sh.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
    let pick = crate::kitx::Pick::parse_ids(v.from, v.to, v.ids).ok()?;
    let stem = if v.addressed { zikaron_glue::addressed::DEFAULT_STEM.to_string() } else { crate::kitx::landing_stem(rows, &pick) };
    let kind = if v.folder && !v.addressed { crate::home::Kind::Bundle { stem } } else { crate::home::Kind::File { stem, ext: zikaron_glue::container::EXT_KIT.to_string() } };
    let chosen = crate::home::choose(&kind, &room).at;
    Some(if chosen == room { room.join("kit") } else { chosen })
}

pub fn out(sh: &Shell, v: &View<'_>) -> Value {
    let rows = sh.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
    let reading = crate::retractx::read(rows);
    let kept = facts::kept();
    let mut held = 0u64;
    let mine: Vec<Value> = rows
        .iter()
        .filter(|r| r.kind == zikaron_glue::book::Kind::History && v.picked.iter().any(|i| i.eq_ignore_ascii_case(&r.id)))
        .map(|r| {
            let row = r.work.as_deref().and_then(|w| kept.row(w));
            let gone = reading.is_deleted(&r.id);
            let size = row.as_ref().map(|o| o.size).unwrap_or(0);
            let here = !gone && row.as_ref().is_some_and(crate::originals::here);
            if here {
                held += size;
            }
            obj(vec![("id", s(&r.id)), ("name", s(shown::words::human_summary(r, None))), ("gone", b(gone)), ("here", b(here)), ("large", b(here && held > AT_ONCE)), ("bytes", shown::n(size)), ("why", text(if gone { Some(t(Key::KitWithdrawnRow)) } else { (!here).then(|| t(Key::KitOriginalGone)) })), ("original", facts::original_of(&kept, r))])
        })
        .collect();
    let to = shown::kit::recipient(v.addressed, v.recipient, v.recipient_key);
    let out = landing(sh, v);
    let made = match sh.kit.as_ref() {
        Some(Done::Kit { path, entries, files, left_out, unreadable, bare, kit_id, .. }) => obj(vec![
            ("path", s(path)),
            ("id", s(kit_id)),
            ("name", s(shown::width::file_name(path))),
            ("size", s(shown::words::size_say(size_at(Path::new(path))))),
            ("said", s(fill2(Key::KitMadeBanner, &entries.to_string(), &files.to_string()))),
            (
                "left",
                Value::Arr(
                    left_out
                        .iter()
                        .map(|p| (p, t(Key::KitNotAnOriginalRow).to_string()))
                        .chain(unreadable.iter().map(|(p, f)| (p, f.human().to_string())))
                        .map(|(p, why)| (shown::width::file_name(p), why))
                        .chain(bare.iter().map(|x| (shown::seen(sh).record_say(&x.id), t(Key::KitBareWhy).to_string())))
                        .map(|(name, why)| obj(vec![("name", s(name)), ("why", s(why))]))
                        .collect(),
                ),
            ),
        ]),
        _ => Value::Null,
    };
    obj(vec![
        ("loading", b(sh.rows.is_none() || !v.read)),
        ("ids", list(v.picked, s)),
        ("all", len(rows.len())),
        ("originals", Value::Arr(mine)),
        ("vetting", b(v.vetting)),
        ("old", b(rows.iter().any(|r| r.law == zikaron_glue::book::Law::One))),
        ("toWhy", text(to.to_bad.then(|| t(Key::KitToWhyAddress)))),
        ("keyWhy", text(to.key_bad.then(|| t(Key::KitToWhyKey)))),
        ("label", text(Some(v.recipient.trim()).filter(|a| !a.is_empty()).and_then(|a| deals::name_of(sh, a)))),
        ("file", text(out.as_ref().map(|p| shown::width::file_name(&p.display().to_string())))),
        ("out", text(out.map(|p| p.display().to_string()))),
        ("made", made),
        ("failed", opt(sh.failed.get(&Kind::Kit), |f| super::answer::fault_here(sh, f))),
        ("stage", facts::stage_out(sh, Kind::Kit)),
        ("copies", list(sh.kits_here().unwrap_or_default().iter().rev(), |r| copy_out(sh, r))),
        ("copiesRead", b(sh.kits_index.is_some())),
        ("clean", clean_out(sh)),
        ("cleaning", b(sh.tasks.in_flight(Kind::Clean) || sh.tasks.in_flight(Kind::CleanList))),
        ("publish", text(sh.settings.publish.as_ref())),
        ("published", published_out(sh)),
        ("checking", b(sh.tasks.in_flight(Kind::Publish))),
        ("publishFailed", opt(sh.failed.get(&Kind::Publish), |f| super::answer::fault_here(sh, f))),
    ])
}
