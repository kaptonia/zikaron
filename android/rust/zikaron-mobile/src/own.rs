use app::lang::Lang;

use crate::{refused, Engine, MobileError};

pub(crate) fn of_system(tag: &str) -> Lang {
    let main = tag.split(['-', '_']).next().unwrap_or_default();
    if main.eq_ignore_ascii_case("zh") { Lang::Zh } else { Lang::En }
}

#[uniffi::export]
impl Engine {
    pub fn room(&self, kind: String) -> Result<String, MobileError> {
        self.call(move |h| h.room(&kind))?.map_err(refused)
    }

    pub fn done(&self, path: String) -> Result<(), MobileError> {
        self.call(move |h| h.done(&path))?.map_err(refused)
    }

    pub fn open_url(&self, url: String) -> Result<(), MobileError> {
        app::platform::hosted::open_foreign(&url).map_err(refused)
    }

    pub fn scan(&self, text: String, want: String) -> Result<String, MobileError> {
        self.call(move |h| h.scan(&text, &want).map(|v| crate::text(&v)))?.map_err(refused)
    }

    pub fn read_code(&self, text: String) -> Result<String, MobileError> {
        self.call(move |h| crate::text(&h.read_code(&text)))
    }

    pub fn check_code(&self) -> Result<bool, MobileError> {
        self.call(|h| h.check_code())
    }

    pub fn code_of(&self, id: String) -> Result<String, MobileError> {
        self.call(move |h| crate::text(&h.code_of(&id)))
    }

    pub fn compare(&self, path: String) -> Result<(), MobileError> {
        self.call(move |h| h.compare(&path))?.map_err(refused)
    }

    pub fn compare_side(&self, path: String, terms: bool) -> Result<(), MobileError> {
        self.call(move |h| h.compare_side(&path, terms))?.map_err(refused)
    }

    pub fn let_go(&self, what: String) -> Result<bool, MobileError> {
        self.call(move |h| h.leave_result(&what))?.map_err(refused)
    }

    pub fn set_notes(&self, grant: String, note: String, issuer_note: String) -> Result<(), MobileError> {
        self.call(move |h| h.set_notes(&grant, &note, &issuer_note))?.map_err(refused)
    }

    pub fn renew(&self, grant: String) -> Result<String, MobileError> {
        self.call(move |h| h.renew(&grant).map(|v| crate::text(&v)))?.map_err(refused)
    }

    pub fn what_is(&self, path: String) -> Result<String, MobileError> {
        self.call(move |h| h.what_is(&path).to_string())
    }

    pub fn address_cell(&self, typed: String) -> Result<String, MobileError> {
        self.call(move |h| crate::text(&h.address_cell(&typed)))
    }

    pub fn deleting(&self, id: String) -> Result<String, MobileError> {
        self.call(move |h| h.deleting_out(&id).map(|v| crate::text(&v)))?.map_err(refused)
    }

    pub fn node_refused(&self, chain: u64, typed: String) -> Result<Option<String>, MobileError> {
        self.call(move |h| h.node_refused(chain, &typed))
    }

    pub fn mirror_room(&self) -> Result<String, MobileError> {
        self.call(|h| h.mirror_room())?.map_err(refused)
    }

    pub fn watch(&self, path: String, key: Option<Vec<u8>>) -> Result<(), MobileError> {
        self.call(move |h| h.watch(&path, key.as_deref()))?.map_err(refused)
    }

    pub fn watch_kind(&self, all: bool) -> Result<(), MobileError> {
        self.call(move |h| h.watch_kind(all))?.map_err(refused)
    }

    pub fn installed(&self, status: i64, message: String) -> Result<(), MobileError> {
        self.call(move |h| h.installed(status, &message))
    }

    pub fn hand_out(&self) -> Result<String, MobileError> {
        self.call(|h| h.hand_out().map_err(|f| [f.human(), &f.next()].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join("\n")))?.map_err(refused)
    }

    pub fn hand_stored(&self, how: String) -> Result<(), MobileError> {
        let how = app::handset::turnover::Stored::of(&how).ok_or_else(|| refused(format!("not a way of storing: {how}")))?;
        self.call(move |h| h.hand_stored(how))?.map_err(refused)
    }

    pub fn hand_take(&self, path: String) -> Result<(), MobileError> {
        self.call(move |h| h.hand_take(&path))?.map_err(refused)
    }

    pub fn keep_open(&self, name: String, from: String, dir: bool, size: u64) -> Result<u64, MobileError> {
        self.call(move |h| h.keep_open(&name, &from, dir, size))?.map_err(refused)
    }

    pub fn keep_part(&self, id: u64, permille: u64) -> Result<(), MobileError> {
        self.call(move |h| h.keep_part(id, permille))
    }

    pub fn keep(&self, id: u64, path: String) -> Result<(), MobileError> {
        self.call(move |h| h.keep(id, &path))?.map_err(refused)
    }

    pub fn keep_fail(&self, id: u64, kind: String, raw: String) -> Result<(), MobileError> {
        self.call(move |h| h.keep_fail(id, &kind, &raw))?.map_err(refused)
    }

    pub fn keep_again(&self, id: u64) -> Result<bool, MobileError> {
        self.call(move |h| h.keep_again(id))
    }

    pub fn keep_drop(&self, ids: Vec<u64>) -> Result<(), MobileError> {
        self.call(move |h| h.keep_drop(&ids))?.map_err(refused)
    }

    pub fn keep_end(&self) -> Result<(), MobileError> {
        self.call(|h| h.keep_end())?.map_err(refused)
    }

    pub fn original(&self, content: String, cap: u64) -> Result<Vec<u8>, MobileError> {
        let o = self.call(move |h| h.opener(&content))?.map_err(refused)?;
        if o.row.size > cap {
            return Err(refused(format!("{} bytes, over {cap}", o.row.size)));
        }
        o.bytes().map_err(unkept)
    }

    pub fn original_out(&self, content: String, dir: String) -> Result<String, MobileError> {
        let (o, at) = self.call(move |h| h.opener(&content).and_then(|o| h.out_place(&dir, &o.row.name).map(|at| (o, at))))?.map_err(refused)?;
        o.into_file(&at).map_err(unkept)?;
        Ok(at.display().to_string())
    }
}

fn unkept(u: app::originals::Unkept) -> MobileError {
    refused(match u {
        app::originals::Unkept::Full(what) => what,
        app::originals::Unkept::Other(f) => f.human().to_string(),
    })
}

#[uniffi::export]
pub fn chain_blank() -> Vec<String> {
    app::handset::setup::blank()
}

#[derive(uniffi::Record)]
pub struct Preset {
    pub name: String,
    pub cells: Vec<String>,
}

#[uniffi::export]
pub fn chain_presets() -> Vec<Preset> {
    app::handset::setup::presets().into_iter().map(|(name, cells)| Preset { name, cells }).collect()
}

#[uniffi::export]
pub fn chain_typed(cells: Vec<String>, at: u64, typed: String) -> Vec<String> {
    app::handset::setup::typed(cells, usize::try_from(at).unwrap_or(usize::MAX), &typed)
}

#[uniffi::export]
pub fn wrong_cells(cells: Vec<String>) -> Vec<bool> {
    app::handset::setup::wrong_cells(&cells)
}

#[derive(uniffi::Record)]
pub struct FileHash {
    pub hash: String,
    pub size: String,
}

#[uniffi::export]
pub fn size_said(bytes: u64) -> String {
    app::shown::words::size_say(bytes)
}

#[uniffi::export]
pub fn file_hash(path: String) -> Option<FileHash> {
    app::handset::files::hashed(std::path::Path::new(&path)).map(|(hash, size)| FileHash { hash, size })
}

#[uniffi::export]
pub fn qr_trouble(text: String) -> Option<String> {
    app::handset::scan::qr_trouble(&text).map(str::to_string)
}

#[uniffi::export]
pub fn reroot_chain_trouble(text: String) -> Option<String> {
    app::shown::reroot::chain_trouble(&text).map(str::to_string)
}

#[derive(uniffi::Record)]
pub struct ProxyRead {
    pub kind: String,
    pub whole: Option<String>,
    pub cells: Vec<String>,
}

#[uniffi::export]
pub fn proxy_check(kind: String, cells: Vec<String>) -> ProxyRead {
    let (whole, said) = app::handset::options::proxy_check(&kind, &cells);
    ProxyRead { kind, whole, cells: said.to_vec() }
}

#[uniffi::export]
pub fn proxy_split(kind: String, pasted: String) -> Option<ProxyRead> {
    app::handset::options::proxy_split(&kind, &pasted).map(|(kind, cells)| ProxyRead { kind, whole: None, cells: cells.to_vec() })
}

#[uniffi::export]
pub fn mirror_root(manifest: Vec<u8>) -> Option<String> {
    app::handset::options::mirror_root(&manifest)
}

#[derive(uniffi::Record)]
pub struct Licence {
    pub name: String,
    pub text: String,
}

#[uniffi::export]
pub fn own_licences() -> Vec<Licence> {
    let names = env!("ZIKARON_OWN_LICENCE_NAMES").split(',');
    let line = format!("\n{}\n", "-".repeat(40));
    names.zip(app::about::OWN_LICENCES.split(&line)).map(|(name, text)| Licence { name: name.to_string(), text: text.trim_matches('\n').to_string() }).collect()
}

#[derive(uniffi::Record)]
pub struct Part {
    pub name: String,
    pub version: String,
    pub terms: String,
    pub texts: Vec<String>,
}

fn library(line: &str, texts: Vec<String>) -> Option<Part> {
    let mut cells = line.split(" \u{b7} ");
    let (name, version) = cells.next()?.split_once(' ')?;
    Some(Part { name: name.to_string(), version: version.to_string(), terms: cells.next()?.to_string(), texts })
}

#[uniffi::export]
pub fn third_party_parts() -> Vec<Part> {
    let (head, rest) = crate::NOTICES.split_once("\n\n").unwrap_or((crate::NOTICES, ""));
    let mut laid: Vec<(&str, &str)> = Vec::new();
    let mut blocks: Vec<(Vec<&str>, &str)> = Vec::new();
    for (uses, text) in rest.split("\u{2500}\u{2500}\u{2500}\u{2500}\n").filter_map(|x| x.split_once("\n\n")) {
        let text = text.trim_matches('\n');
        match uses.lines().filter_map(|l| l.rsplit_once(" (")).map(|(tag, _)| tag).collect::<Vec<_>>() {
            tags if tags.is_empty() => laid.push((uses.trim(), text)),
            tags => blocks.push((tags, text)),
        }
    }
    let tag_of = |l: &str| l.split(" \u{b7} ").next().unwrap_or_default().to_string();
    let mut out: Vec<Part> = head.lines().filter_map(|l| library(l, blocks.iter().filter(|(tags, _)| tags.contains(&tag_of(l).as_str())).map(|(_, text)| text.to_string()).collect())).collect();
    for (file, text) in laid {
        let lines: Vec<Part> = text.lines().filter_map(|l| library(l, Vec::new())).collect();
        match lines.is_empty() {
            true => out.push(Part { name: file.trim_end_matches(".txt").to_string(), version: String::new(), terms: text.lines().next().unwrap_or_default().trim().to_string(), texts: vec![text.to_string()] }),
            false => out.extend(lines),
        }
    }
    out
}

#[derive(uniffi::Record)]
pub struct WatchNote {
    pub id: String,
    pub title: String,
    pub body: String,
    pub go: String,
}

fn watch_key(key: &[u8]) -> Result<[u8; 32], MobileError> {
    key.try_into().map_err(|_| refused(format!("the watch key is 32 bytes, not {}", key.len())))
}

#[uniffi::export]
pub fn watch_round(path: String, key: Vec<u8>, now_ms: u64) -> Result<Vec<WatchNote>, MobileError> {
    use app::handset::lookout;
    let (key, path) = (watch_key(&key)?, std::path::Path::new(&path));
    let list = lookout::read(path, &key).map_err(refused)?;
    let (notes, next) = lookout::round(&list, now_ms / 1000);
    lookout::write(path, &key, &next).map_err(refused)?;
    Ok(notes.into_iter().map(|n| WatchNote { id: n.id, title: n.title, body: n.body, go: n.go }).collect())
}

#[uniffi::export]
pub fn watch_posted(path: String, key: Vec<u8>, ids: Vec<String>) -> Result<(), MobileError> {
    use app::handset::lookout;
    let (key, path) = (watch_key(&key)?, std::path::Path::new(&path));
    let list = lookout::read(path, &key).map_err(refused)?;
    lookout::write(path, &key, &lookout::posted(&list, &ids)).map_err(refused)
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_library_stands_with_its_terms_and_their_text() {
        let all = super::third_party_parts();
        let find = |name: &str| all.iter().find(|x| x.name == name).unwrap_or_else(|| panic!("{name} is not listed"));
        assert!(all.len() > 100);
        assert!(find("k256").texts.iter().any(|x| x.contains("Permission is hereby granted")), "victim: an author whose terms are named and not shown");
        assert_eq!(find("rquickjs-sys").terms, "MIT");
        assert!(find("OFL-Inter").texts[0].contains("SIL OPEN FONT LICENSE"));
        let own = super::own_licences();
        assert_eq!(own.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["LICENSE-NOTICE", "LICENSE", "LICENSE-CC0"]);
        assert!(own[1].text.starts_with("MIT License") && own[2].text.contains("CC0"));
    }
}
