use crate::fault::{classify, Fault, Known};
use std::path::{Path, PathBuf};

pub use crate::chainx::kitsindex::{bytes_of, default_link, rel_of, HandLink, Row, RowFacts, DIR, FILE, FORM, OVERRIDES};
use crate::chainx::kitsindex::Unread;

pub const EXPORTS: [Export; 6] = [
    Export { name: "kitsIndex", place: Some(&[DIR, FILE]), room: false },
    Export { name: "kitVerifications", place: Some(&[DIR, crate::verifiedx::DIR]), room: true },
    Export { name: "kit", place: None, room: false },
    Export { name: "mirror", place: None, room: false },
    Export { name: "machineBackup", place: None, room: false },
    Export { name: "grantFile", place: None, room: false },
];

#[derive(Clone, Copy, Debug)]
pub struct Export {
    pub name: &'static str,
    pub place: Option<&'static [&'static str]>,
    pub room: bool,
}

pub use zikaron_glue::anchoredon::{note_with, split_note, AnchoredOn};

fn unread(u: Unread, at: &Path, shape: Known) -> Fault {
    match u {
        Unread::Shape => Fault::known(shape, at.display().to_string()),
        Unread::Json(t) => Fault::known(shape, format!("{}: {t}", at.display())),
        Unread::KitFile => Fault::known(Known::KitFileBad, at.display().to_string()),
        Unread::Io(e, p) => classify(&e, &p),
    }
}

pub fn facts_of(kit: &Path) -> Result<RowFacts, Fault> {
    crate::chainx::kitsindex::facts_of(kit).map_err(|u| unread(u, &kit.join(zikaron_glue::names::MANIFEST), Known::NotAdoptable))
}

pub fn path_in(machine: &Path) -> PathBuf {
    machine.join(DIR).join(FILE)
}

pub fn read(machine: &Path) -> Result<Option<Vec<Row>>, Fault> {
    let p = path_in(machine);
    let bytes = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(classify(&e, &p.display().to_string())),
    };
    crate::chainx::kitsindex::rows_of(&bytes).map(Some).map_err(|u| unread(u, &p, Known::SettingsShape))
}

pub fn write(machine: &Path, rows: &[Row]) -> Result<(), Fault> {
    crate::home::put_at(&machine.join(DIR), FILE, &bytes_of(rows))
}

pub fn ensure(machine: &Path) -> Result<bool, Fault> {
    if path_in(machine).exists() {
        return Ok(false);
    }
    write(machine, &[])?;
    Ok(true)
}

pub fn overrides(machine: &Path) -> Result<Vec<HandLink>, Fault> {
    let p = machine.join(DIR).join(OVERRIDES);
    let Some(bytes) = crate::local::read(&p, crate::local::Doc::KitLinks)? else { return Ok(Vec::new()) };
    crate::chainx::kitsindex::overrides_of(&bytes).map_err(|u| unread(u, &p, Known::SettingsShape))
}

fn write_overrides(machine: &Path, o: &[HandLink]) -> Result<(), Fault> {
    crate::local::put(&machine.join(DIR), OVERRIDES, crate::local::Doc::KitLinks, &crate::chainx::kitsindex::overrides_bytes(o))
}

fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).map(crate::home::plain_path).unwrap_or_else(|_| p.to_path_buf())
}

fn default_for(publish: Option<&str>, kits_room: &Path, kit: &Path) -> Option<String> {
    crate::chainx::kitsindex::default_for(publish, kits_room, kit)
}

pub fn manifest_facts(kit: &Path) -> Result<(Vec<String>, String), Fault> {
    manifest_row_facts(kit).map(|(c, n, _)| (c, n))
}

pub fn manifest_row_facts(kit: &Path) -> Result<(Vec<String>, String, Option<AnchoredOn>), Fault> {
    crate::chainx::kitsindex::manifest_row_facts(kit).map_err(|u| unread(u, &kit.join(zikaron_glue::names::MANIFEST), Known::NotAdoptable))
}

fn manifest_of(kit: &Path) -> Result<Vec<u8>, Fault> {
    crate::chainx::kitsindex::manifest_of(kit).map_err(|u| unread(u, kit, Known::NotAdoptable))
}

pub fn add(machine: &Path, home: &crate::home::Home, kit: &Path, id: &str, created: u64, publish: Option<&str>, facts: RowFacts) -> Result<Row, Fault> {
    let root = crate::ledgerx::root_of(home)?;
    let mut rows = read(machine)?.unwrap_or_default();
    let o = overrides(machine)?;
    let (row, links) = crate::chainx::kitsindex::add(&mut rows, crate::chainx::kitsindex::Kit { path: kit, id, created, root, facts }, &o, publish, &home.dir(crate::home::Slot::Kits));
    if let Some(l) = links {
        write_overrides(machine, &l)?;
    }
    write(machine, &rows)?;
    Ok(row)
}

fn row_here(rows: &[Row], path: &str, root: &str) -> Result<usize, Fault> {
    rows.iter().position(|r| r.path == path && r.root.eq_ignore_ascii_case(root)).ok_or_else(|| Fault::known(Known::NotInList, path.to_string()))
}

pub fn set_link(machine: &Path, path: &str, link: &str, root: &str, kits_room: &Path, publish: Option<&str>) -> Result<Option<String>, Fault> {
    let mut rows = read(machine)?.unwrap_or_default();
    let at = row_here(&rows, path, root)?;
    let mut o = overrides(machine)?;
    o.retain(|h| h.path != path);
    let t = link.trim();
    let now = if t.is_empty() {
        default_for(publish, kits_room, Path::new(&rows[at].path))
    } else {
        let u = crate::fetchx::base_of(t)?.as_str().to_string();
        o.push(HandLink { path: path.to_string(), link: u.clone(), id: Some(rows[at].id.clone()) });
        Some(u)
    };
    rows[at].link = now.clone();
    write_overrides(machine, &o)?;
    write(machine, &rows)?;
    Ok(now)
}

pub fn relink(machine: &Path, root: &str, kits_room: &Path, publish: Option<&str>) -> Result<usize, Fault> {
    let Some(mut rows) = read(machine)? else { return Ok(0) };
    let o = overrides(machine)?;
    let mut n = 0;
    for r in rows.iter_mut() {
        if o.iter().any(|h| h.stands_for(r)) || !r.root.eq_ignore_ascii_case(root) {
            continue;
        }
        let l = default_for(publish, kits_room, Path::new(&r.path));
        if l != r.link {
            r.link = l;
            n += 1;
        }
    }
    if n > 0 {
        write(machine, &rows)?;
    }
    Ok(n)
}

pub fn drop_copy(machine: &Path, path: &str, root: &str) -> Result<(Row, bool, Vec<(String, String)>), Fault> {
    let mut rows = read(machine)?.unwrap_or_default();
    let links = overrides(machine)?;
    let at = row_here(&rows, path, root)?;
    let row = rows[at].clone();
    let dir = PathBuf::from(&row.path);
    let same = match (&row.one_time, crate::addressedx::one_time_of(&dir)) {
        (Some(k), Some(head)) => zikaron::hexfmt::encode(&head).eq_ignore_ascii_case(k),
        (Some(_), None) => false,
        (None, _) => manifest_of(&dir).ok().map(|b| zikaron::hexfmt::encode(&zikaron::entry::entry_id(&b)).eq_ignore_ascii_case(&row.id)).unwrap_or(false),
    };
    let kept = match (same, std::fs::symlink_metadata(&dir).is_ok()) {
        (true, _) => None,
        (false, false) => Some(zikaron_seal::exports::Why::Missing),
        (false, true) => Some(zikaron_seal::exports::Why::Changed),
    };
    if same && dir.is_file() {
        std::fs::remove_file(&dir).map_err(|e| classify(&e, &row.path))?;
    } else if same {
        std::fs::remove_dir_all(&dir).map_err(|e| classify(&e, &row.path))?;
    }
    let left = zikaron_seal::exports::remove(zikaron_seal::exports::beside(&dir, kept));
    rows.remove(at);
    forget_links(machine, &links, std::slice::from_ref(&row.path))?;
    write(machine, &rows)?;
    Ok((row, same, left.keep.into_iter().map(|(item, why)| (item.path, why.word().to_string())).collect()))
}

pub fn forget_links(machine: &Path, links: &[HandLink], paths: &[String]) -> Result<(), Fault> {
    match crate::chainx::kitsindex::overrides_without(links, paths) {
        Some(left) => write_overrides(machine, &left),
        None => Ok(()),
    }
}

pub fn rebase(machine: &Path, from: &Path, to: &Path) -> Result<usize, Fault> {
    let Some(mut rows) = read(machine)? else { return Ok(0) };
    let (from_c, to) = (canon(from), canon(to));
    let mut n = 0;
    let mut moved: Vec<(String, String)> = Vec::new();
    for r in rows.iter_mut() {
        let p = Path::new(&r.path);
        if let Ok(rest) = p.strip_prefix(&from_c).or_else(|_| p.strip_prefix(from)) {
            let new = to.join(rest).display().to_string();
            moved.push((r.path.clone(), new.clone()));
            r.path = new;
            n += 1;
        }
    }
    if n > 0 {
        let mut o = overrides(machine)?;
        let mut touched = false;
        for h in o.iter_mut() {
            if let Some((_, new)) = moved.iter().find(|(old, _)| *old == h.path) {
                h.path = new.clone();
                touched = true;
            }
        }
        if touched {
            write_overrides(machine, &o)?;
        }
        write(machine, &rows)?;
    }
    Ok(n)
}
