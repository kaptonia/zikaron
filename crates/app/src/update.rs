use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::wire::W;
use zikaron_glue::recordanchor::{self, Asked, Held};

pub const DIR: &str = "updates";
pub const FILE: &str = "update.json";
pub const FORM: &str = "zikaron-desk/update/1";
pub const SUMS: &str = "SHA256SUMS.txt";
pub const PART: &str = ".part";
pub const EVERY: u64 = 86_400;
pub const IDLE: Duration = Duration::from_secs(30);
pub const LIST_MOST: u64 = 8 << 20;
pub const SUMS_MOST: u64 = 1 << 20;
pub const KIT_MOST: u64 = 64 << 20;
pub const MARGIN: u64 = 1 << 20;
pub const VERIFYING: u8 = 1;

pub type Version = (u64, u64, u64, u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Dmg,
    Pkg,
    Deb,
    AppImage,
    Zip,
    Msi,
    Apk,
    Source,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Package {
    pub form: Form,
    pub os: &'static str,
    pub arch: &'static str,
    pub name: &'static str,
}

pub const AT_VERSION: &str = "{v}";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Source {
    pub base: String,
    pub repo: String,
    pub root: String,
    pub chain: u64,
    pub registry: String,
    pub nodes: Vec<String>,
}

static OVERRIDE: std::sync::Mutex<Option<Source>> = std::sync::Mutex::new(None);

pub fn set_source(s: Option<Source>) {
    *OVERRIDE.lock().unwrap_or_else(|e| e.into_inner()) = s;
}

pub fn may_go(window: bool) -> bool {
    window || OVERRIDE.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

pub fn source() -> Source {
    if let Some(s) = OVERRIDE.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return s;
    }
    let row = crate::deploy::named(crate::own::UPDATE_DEPLOY);
    Source {
        base: crate::own::UPDATE_PAGE.to_string(),
        repo: crate::own::UPDATE_REPO.to_string(),
        root: crate::own::UPDATE_PUBLISHER.to_string(),
        chain: row.map(|d| d.chain_id).unwrap_or(0),
        registry: crate::own::UPDATE_REGISTRY.to_string(),
        nodes: row.map(|d| d.nodes.iter().map(|n| n.to_string()).collect()).unwrap_or_default(),
    }
}

pub fn version_of(s: &str) -> Option<Version> {
    let mut it = s.split('.');
    let part = |x: Option<&str>| -> Option<u64> { x.filter(|d| !d.is_empty() && d.len() <= 9 && d.bytes().all(|b| b.is_ascii_digit())).and_then(|d| d.parse().ok()) };
    let (a, b, c) = (part(it.next())?, part(it.next())?, part(it.next())?);
    let small = match it.next() {
        None => 0,
        fourth => part(fourth).filter(|n| *n > 0)?,
    };
    it.next().is_none().then_some((a, b, c, small))
}

pub fn tag_version(tag: &str) -> Option<Version> {
    version_of(tag.strip_prefix('v')?)
}

static HERE: std::sync::Mutex<Option<Version>> = std::sync::Mutex::new(None);

pub fn set_here(v: Option<Version>) {
    *HERE.lock().unwrap_or_else(|e| e.into_inner()) = v;
}

pub fn here() -> Version {
    if let Some(v) = *HERE.lock().unwrap_or_else(|e| e.into_inner()) {
        return v;
    }
    version_of(crate::about::version()).unwrap_or((0, 0, 0, 0))
}

pub fn small(v: Version) -> bool {
    v.3 != 0
}

pub fn shown(v: Version) -> String {
    zikaron_os::version::joined(&format!("{}.{}.{}", v.0, v.1, v.2), v.3)
}

pub fn form_for(os: &str, appimage: bool, installed: bool) -> Option<Form> {
    match os {
        "macos" => Some(Form::Dmg),
        "linux" if appimage => Some(Form::AppImage),
        "linux" => Some(Form::Deb),
        "windows" if installed => Some(Form::Msi),
        "windows" => Some(Form::Zip),
        "android" => Some(Form::Apk),
        _ => None,
    }
}

pub fn name_for(v: Version, os: &str, arch: &str, appimage: bool, installed: bool) -> Option<String> {
    let form = form_for(os, appimage, installed)?;
    crate::own::UPDATE_PACKAGES.iter().find(|p| p.form == form && p.os == os && p.arch == arch).map(|p| p.name.replace(AT_VERSION, &shown(v)))
}

pub const KIND_WORDS: [&str; 2] = ["-preview", "-stable"];

fn package_in(assets: &[Asset], v: Version, plain: &str) -> Option<Asset> {
    let said = shown(v);
    let (own, other) = if small(v) { (KIND_WORDS[0], KIND_WORDS[1]) } else { (KIND_WORDS[1], KIND_WORDS[0]) };
    [own, other, ""].iter().find_map(|w| {
        let name = plain.replacen(&said, &format!("{said}{w}"), 1);
        assets.iter().find(|a| a.name == name).cloned()
    })
}

pub fn name_here(v: Version) -> Option<String> {
    name_for(v, std::env::consts::OS, std::env::consts::ARCH, std::env::var_os("APPIMAGE").is_some_and(|x| !x.is_empty()), zikaron_os::cli_path::installed().is_some())
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Release {
    pub version: Version,
    pub published: String,
    pub package: Asset,
    pub sums: Asset,
    pub kit: Option<Asset>,
}

impl Release {
    pub fn on_chain(&self) -> bool {
        self.kit.is_some()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Listed {
    Newer(Release),
    Current,
    NoPackage(Version),
}

fn asset_of(w: &W) -> Option<Asset> {
    Some(Asset { name: w.member("name")?.as_str()?.to_string(), url: w.member("browser_download_url")?.as_str()?.to_string(), size: w.member("size")?.as_u64()? })
}

fn yes(w: &W, k: &str) -> bool {
    matches!(w.member(k).map(|x| &x.body), Some(zikaron_anchor::wire::Body::Bool(true)))
}

pub fn pick(listing: &[u8], here: Version, takes_small: bool, name_for: &dyn Fn(Version) -> Option<String>) -> Option<Listed> {
    let all = zikaron_anchor::wire::parse(listing)?;
    let rows = all.as_arr()?;
    let mut best: Option<Release> = None;
    let mut bare: Option<Version> = None;
    for r in rows {
        let Some(version) = r.member("tag_name").and_then(W::as_str).and_then(tag_version) else { continue };
        if small(version) {
            if !takes_small || version <= here || yes(r, "draft") || !yes(r, "prerelease") {
                continue;
            }
        } else if version <= here || yes(r, "draft") || yes(r, "prerelease") {
            continue;
        }
        let assets: Vec<Asset> = r.member("assets").and_then(W::as_arr).map(|a| a.iter().filter_map(asset_of).collect()).unwrap_or_default();
        let sums = assets.iter().find(|a| a.name == SUMS).cloned();
        let kits: Vec<&Asset> = assets.iter().filter(|a| Path::new(&a.name).extension().is_some_and(|e| e == zikaron_glue::container::EXT_KIT)).collect();
        let kit = match kits.as_slice() {
            _ if small(version) => None,
            [kit] => Some((*kit).clone()),
            _ => continue,
        };
        let Some(sums) = sums else { continue };
        let package = name_for(version).and_then(|n| package_in(&assets, version, &n));
        let Some(package) = package else {
            if !small(version) {
                bare = bare.max(Some(version));
            }
            continue;
        };
        if best.as_ref().is_some_and(|b| b.version >= version) {
            continue;
        }
        let published = r.member("published_at").and_then(W::as_str).unwrap_or_default().chars().take(10).collect();
        best = Some(Release { version, published, package, sums, kit });
    }
    Some(match (best, bare) {
        (Some(b), Some(v)) if v > b.version => Listed::NoPackage(v),
        (Some(b), _) => Listed::Newer(b),
        (None, Some(v)) => Listed::NoPackage(v),
        (None, None) => Listed::Current,
    })
}

pub fn sums_line(sums: &[u8], name: &str) -> Option<String> {
    let text = std::str::from_utf8(sums).ok()?;
    text.lines().find_map(|l| {
        let (hex, rest) = l.trim_end_matches('\r').split_once(char::is_whitespace)?;
        let named = rest.trim_start().trim_start_matches('*');
        (named == name && hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| format!("0x{}", hex.to_ascii_lowercase()))
    })
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Kept {
    pub checked: u64,
    pub version: Option<Version>,
    pub package: Option<String>,
    pub digest: Option<String>,
    pub verified: bool,
    pub block: Option<u64>,
    pub summed: bool,
}

pub fn dir_in(machine: &Path) -> PathBuf {
    machine.join(DIR)
}

pub fn kept_bytes(k: &Kept) -> Vec<u8> {
    let mut m: Vec<(String, Value)> = vec![("checked".into(), Value::Int(k.checked)), ("form".into(), Value::Str(FORM.into())), ("verified".into(), Value::Bool(k.verified))];
    if let Some(v) = k.version {
        m.push(("version".into(), Value::Str(shown(v))));
    }
    if let Some(p) = &k.package {
        m.push(("package".into(), Value::Str(p.clone())));
    }
    if let Some(d) = &k.digest {
        m.push(("digest".into(), Value::Str(d.clone())));
    }
    if let Some(b) = k.block {
        m.push(("block".into(), Value::Int(b)));
    }
    if k.summed {
        m.push(("summed".into(), Value::Bool(true)));
    }
    m.sort_by(|a, b| a.0.cmp(&b.0));
    zikaron::json::canon_bytes(&Value::Obj(m))
}

pub fn kept_of(bytes: &[u8]) -> Option<Kept> {
    let v = zikaron::json::parse(bytes).ok()?;
    if v.member("form").and_then(Value::as_str) != Some(FORM) {
        return None;
    }
    let text = |k: &str| v.member(k).and_then(Value::as_str).map(str::to_string);
    Some(Kept {
        checked: v.member("checked").and_then(Value::as_int).unwrap_or(0),
        version: text("version").as_deref().and_then(version_of),
        package: text("package").filter(|p| one_name(p)),
        digest: text("digest"),
        verified: v.member("verified") == Some(&Value::Bool(true)),
        block: v.member("block").and_then(Value::as_int),
        summed: v.member("summed") == Some(&Value::Bool(true)),
    })
}

fn one_name(p: &str) -> bool {
    !p.is_empty() && Path::new(p).file_name().is_some_and(|f| f == p) && p != "." && p != ".."
}

pub fn read_kept(dir: &Path) -> Kept {
    std::fs::read(dir.join(FILE)).ok().and_then(|b| kept_of(&b)).unwrap_or_default()
}

pub fn write_kept(dir: &Path, k: &Kept) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let part = dir.join(format!("{FILE}{PART}"));
    std::fs::write(&part, kept_bytes(k))?;
    std::fs::rename(&part, dir.join(FILE))
}

pub fn note_checked(dir: &Path, at: u64) {
    let mut k = read_kept(dir);
    k.checked = at;
    let _ = write_kept(dir, &k);
}

pub fn digest_of_file(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut h = crate::cryptx::Sha256Stream::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        match std::io::Read::read(&mut f, &mut buf) {
            Ok(0) => break,
            Ok(n) => h.update(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return None,
        }
    }
    Some(zikaron::hexfmt::encode(&h.finish()))
}

pub fn keep_only(dir: &Path, names: &[&str]) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n != FILE && !names.contains(&n.as_str()) && e.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub fn clear(dir: &Path) {
    keep_only(dir, &[]);
    let mut k = read_kept(dir);
    k = Kept { checked: k.checked, ..Kept::default() };
    let _ = write_kept(dir, &k);
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ready {
    pub version: Version,
    pub path: PathBuf,
    pub digest: String,
    pub block: u64,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Summed {
    pub version: Version,
    pub path: PathBuf,
    pub digest: String,
}

pub fn restore(dir: &Path, here: Version) -> (Kept, Option<Phase>) {
    let k = read_kept(dir);
    let ready = match (&k.version, &k.package, &k.digest) {
        (Some(v), Some(p), Some(d)) if *v > here => {
            let path = dir.join(p);
            let held = || digest_of_file(&path).filter(|got| got.eq_ignore_ascii_case(d));
            match (k.verified, k.block, k.summed && small(*v)) {
                (true, Some(block), _) => held().map(|digest| Phase::Ready(Ready { version: *v, path: path.clone(), digest, block })),
                (false, None, true) => held().map(|digest| Phase::Summed(Summed { version: *v, path: path.clone(), digest })),
                _ => None,
            }
        }
        _ => None,
    };
    match &k.package {
        Some(p) if ready.is_some() => keep_only(dir, &[p, SUMS]),
        _ if k.version.is_some() || k.package.is_some() => clear(dir),
        _ => keep_only(dir, &[]),
    }
    let k = if ready.is_some() { k } else { read_kept(dir) };
    (k, ready)
}

fn file_of(p: &Path) -> String {
    p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Checked {
    Listed(Listed),
    Unreached(String),
}

fn pull_to(url: &str, most: u64, stop: &AtomicBool, out: &mut dyn Write, seen: &mut dyn FnMut(u64, Option<u64>)) -> Result<(), String> {
    match zikaron_net::pull(url, &zikaron_net::Pull { idle: IDLE, most, stop }, out, seen) {
        Ok(p) if p.status == 200 => Ok(()),
        Ok(p) => Err(format!("{} {}", zikaron_net::sayable(url), p.status)),
        Err(zikaron_net::Fail::Closed) => Err(String::new()),
        Err(f) => Err(format!("{}: {f:?}", zikaron_net::sayable(url))),
    }
}

pub fn listing_url(src: &Source) -> String {
    format!("{}/repos/{}/releases", src.base.trim_end_matches('/'), src.repo)
}

pub fn check(src: &Source, here: Version, takes_small: bool, stop: &AtomicBool, name_for: &dyn Fn(Version) -> Option<String>) -> Checked {
    let mut page = Vec::new();
    if let Err(why) = pull_to(&listing_url(src), LIST_MOST, stop, &mut page, &mut |_, _| {}) {
        return Checked::Unreached(why);
    }
    match pick(&page, here, takes_small, name_for) {
        Some(l) => Checked::Listed(l),
        None => Checked::Unreached(zikaron_net::sayable(&listing_url(src))),
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Chain {
    Held(u64),
    Miss(&'static str),
    Unread(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fetched {
    Ready(Ready),
    Summed(Summed),
    SumsFailed,
    ChainFailed(&'static str),
    Unverified(String),
    Unreached(String),
    Cancelled,
}

struct Hashing<'a> {
    file: &'a mut std::fs::File,
    hash: crate::cryptx::Sha256Stream,
}

impl Write for Hashing<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let n = self.file.write(b)?;
        self.hash.update(&b[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

fn runs_if_appimage(path: &Path, form: Option<Form>) {
    if form == Some(Form::AppImage) {
        let _ = zikaron_os::owner_runs(path);
    }
}

fn form_of_name(name: &str) -> Option<Form> {
    crate::own::UPDATE_PACKAGES.iter().find(|p| version_free(p.name, name)).map(|p| p.form)
}

fn version_free(pattern: &str, name: &str) -> bool {
    let Some((head, tail)) = pattern.split_once(AT_VERSION) else { return pattern == name };
    let Some(said) = name.strip_prefix(head).and_then(|n| n.strip_suffix(tail)) else { return false };
    version_of(KIND_WORDS.iter().find_map(|w| said.strip_suffix(w)).unwrap_or(said)).is_some()
}

pub fn fetch(src: &Source, rel: &Release, dir: &Path, stop: &AtomicBool, count: &dyn Fn(u64, u64), stage: &dyn Fn(u8)) -> Fetched {
    let name = rel.package.name.clone();
    if !one_name(&name) || rel.kit.as_ref().is_some_and(|k| !one_name(&k.name)) {
        return Fetched::SumsFailed;
    }
    if std::fs::create_dir_all(dir).is_err() {
        return Fetched::Unreached(dir.display().to_string());
    }
    keep_only(dir, &[&name]);
    let gone = |f: Fetched| {
        if matches!(f, Fetched::Cancelled | Fetched::SumsFailed | Fetched::ChainFailed(_)) {
            clear(dir);
        }
        f
    };
    let mut sums = Vec::new();
    match pull_to(&rel.sums.url, SUMS_MOST, stop, &mut sums, &mut |_, _| {}) {
        Ok(()) => {}
        Err(w) if w.is_empty() => return gone(Fetched::Cancelled),
        Err(w) => return Fetched::Unreached(w),
    }
    let Some(want) = sums_line(&sums, &name) else { return gone(Fetched::SumsFailed) };
    let at = dir.join(&name);
    let have = digest_of_file(&at).is_some_and(|d| d.eq_ignore_ascii_case(&want));
    if !have {
        let part = dir.join(format!("{name}{PART}"));
        let mut o = zikaron_os::Options::new();
        o.write(true).create(true).truncate(true);
        zikaron_os::owner_only(&mut o);
        let Ok(mut file) = o.open(&part) else { return Fetched::Unreached(part.display().to_string()) };
        let total = rel.package.size;
        let mut w = Hashing { file: &mut file, hash: crate::cryptx::Sha256Stream::new() };
        let pulled = pull_to(&rel.package.url, total.saturating_add(MARGIN), stop, &mut w, &mut |n, of| count(n, of.unwrap_or(total)));
        let digest = zikaron::hexfmt::encode(&w.hash.finish());
        drop(file);
        match pulled {
            Ok(()) => {}
            Err(w) if w.is_empty() => return gone(Fetched::Cancelled),
            Err(w) => {
                let _ = std::fs::remove_file(&part);
                return Fetched::Unreached(w);
            }
        }
        if !digest.eq_ignore_ascii_case(&want) {
            return gone(Fetched::SumsFailed);
        }
        if std::fs::rename(&part, &at).is_err() {
            return gone(Fetched::SumsFailed);
        }
    }
    let _ = std::fs::write(dir.join(SUMS), &sums);
    let Some(record) = &rel.kit else {
        keep_only(dir, &[&name, SUMS]);
        if stop.load(Ordering::SeqCst) {
            return gone(Fetched::Cancelled);
        }
        runs_if_appimage(&at, form_of_name(&name));
        let k = Kept { checked: read_kept(dir).checked, version: Some(rel.version), package: Some(name), digest: Some(want.clone()), summed: true, ..Kept::default() };
        let _ = write_kept(dir, &k);
        return Fetched::Summed(Summed { version: rel.version, path: at, digest: want });
    };
    let mut kit = Vec::new();
    match pull_to(&record.url, KIT_MOST, stop, &mut kit, &mut |_, _| {}) {
        Ok(()) => {}
        Err(w) if w.is_empty() => return gone(Fetched::Cancelled),
        Err(w) => return unverified(dir, rel, &want, w),
    }
    let _ = std::fs::write(dir.join(&record.name), &kit);
    keep_only(dir, &[&name, SUMS, &record.name]);
    if stop.load(Ordering::SeqCst) {
        return gone(Fetched::Cancelled);
    }
    stage(VERIFYING);
    match on_chain(src, &kit, &name, &want) {
        Chain::Held(block) => {
            runs_if_appimage(&at, form_of_name(&name));
            let mut k = read_kept(dir);
            k = Kept { summed: false, checked: k.checked, version: Some(rel.version), package: Some(name.clone()), digest: Some(want.clone()), verified: true, block: Some(block) };
            let _ = write_kept(dir, &k);
            Fetched::Ready(Ready { version: rel.version, path: at, digest: want, block })
        }
        Chain::Miss(m) => gone(Fetched::ChainFailed(m)),
        Chain::Unread(w) => unverified(dir, rel, &want, w),
    }
}

fn unverified(dir: &Path, rel: &Release, digest: &str, why: String) -> Fetched {
    let mut k = read_kept(dir);
    k = Kept { checked: k.checked, version: Some(rel.version), package: Some(rel.package.name.clone()), digest: Some(digest.to_string()), verified: false, block: None, summed: false };
    let _ = write_kept(dir, &k);
    Fetched::Unverified(why)
}

fn agreed(r: &crate::chainx::Reading) -> bool {
    !r.single_source && r.unanswered.is_empty() && r.differed.is_empty()
}

fn block_of(v: &Value) -> Option<u64> {
    let h = v.member("blockNumber")?.as_str()?;
    u64::from_str_radix(h.strip_prefix("0x")?, 16).ok()
}

pub fn basis_for(chain: u64, from: u64, to: u64, registry: &str, senders: &[String]) -> Vec<u8> {
    let window = Value::Obj(vec![
        ("chainId".into(), Value::Int(chain)),
        ("fromBlock".into(), Value::Int(from)),
        ("registries".into(), Value::Arr(vec![Value::Str(registry.to_ascii_lowercase())])),
        ("senders".into(), Value::Arr(senders.iter().map(|s| Value::Str(s.to_ascii_lowercase())).collect())),
        ("toBlock".into(), Value::Int(to)),
    ]);
    zikaron::json::canon_bytes(&Value::Obj(vec![("chains".into(), Value::Arr(vec![window]))]))
}

pub fn on_chain(src: &Source, kit: &[u8], name: &str, digest: &str) -> Chain {
    let k = match recordanchor::read_kit(kit) {
        Ok(k) => k,
        Err(_) => return Chain::Miss(recordanchor::Miss::NotAnchored.word()),
    };
    let found = match recordanchor::named(&k, &src.root, name, digest) {
        Ok(f) => f,
        Err(m) => return Chain::Miss(m.word()),
    };
    let txs = recordanchor::clues_for(&k, &found, src.chain);
    if txs.is_empty() {
        return Chain::Miss(recordanchor::Miss::NotAnchored.word());
    }
    let eps: Vec<crate::chainx::Endpoint> = src.nodes.iter().map(|u| crate::chainx::Endpoint::at(src.chain, u.clone())).collect();
    let mut blocks: Vec<u64> = Vec::new();
    for tx in &txs {
        match crate::chainx::ask(&eps, "eth_getTransactionReceipt", &Value::Arr(vec![Value::Str(tx.clone())])) {
            Ok(r) if agreed(&r) => {
                if let Some(b) = block_of(&r.value) {
                    blocks.push(b);
                }
            }
            Ok(_) => return Chain::Unread(src.nodes.join(", ")),
            Err(f) => return Chain::Unread(f.said().to_string()),
        }
    }
    let (Some(from), Some(to)) = (blocks.iter().min().copied(), blocks.iter().max().copied()) else {
        return Chain::Miss(recordanchor::Miss::NotAnchored.word());
    };
    let basis = basis_for(src.chain, from, to, &src.registry, &zikaron_glue::book::senders_of(&k.entries));
    let ids: Vec<[u8; 32]> = found.iter().map(|e| e.id).collect();
    let pick = zikaron_anchor::scan::Pick::only(move |h| ids.contains(h));
    match crate::auditx::scan_agreed_bytes_picked(&eps, &basis, crate::auditx::Facts::Bare, &pick) {
        Ok(crate::auditx::Scan::Basis(a)) if !a.single_source && a.unanswered.is_empty() => {
            let asked = Asked { root: &src.root, chain: src.chain, registry: &src.registry, name, digest };
            match recordanchor::held_in(&k, &asked, &a.fragment) {
                Held::Yes { block, .. } => Chain::Held(block),
                Held::No(m) => Chain::Miss(m.word()),
                Held::Unread { .. } => Chain::Miss(recordanchor::Miss::NotAnchored.word()),
            }
        }
        Ok(_) => Chain::Unread(src.nodes.join(", ")),
        Err(f) => Chain::Unread(f.said().to_string()),
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Phase {
    Unknown,
    Current,
    Unreached,
    NoPackage(Version),
    Found(Release),
    Fetching(Release),
    Ready(Ready),
    Summed(Summed),
    Failed { release: Release, sums: bool },
    Unverified(Release),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Say {
    CanUpdate(Version),
    Ready(Version),
    Summed(Version),
}

impl Say {
    pub fn version(&self) -> Version {
        match self {
            Say::CanUpdate(v) | Say::Ready(v) | Say::Summed(v) => *v,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Landed {
    Checked { at: u64, got: Checked },
    Fetched { release: Release, got: Fetched },
}

pub struct State {
    pub phase: Phase,
    pub auto: bool,
    pub checked_at: Option<u64>,
    pub checked_run: bool,
    pub say: Option<Say>,
    pub stop: Arc<AtomicBool>,
    pub restored: bool,
    pub line_kept: bool,
    pub sweep: bool,
    refuses_small: bool,
    void: bool,
    told: Vec<Say>,
}

impl Default for State {
    fn default() -> Self {
        State { phase: Phase::Unknown, auto: false, checked_at: None, checked_run: false, say: None, stop: Arc::new(AtomicBool::new(false)), restored: false, line_kept: false, sweep: false, refuses_small: false, void: false, told: Vec::new() }
    }
}

impl State {
    pub fn due(&self, check_on: bool, unlocked: bool, busy: bool, now: u64) -> bool {
        if !self.auto || !check_on || !unlocked || busy || !self.restored {
            return false;
        }
        if matches!(self.phase, Phase::Fetching(_)) {
            return false;
        }
        !self.checked_run || self.checked_at.is_none_or(|at| now >= at.saturating_add(EVERY))
    }

    pub fn fresh_stop(&mut self) -> Arc<AtomicBool> {
        self.stop = Arc::new(AtomicBool::new(false));
        self.stop.clone()
    }

    pub fn start(&mut self, window: bool) {
        self.auto = window;
        if !window {
            return;
        }
        match crate::home::machine_dir() {
            Ok(m) => {
                let (kept, ready) = restore(&dir_in(&m), here());
                self.restored_from(&kept, ready);
            }
            Err(_) => self.restored = true,
        }
    }

    pub fn restored_from(&mut self, kept: &Kept, ready: Option<Phase>) {
        self.restored = true;
        self.checked_at = (kept.checked > 0).then_some(kept.checked);
        if let Some(p) = ready {
            self.phase = p;
        }
    }

    pub fn relined(&mut self, on: bool, checking: bool) {
        self.refuses_small = !on;
        self.void = checking;
        self.checked_run = false;
        if !on {
            self.told.retain(|s| !small(s.version()));
            self.say = self.say.take().filter(|s| !small(s.version()));
        }
        match &self.phase {
            Phase::Current | Phase::NoPackage(_) if on => self.phase = Phase::Unknown,
            Phase::Fetching(r) if !on && !r.on_chain() => self.stop.store(true, Ordering::SeqCst),
            Phase::Found(r) | Phase::Unverified(r) | Phase::Failed { release: r, .. } if !on && !r.on_chain() => self.phase = Phase::Unknown,
            Phase::Summed(_) if !on => {
                self.phase = Phase::Unknown;
                self.sweep = true;
            }
            _ => {}
        }
    }

    pub fn stands(&self, s: &Say) -> bool {
        !(self.refuses_small && small(s.version()))
    }

    pub fn release(&self) -> Option<&Release> {
        match &self.phase {
            Phase::Found(r) | Phase::Fetching(r) | Phase::Unverified(r) => Some(r),
            Phase::Failed { release, .. } => Some(release),
            _ => None,
        }
    }

    fn tell(&mut self, s: Say) {
        if !self.told.contains(&s) {
            self.told.push(s);
            self.say = Some(s);
        }
    }

    pub fn landed(&mut self, l: &Landed, fetch_on: bool) -> Option<Release> {
        match l {
            Landed::Checked { .. } if std::mem::take(&mut self.void) => None,
            Landed::Checked { at, got } => {
                self.checked_at = Some(*at);
                self.checked_run = true;
                if matches!(self.phase, Phase::Fetching(_)) {
                    return None;
                }
                match got {
                    Checked::Unreached(_) => {
                        if !matches!(self.phase, Phase::Ready(_) | Phase::Summed(_)) {
                            self.phase = Phase::Unreached;
                        }
                        None
                    }
                    Checked::Listed(Listed::Current) => {
                        self.phase = Phase::Current;
                        None
                    }
                    Checked::Listed(Listed::NoPackage(v)) => {
                        self.phase = Phase::NoPackage(*v);
                        None
                    }
                    Checked::Listed(Listed::Newer(r)) => {
                        if let Phase::Ready(Ready { version, .. }) | Phase::Summed(Summed { version, .. }) = &self.phase {
                            if *version >= r.version {
                                return None;
                            }
                        }
                        let fetch_on = fetch_on && r.on_chain();
                        self.phase = Phase::Found(r.clone());
                        if fetch_on {
                            Some(r.clone())
                        } else {
                            self.tell(Say::CanUpdate(r.version));
                            None
                        }
                    }
                }
            }
            Landed::Fetched { release, .. } if self.refuses_small && !release.on_chain() => {
                self.phase = Phase::Unknown;
                self.sweep = true;
                None
            }
            Landed::Fetched { release, got } => {
                self.phase = match got {
                    Fetched::Ready(r) => {
                        self.tell(Say::Ready(r.version));
                        Phase::Ready(r.clone())
                    }
                    Fetched::Summed(r) => {
                        self.tell(Say::Summed(r.version));
                        Phase::Summed(r.clone())
                    }
                    Fetched::SumsFailed => Phase::Failed { release: release.clone(), sums: true },
                    Fetched::ChainFailed(_) => Phase::Failed { release: release.clone(), sums: false },
                    Fetched::Unverified(_) => Phase::Unverified(release.clone()),
                    Fetched::Unreached(_) => Phase::Unreached,
                    Fetched::Cancelled => Phase::Found(release.clone()),
                };
                None
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Did {
    CheckSet(bool),
    FetchSet(bool),
    SmallSet(bool),
    Opened,
    Cancelled,
    Unmatched(Version),
    Shown(String),
    Nothing,
}

impl Did {
    pub fn word(&self) -> &'static str {
        match self {
            Did::CheckSet(_) => "checkSet",
            Did::FetchSet(_) => "fetchSet",
            Did::SmallSet(_) => "smallSet",
            Did::Opened => "opened",
            Did::Cancelled => "cancelled",
            Did::Unmatched(_) => "unmatched",
            Did::Shown(_) => "shown",
            Did::Nothing => "nothing",
        }
    }
}

pub type Opener = fn(&Path, Option<Form>) -> bool;

static OPENER: std::sync::Mutex<Option<Opener>> = std::sync::Mutex::new(None);

pub fn set_opener(o: Option<Opener>) {
    *OPENER.lock().unwrap_or_else(|e| e.into_inner()) = o;
}

pub fn opener() -> Opener {
    OPENER.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or(crate::platform::open_package)
}

pub fn open_checked(r: &Ready, open: &dyn Fn(&Path, Option<Form>) -> bool) -> Did {
    open_summed(&Summed { version: r.version, path: r.path.clone(), digest: r.digest.clone() }, open)
}

pub fn open_summed(r: &Summed, open: &dyn Fn(&Path, Option<Form>) -> bool) -> Did {
    match digest_of_file(&r.path) {
        Some(d) if d.eq_ignore_ascii_case(&r.digest) => {
            if open(&r.path, form_of_name(&file_of(&r.path))) {
                Did::Opened
            } else {
                Did::Nothing
            }
        }
        _ => Did::Unmatched(r.version),
    }
}
