use std::path::{Path, PathBuf};
use zikaron::json::{self, Value};
use zikaron_glue::anchoredon::AnchoredOn;
use zikaron_glue::names::Field;

pub const FORM: &str = "zikaron.kits-index/1";
pub const DIR: &str = zikaron_seal::exports::DIR;
pub const FILE: &str = zikaron_seal::exports::INDEX;
pub use zikaron_vault::rooms::LINKS_FILE as OVERRIDES;
const ONE_TIME: &str = "oneTimeKey";

fn contents_key() -> &'static str {
    Field::Contents.as_str()
}
fn note_key() -> &'static str {
    Field::NoteMd.as_str()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub created: u64,
    pub root: String,
    pub path: String,
    pub contents: Vec<String>,
    pub note_md: String,
    pub link: Option<String>,
    pub anchored_on: Option<AnchoredOn>,
    pub one_time: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowFacts {
    pub contents: Vec<String>,
    pub note_md: String,
    pub anchored_on: Option<AnchoredOn>,
    pub one_time: Option<String>,
}

#[derive(Debug)]
pub enum Unread {
    Shape,
    Json(String),
    KitFile,
    Io(std::io::Error, String),
}

fn anchored_value(a: &AnchoredOn) -> Value {
    Value::Obj(vec![
        ("chainId".to_string(), Value::Int(a.chain_id)),
        ("fromBlock".to_string(), Value::Int(a.from_block)),
        ("registry".to_string(), Value::Str(a.registry.clone())),
    ])
}

fn anchored_of(v: &Value) -> Option<AnchoredOn> {
    let int = |k: &str| match member(v, k) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    };
    let a = AnchoredOn { chain_id: int("chainId")?, from_block: int("fromBlock")?, registry: str_of(v, "registry")? };
    (AnchoredOn::of_line(&a.line()).as_ref() == Some(&a)).then_some(a)
}

fn str_of(v: &Value, k: &str) -> Option<String> {
    match v {
        Value::Obj(m) => m.iter().find(|(x, _)| x == k).and_then(|(_, v)| match v {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        }),
        _ => None,
    }
}

fn member<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Obj(m) => m.iter().find(|(x, _)| x == k).map(|(_, v)| v),
        _ => None,
    }
}

fn row_value(r: &Row) -> Value {
    let mut m = Vec::new();
    if let Some(a) = &r.anchored_on {
        m.push(("anchoredOn".to_string(), anchored_value(a)));
    }
    m.extend([
        (contents_key().to_string(), Value::Arr(r.contents.iter().map(|c| Value::Str(c.clone())).collect())),
        ("created".to_string(), Value::Int(r.created)),
        ("id".to_string(), Value::Str(r.id.clone())),
    ]);
    if let Some(l) = &r.link {
        m.push(("link".to_string(), Value::Str(l.clone())));
    }
    m.push((note_key().to_string(), Value::Str(r.note_md.clone())));
    if let Some(k) = &r.one_time {
        m.push((ONE_TIME.to_string(), Value::Str(k.clone())));
    }
    m.push(("path".to_string(), Value::Str(r.path.clone())));
    m.push(("root".to_string(), Value::Str(r.root.clone())));
    Value::Obj(m)
}

pub fn bytes_of(rows: &[Row]) -> Vec<u8> {
    json::canon_bytes(&Value::Obj(vec![
        ("form".to_string(), Value::Str(FORM.to_string())),
        ("kits".to_string(), Value::Arr(rows.iter().map(row_value).collect())),
    ]))
}

pub fn rows_of(bytes: &[u8]) -> Result<Vec<Row>, Unread> {
    let v = json::parse(bytes).map_err(|t| Unread::Json(format!("{t:?}")))?;
    if str_of(&v, "form").as_deref() != Some(FORM) {
        return Err(Unread::Shape);
    }
    let Some(Value::Arr(kits)) = member(&v, "kits") else { return Err(Unread::Shape) };
    let mut out = Vec::new();
    for k in kits {
        let created = match member(k, "created") {
            Some(Value::Int(n)) => *n,
            _ => return Err(Unread::Shape),
        };
        let contents = match member(k, contents_key()) {
            Some(Value::Arr(a)) => a.iter().map(|x| if let Value::Str(s) = x { Some(s.clone()) } else { None }).collect::<Option<Vec<_>>>().ok_or(Unread::Shape)?,
            _ => return Err(Unread::Shape),
        };
        let (Some(id), Some(root), Some(path), Some(note_md)) = (str_of(k, "id"), str_of(k, "root"), str_of(k, "path"), str_of(k, note_key())) else {
            return Err(Unread::Shape);
        };
        let anchored_on = match member(k, "anchoredOn") {
            None => None,
            Some(a) => Some(anchored_of(a).ok_or(Unread::Shape)?),
        };
        out.push(Row { id, created, root, path, contents, note_md, link: str_of(k, "link"), anchored_on, one_time: str_of(k, ONE_TIME) });
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandLink {
    pub path: String,
    pub link: String,
    pub id: Option<String>,
}

impl HandLink {
    pub fn stands_for(&self, row: &Row) -> bool {
        self.path == row.path && self.id.as_deref().is_none_or(|id| id.eq_ignore_ascii_case(&row.id))
    }
}

fn id_of_key(k: &str) -> Option<(&str, &str)> {
    k.split_once(' ').filter(|(id, _)| id.starts_with("0x") && zikaron::hexfmt::decode(id).is_some())
}

pub fn overrides_of(bytes: &[u8]) -> Result<Vec<HandLink>, Unread> {
    let Value::Obj(m) = json::parse(bytes).map_err(|t| Unread::Json(format!("{t:?}")))? else { return Err(Unread::Shape) };
    let all = m.into_iter().map(|(k, v)| if let Value::Str(s) = v { Some((k, s)) } else { None }).collect::<Option<Vec<_>>>().ok_or(Unread::Shape)?;
    let id_for = |path: &str, link: &str| all.iter().filter(|(_, l)| l == link).find_map(|(k, _)| id_of_key(k).filter(|(_, p)| *p == path).map(|(id, _)| id.to_string()));
    Ok(all.iter().filter(|(k, _)| id_of_key(k).is_none()).map(|(path, link)| HandLink { path: path.clone(), link: link.clone(), id: id_for(path, link) }).collect())
}

pub fn overrides_bytes(o: &[HandLink]) -> Vec<u8> {
    let named = o.iter().filter_map(|h| h.id.as_ref().map(|id| (format!("{id} {}", h.path), Value::Str(h.link.clone()))));
    json::canon_bytes(&Value::Obj(o.iter().map(|h| (h.path.clone(), Value::Str(h.link.clone()))).chain(named).collect()))
}

pub fn overrides_without(o: &[HandLink], gone: &[String]) -> Option<Vec<HandLink>> {
    let left: Vec<HandLink> = o.iter().filter(|h| !gone.contains(&h.path)).cloned().collect();
    (left.len() < o.len()).then_some(left)
}

fn settled_for(o: &[HandLink], path: &str, id: &str, listed: Option<&str>) -> (Option<String>, Option<Vec<HandLink>>) {
    let Some(at) = o.iter().position(|h| h.path == path) else { return (None, None) };
    let mut next = o.to_vec();
    if !o[at].id.as_deref().or(listed).is_some_and(|x| x.eq_ignore_ascii_case(id)) {
        next.remove(at);
        return (None, Some(next));
    }
    let named = o[at].id.is_some();
    next[at].id = Some(id.to_string());
    (Some(o[at].link.clone()), (!named).then_some(next))
}

fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).map(zikaron_os::plain_path).unwrap_or_else(|_| p.to_path_buf())
}

pub fn rel_of(kits_room: &Path, kit: &Path) -> String {
    let (room, kit) = (canon(kits_room), canon(kit));
    match kit.strip_prefix(&room) {
        Ok(r) if !r.as_os_str().is_empty() => r.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/"),
        _ => kit.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
    }
}

pub fn base_url(typed: &str) -> Option<String> {
    let h = crate::node::Https::new(typed.trim())?;
    let normal = h.address();
    let t = normal.as_str();
    let t = t.strip_suffix(&format!("/{}", zikaron_glue::names::MANIFEST)).map(|x| format!("{x}/")).unwrap_or_else(|| t.to_string());
    Some(if t.ends_with('/') { t } else { format!("{t}/") })
}

pub fn default_link(publish: Option<&str>, rel: &str) -> Option<String> {
    let base = base_url(publish?)?;
    if rel.is_empty() {
        return None;
    }
    let enc: Vec<String> = rel.split('/').map(pct).collect();
    Some(format!("{}{}/", base, enc.join("/")))
}

pub fn default_for(publish: Option<&str>, kits_room: &Path, kit: &Path) -> Option<String> {
    if kit.is_file() { None } else { default_link(publish, &rel_of(kits_room, kit)) }
}

fn pct(seg: &str) -> String {
    seg.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

pub fn manifest_of(kit: &Path) -> Result<Vec<u8>, Unread> {
    if kit.is_file() {
        return zikaron_glue::container::manifest_at(kit).ok_or(Unread::KitFile);
    }
    let p = kit.join(zikaron_glue::names::MANIFEST);
    std::fs::read(&p).map_err(|e| Unread::Io(e, p.display().to_string()))
}

pub fn manifest_row_facts(kit: &Path) -> Result<(Vec<String>, String, Option<AnchoredOn>), Unread> {
    let bytes = manifest_of(kit)?;
    let v = json::parse(&bytes).map_err(|t| Unread::Json(format!("{t:?}")))?;
    let contents = match member(&v, contents_key()) {
        Some(Value::Arr(a)) => a.iter().filter_map(|r| str_of(r, Field::Content.as_str())).collect(),
        _ => Vec::new(),
    };
    let (note, at) = zikaron_glue::anchoredon::of_manifest(&bytes);
    Ok((contents, note, at))
}

pub fn facts_of(kit: &Path) -> Result<RowFacts, Unread> {
    let (contents, note_md, anchored_on) = manifest_row_facts(kit)?;
    Ok(RowFacts { contents, note_md, anchored_on, one_time: None })
}

pub struct Kit<'a> {
    pub path: &'a Path,
    pub id: &'a str,
    pub created: u64,
    pub root: String,
    pub facts: RowFacts,
}

pub fn add(rows: &mut Vec<Row>, kit: Kit, overrides: &[HandLink], publish: Option<&str>, kits_room: &Path) -> (Row, Option<Vec<HandLink>>) {
    let Kit { path: kit, id, created, root, facts } = kit;
    let RowFacts { contents, note_md, anchored_on, one_time } = facts;
    let path = zikaron_os::plain_path(kit.to_path_buf()).display().to_string();
    let (own, links) = settled_for(overrides, &path, id, rows.iter().find(|r| r.path == path).map(|r| r.id.as_str()));
    let link = own.or_else(|| default_for(publish, kits_room, kit));
    let row = Row { id: id.to_string(), created, root, path, contents, note_md, link, anchored_on, one_time };
    rows.retain(|r| r.path != row.path);
    rows.push(row.clone());
    (row, links)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_is_listed_by_its_place_written_plainly_and_its_hand_link_found_there() {
        let (a, b) = (format!("0x{}", "a1".repeat(32)), format!("0x{}", "b2".repeat(32)));
        let kit = |id: &'static str| Kit { path: Path::new(r"\\?\C:\kits\a.zkit"), id, created: 1, root: "0x01".into(), facts: RowFacts { contents: Vec::new(), note_md: String::new(), anchored_on: None, one_time: None } };
        let (a, b): (&'static str, &'static str) = (a.leak(), b.leak());
        let mut rows = Vec::new();
        let (first, _) = add(&mut rows, kit(a), &[], None, Path::new("/room"));
        assert_eq!(first.path, r"C:\kits\a.zkit", "victim: one on Windows who names the package as the list or the folder shows it, and is told it is not there");
        let hand = [HandLink { path: first.path.clone(), link: "https://x.example/1/".into(), id: Some(a.to_string()) }];
        let (again, _) = add(&mut rows, kit(a), &hand, None, Path::new("/room"));
        assert_eq!((again.link.as_deref(), rows.len()), (Some("https://x.example/1/"), 1));
        let (other, left) = add(&mut rows, kit(b), &hand, None, Path::new("/room"));
        assert_eq!((other.link, left.map(|l| l.len()), rows.len()), (None, Some(0), 1), "another package at that place takes none of its link");
    }

    #[test]
    fn a_hand_link_names_its_package_beside_the_path_and_one_changed_by_the_version_before_names_none() {
        let (a, b) = (format!("0x{}", "a1".repeat(32)), format!("0x{}", "b2".repeat(32)));
        let kept = vec![HandLink { path: "/k/one two.zkit".into(), link: "https://x.example/1/".into(), id: Some(a.clone()) }, HandLink { path: "/k/3.zkit".into(), link: "https://x.example/3/".into(), id: None }];
        let bytes = overrides_bytes(&kept);
        let mut back = overrides_of(&bytes).ok().expect("reads");
        back.sort_by(|x, y| y.path.cmp(&x.path));
        assert_eq!(back, kept, "read back as kept, a path with a space too");
        let Ok(Value::Obj(mut m)) = json::parse(&bytes) else { panic!("an object") };
        for (k, v) in m.iter_mut() {
            if k == "/k/one two.zkit" {
                *v = Value::Str("https://x.example/2/".into());
            }
        }
        let changed = overrides_of(&json::canon_bytes(&Value::Obj(m))).ok().expect("reads");
        let one = changed.iter().find(|h| h.path == "/k/one two.zkit").expect("the path");
        assert_eq!((one.link.as_str(), one.id.as_deref()), ("https://x.example/2/", None), "the link set since by the version before is not said to be the first package's");
        assert_eq!(settled_for(&changed, &one.path, &b, Some(&b)).0.as_deref(), Some("https://x.example/2/"), "it is the one's listed there; victim: one who goes back a version, sets a link, and loses it on returning");
        assert_eq!(settled_for(&changed, &one.path, &a, Some(&b)).0, None);
    }
}
