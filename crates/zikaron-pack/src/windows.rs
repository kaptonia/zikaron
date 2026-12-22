use std::path::{Path, PathBuf};
use std::process::Command;

pub const TARGET: &str = "x86_64-pc-windows-msvc";

pub const FONT_LICENCES: &[&str] = &["crates/zikaron-ui/fonts/OFL-Inter.txt", "crates/zikaron-ui/fonts/OFL-JetBrainsMono.txt", "crates/zikaron-ui/fonts/OFL-NotoSansSC.txt"];

pub const DEFINITION: &str = "packaging/windows/installer.wxs";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    pub culture: &'static str,
    pub localization: &'static str,
    pub id: &'static str,
    pub codepage: u32,
}

pub const BASE: Language = Language { culture: "en-US", localization: "packaging/windows/en-US.wxl", id: "1033", codepage: 1252 };

pub const CHINESE: Language = Language { culture: "zh-CN", localization: "packaging/windows/zh-CN.wxl", id: "2052", codepage: 936 };

pub const ICONS: &str = "packaging/icon/hicolor";

pub const NOTICES: &str = "THIRD-PARTY-LICENSES.txt";

pub const WIX_VAR: &str = "WIX_TOOL";

pub const WIX: &str = "wix";

pub const UI_EXTENSION: &str = "WixToolset.UI.wixext";

pub const ICON_SIDE_MOST: u32 = 256;

pub const RECORD_VALUE: &str = "InstallDir";

pub const PATH_PROPERTY: &str = "ADD_TO_PATH";

pub const DESKTOP_PROPERTY: &str = "DESKTOP_SHORTCUT";

pub const PATH_RECORD: &str = "OnPath";

pub const DESKTOP_RECORD: &str = "OnDesktop";

pub const ARCH: &str = "x86_64";

pub fn platform(arch: &str) -> &'static str {
    if arch == "arm64" { "Arm64" } else { "x64" }
}

pub fn template(arch: &str) -> String {
    format!("{};{},{}", platform(arch), BASE.id, CHINESE.id)
}

pub fn product_code() -> Result<String, String> {
    let mut b = [0u8; 16];
    zikaron_os::fill_random(&mut b).map_err(|e| format!("product code: {e}"))?;
    b[6] = (b[6] & 0x0F) | 0x40;
    b[8] = (b[8] & 0x3F) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02X}")).collect();
    Ok(format!("{{{}-{}-{}-{}-{}}}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]))
}

pub fn wix_arch(target: &str) -> Result<&'static str, String> {
    match target.split('-').next() {
        Some("x86_64") => Ok("x64"),
        Some("aarch64") => Ok("arm64"),
        _ => Err(format!("target {target:?} makes no installer: the installer is for 64-bit Windows")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Own {
    pub product: &'static str,
    pub publisher: &'static str,
    pub folder: &'static str,
    pub menu: &'static str,
    pub registry: &'static str,
    pub upgrade: &'static str,
    pub menu_id: &'static str,
    pub desktop_id: &'static str,
    pub machine_path_id: &'static str,
    pub user_path_id: &'static str,
    pub url: &'static str,
    pub stem: &'static str,
    pub window_exe: &'static str,
    pub cli_exe: &'static str,
    pub data: &'static str,
    pub licences: &'static [&'static str],
}

pub fn folder_name(own: &Own, version: &str) -> String {
    format!("{}-{version}-windows-{ARCH}", own.stem)
}

pub fn msi_name(own: &Own, version: &str) -> String {
    format!("{}.msi", folder_name(own, version))
}

fn four(version: &str) -> Result<[u16; 4], String> {
    let refused = |why: &str| Err(format!("version {version:?} makes no installer: {why}"));
    let parts: Vec<&str> = version.split('.').collect();
    if !matches!(parts.len(), 3 | 4) {
        return refused("a version is three numbers, and a small version's fourth");
    }
    let mut n = [0u32; 4];
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return refused("each part is a number");
        }
        n[i] = p.parse().map_err(|_| format!("version {version:?} makes no installer: each part is a number"))?;
    }
    if n[0] > 255 || n[1] > 255 || n[2] > 65535 || n[3] > 65535 {
        return refused("the first two numbers are at most 255 and the others at most 65535");
    }
    Ok(n.map(|x| x as u16))
}

pub fn msi_version(version: &str) -> Result<(u32, u32, u32), String> {
    four(version).map(|n| (u32::from(n[0]), u32::from(n[1]), u32::from(n[2])))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramNumbers {
    pub file: [u16; 4],
    pub product: [u16; 4],
}

pub fn program_numbers(version: &str) -> Result<ProgramNumbers, String> {
    four(version).map(|n| ProgramNumbers { file: [n[0], n[1], n[2], 0], product: n })
}

pub fn version_text(v: (u32, u32, u32)) -> String {
    format!("{}.{}.{}", v.0, v.1, v.2)
}

pub fn png_side(png: &[u8]) -> Option<(u32, u32)> {
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.get(12..16) != Some(b"IHDR".as_slice()) {
        return None;
    }
    let at = |i: usize| png.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    Some((at(16)?, at(20)?))
}

pub fn icon(dir: &Path) -> Result<Vec<u8>, String> {
    let mut pngs: Vec<(u32, String, Vec<u8>)> = Vec::new();
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".png") {
            continue;
        }
        let bytes = std::fs::read(e.path()).map_err(|err| format!("{}: {err}", e.path().display()))?;
        let Some((w, h)) = png_side(&bytes) else { return Err(format!("{}: not a PNG", e.path().display())) };
        if w != h {
            return Err(format!("{}: {w}x{h} is not square", e.path().display()));
        }
        if w == 0 || w > ICON_SIDE_MOST {
            continue;
        }
        pngs.push((w, name, bytes));
    }
    if pngs.is_empty() {
        return Err(format!("{}: no square PNG of at most {ICON_SIDE_MOST} pixels", dir.display()));
    }
    pngs.sort();
    let count = u16::try_from(pngs.len()).map_err(|_| "too many icons".to_string())?;
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    let mut offset = 6u32 + 16 * u32::from(count);
    for (side, name, png) in &pngs {
        let edge = if *side >= 256 { 0 } else { *side as u8 };
        let len = u32::try_from(png.len()).map_err(|_| format!("{name}: too large"))?;
        out.extend_from_slice(&[edge, edge, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset = offset.checked_add(len).ok_or_else(|| "the icon is too large".to_string())?;
    }
    for (_, _, png) in &pngs {
        out.extend_from_slice(png);
    }
    Ok(out)
}

pub fn rtf(text: &str) -> String {
    let mut out = String::from("{\\rtf1\\ansi\\ansicpg1252\\deff0{\\fonttbl{\\f0\\fmodern Consolas;}}\\fs18 ");
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\n' => out.push_str("\\par\n"),
            '\t' => out.push_str("\\tab "),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            c if c.is_ascii() => {}
            c => {
                let mut units = [0u16; 2];
                for u in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{}?", *u as i16));
                }
            }
        }
    }
    out.push('}');
    out
}

#[derive(Clone)]
pub struct Msi<'a> {
    pub own: &'a Own,
    pub definition: PathBuf,
    pub culture: &'static str,
    pub localization: PathBuf,
    pub product_code: String,
    pub laid: PathBuf,
    pub icon: PathBuf,
    pub licence: PathBuf,
    pub licence_files: PathBuf,
    pub dialog: PathBuf,
    pub banner: PathBuf,
    pub version: String,
    pub arch: &'static str,
    pub out: PathBuf,
}

pub fn defines(m: &Msi) -> Vec<(&'static str, String)> {
    let o = m.own;
    vec![
        ("Product", o.product.to_string()),
        ("Publisher", o.publisher.to_string()),
        ("Folder", o.folder.to_string()),
        ("Menu", o.menu.to_string()),
        ("Registry", o.registry.to_string()),
        ("UpgradeCode", o.upgrade.to_string()),
        ("MenuId", o.menu_id.to_string()),
        ("DesktopId", o.desktop_id.to_string()),
        ("MachinePathId", o.machine_path_id.to_string()),
        ("UserPathId", o.user_path_id.to_string()),
        ("Url", o.url.to_string()),
        ("WindowExe", o.window_exe.to_string()),
        ("CliExe", o.cli_exe.to_string()),
        ("NoticesFile", NOTICES.to_string()),
        ("RecordValue", RECORD_VALUE.to_string()),
        ("PathProperty", PATH_PROPERTY.to_string()),
        ("DesktopProperty", DESKTOP_PROPERTY.to_string()),
        ("PathRecord", PATH_RECORD.to_string()),
        ("DesktopRecord", DESKTOP_RECORD.to_string()),
        ("Version", m.version.clone()),
        ("ProductCode", m.product_code.clone()),
        ("Laid", m.laid.display().to_string()),
        ("Icon", m.icon.display().to_string()),
        ("LicenceRtf", m.licence.display().to_string()),
        ("DialogBmp", m.dialog.display().to_string()),
        ("BannerBmp", m.banner.display().to_string()),
    ]
}

pub const LICENCE_GROUP: &str = "Licences";

fn xml_attr(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn licence_fragment(own: &Own) -> String {
    let mut s = format!("<Wix xmlns=\"http://wixtoolset.org/schemas/v4/wxs\">\n  <Fragment>\n    <ComponentGroup Id=\"{LICENCE_GROUP}\" Directory=\"APPLICATIONFOLDER\">\n");
    for (i, n) in own.licences.iter().enumerate() {
        let name = xml_attr(&crate::notices::own_licence_name(n));
        s.push_str(&format!("      <Component Id=\"Licence{i}\">\n        <File Id=\"LicenceFile{i}\" Source=\"$(var.Laid)\\{name}\" KeyPath=\"yes\" />\n      </Component>\n"));
    }
    s.push_str("    </ComponentGroup>\n  </Fragment>\n</Wix>\n");
    s
}

pub fn wix_args(m: &Msi) -> Vec<String> {
    let mut a: Vec<String> = ["build", &m.definition.display().to_string(), &m.licence_files.display().to_string(), "-arch", m.arch, "-pdbtype", "none", "-ext", UI_EXTENSION, "-culture", m.culture, "-loc", &m.localization.display().to_string()].iter().map(|s| s.to_string()).collect();
    for (k, v) in defines(m) {
        a.push("-d".into());
        a.push(format!("{k}={v}"));
    }
    a.push("-o".into());
    a.push(m.out.display().to_string());
    a
}

pub fn transform_args(base: &Path, updated: &Path, out: &Path) -> Vec<String> {
    ["msi", "transform", "-t", "language", "-o", &out.display().to_string(), &base.display().to_string(), &updated.display().to_string()].iter().map(|s| s.to_string()).collect()
}

pub enum Step<'a> {
    Wix(&'a [String]),
    AddLanguage { package: &'a Path, storage: &'a str, transform: &'a Path, template: &'a str },
}

pub fn run_step(step: Step, root: &Path) -> Result<(), String> {
    match step {
        Step::Wix(args) => run_wix(args, root),
        Step::AddLanguage { package, storage, transform, template } => {
            add_language(package, storage, transform, template)?;
            added_as_made(package, storage, transform, template)
        }
    }
}

#[cfg(windows)]
fn add_language(package: &Path, storage: &str, transform: &Path, template: &str) -> Result<(), String> {
    zikaron_os::msi::add_language(package, storage, transform, template)
}

#[cfg(not(windows))]
fn add_language(_: &Path, _: &str, _: &Path, _: &str) -> Result<(), String> {
    Err("a language transform is added to the installer with Windows Installer: it runs on Windows only".into())
}

pub fn added_as_made(package: &Path, storage: &str, transform: &Path, template: &str) -> Result<(), String> {
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let (bytes, made) = (read(package)?, read(transform)?);
    let inside = crate::msidb::storage_streams(&bytes, storage)?;
    let wanted = crate::msidb::top_streams(&made)?;
    if inside != wanted {
        let names = |v: &[(String, Vec<u8>)]| v.iter().map(|(n, d)| format!("{} ({} bytes)", n.escape_unicode(), d.len())).collect::<Vec<_>>().join(", ");
        return Err(format!("the transform in storage {storage} is not the one made: {} against {}", names(&inside), names(&wanted)));
    }
    let storages = crate::msidb::storages(&bytes)?;
    if storages != [storage] {
        return Err(format!("the installer holds storages {storages:?}, not only {storage}"));
    }
    let summary = crate::msidb::summary(&bytes)?;
    if summary.template.as_deref() != Some(template) {
        return Err(format!("the installer's languages read {:?}, not {template}", summary.template));
    }
    Ok(())
}

pub fn wix_tool() -> String {
    std::env::var(WIX_VAR).ok().filter(|s| !s.is_empty()).unwrap_or_else(|| WIX.to_string())
}

pub fn run_wix(args: &[String], root: &Path) -> Result<(), String> {
    let wix = wix_tool();
    let status = Command::new(&wix).args(args).current_dir(root).status().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("{wix} not found: install WiX 5.0.2 and its UI extension, name it in {WIX_VAR}, or pass --no-msi")
        } else {
            format!("{wix}: {e}")
        }
    })?;
    if status.success() { Ok(()) } else { Err(format!("{wix} build failed ({status})")) }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Made {
    Msi(PathBuf),
    NoMsi,
    Refused(String),
}

pub fn absolute(p: &Path) -> PathBuf {
    if p.is_absolute() {
        return plain(p);
    }
    plain(&std::env::current_dir().map(|d| d.join(p)).unwrap_or_else(|_| p.to_path_buf()))
}

pub fn make_msi(root: &Path, laid: &Path, out: &Path, version: &str, own: &Own, target: &str, step: &mut dyn FnMut(Step) -> Result<(), String>) -> Result<Made, String> {
    make_msi_keeping(root, laid, out, version, own, target, None, step)
}

pub fn make_msi_keeping(root: &Path, laid: &Path, out: &Path, version: &str, own: &Own, target: &str, keep: Option<&Path>, step: &mut dyn FnMut(Step) -> Result<(), String>) -> Result<Made, String> {
    let checked = match msi_version(version) {
        Ok(v) => version_text(v),
        Err(why) => return Ok(Made::Refused(why)),
    };
    let arch = match wix_arch(target) {
        Ok(a) => a,
        Err(why) => return Ok(Made::Refused(why)),
    };
    let (root, laid, out) = (absolute(root), absolute(laid), absolute(out));
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let work = out.join(format!(".msi-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let made = (|| {
        let licence = crate::notices::own_licence_page(&crate::notices::own_licences(&root, own.licences)?);
        let icon_at = work.join("icon.ico");
        std::fs::write(&icon_at, icon(&root.join(ICONS))?).map_err(|e| format!("{}: {e}", icon_at.display()))?;
        let rtf_at = work.join("licence.rtf");
        std::fs::write(&rtf_at, rtf(&licence)).map_err(|e| format!("{}: {e}", rtf_at.display()))?;
        let files_at = work.join("licences.wxs");
        std::fs::write(&files_at, licence_fragment(own)).map_err(|e| format!("{}: {e}", files_at.display()))?;
        let (dialog, banner) = crate::art::wizard(&root.join(ICONS))?;
        let dialog_at = work.join("dialog.bmp");
        std::fs::write(&dialog_at, dialog).map_err(|e| format!("{}: {e}", dialog_at.display()))?;
        let banner_at = work.join("banner.bmp");
        std::fs::write(&banner_at, banner).map_err(|e| format!("{}: {e}", banner_at.display()))?;
        let named = out.join(msi_name(own, version));
        if named.is_file() {
            std::fs::remove_file(&named).map_err(|e| format!("{}: {e}", named.display()))?;
        }
        let at = work.join(msi_name(own, version));
        let base = Msi { own, definition: root.join(DEFINITION), culture: BASE.culture, localization: root.join(BASE.localization), product_code: product_code()?, laid: laid.clone(), icon: icon_at, licence: rtf_at, licence_files: files_at, dialog: dialog_at, banner: banner_at, version: checked.clone(), arch, out: at.clone() };
        let chinese_at = work.join(format!("{}.msi", CHINESE.culture));
        let chinese = Msi { culture: CHINESE.culture, localization: root.join(CHINESE.localization), out: chinese_at.clone(), ..base.clone() };
        step(Step::Wix(&wix_args(&base)))?;
        step(Step::Wix(&wix_args(&chinese)))?;
        let transform = work.join(format!("{}.mst", CHINESE.id));
        step(Step::Wix(&transform_args(&at, &chinese_at, &transform)))?;
        step(Step::AddLanguage { package: &at, storage: CHINESE.id, transform: &transform, template: &template(arch) })?;
        if !at.is_file() {
            return Err(format!("{} was not made", at.display()));
        }
        std::fs::rename(&at, &named).map_err(|e| format!("{}: {e}", named.display()))?;
        if let Some(k) = keep {
            std::fs::create_dir_all(k).map_err(|e| format!("{}: {e}", k.display()))?;
            for f in [&chinese_at, &transform] {
                let name = f.file_name().unwrap_or_default();
                std::fs::copy(f, k.join(name)).map_err(|e| format!("{}: {e}", f.display()))?;
            }
        }
        Ok(Made::Msi(named))
    })();
    let _ = std::fs::remove_dir_all(&work);
    made
}

pub fn finish(root: &Path, laid: &Path, out: &Path, version: &str, own: &Own, target: &str, msi: bool, step: &mut dyn FnMut(Step) -> Result<(), String>) -> Result<Made, String> {
    if !msi {
        return Ok(Made::NoMsi);
    }
    make_msi(root, laid, out, version, own, target, step)
}

pub fn version(root: &Path) -> Result<String, String> {
    let manifest = std::fs::read_to_string(root.join("crates/app/Cargo.toml")).map_err(|e| format!("crates/app/Cargo.toml: {e}"))?;
    manifest
        .lines()
        .find_map(|l| l.strip_prefix("version").map(|r| zikaron_os::version::of(r.trim().trim_start_matches('=').trim().trim_matches('"'))))
        .ok_or_else(|| "no version in crates/app/Cargo.toml".to_string())
}

pub fn remaps(root: &Path, target_dir: &Path) -> Vec<(PathBuf, &'static str)> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = var("HOME").or_else(|| var("USERPROFILE"));
    let mut out = Vec::new();
    if let Some(h) = home.clone() {
        out.push((h, "/home"));
    }
    if let Some(c) = var("CARGO_HOME").or_else(|| home.as_ref().map(|h| h.join(".cargo"))) {
        out.push((c, "/cargo"));
    }
    if let Some(r) = var("RUSTUP_HOME").or_else(|| home.as_ref().map(|h| h.join(".rustup"))) {
        out.push((r, "/rustup"));
    }
    out.push((root.to_path_buf(), "/zikaron"));
    out.push((target_dir.to_path_buf(), "/target"));
    out
}

pub fn plain(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

pub fn encoded_flags(root: &Path, target_dir: &Path) -> String {
    let mut flags: Vec<String> = match std::env::var("CARGO_ENCODED_RUSTFLAGS") {
        Ok(e) if !e.is_empty() => e.split('\u{1f}').map(str::to_string).collect(),
        _ => std::env::var("RUSTFLAGS").map(|r| r.split_whitespace().map(str::to_string).collect()).unwrap_or_default(),
    };
    for (from, to) in remaps(root, target_dir) {
        flags.push(format!("--remap-path-prefix={}={to}", from.display()));
    }
    flags.join("\u{1f}")
}

pub fn with_static_runtime(target: &str, flags: String) -> String {
    if !target.ends_with("-msvc") {
        return flags;
    }
    if flags.is_empty() {
        return "-Ctarget-feature=+crt-static".to_string();
    }
    format!("{flags}\u{1f}-Ctarget-feature=+crt-static")
}

pub fn package(root: &Path, target: &str, out: &Path, own: &Own, msi: bool) -> Result<(PathBuf, Made), String> {
    let root = &plain(root);
    let version = version(root)?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let target_dir = plain(&std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("target")));
    let mut build = Command::new(&cargo);
    build
        .args(["build", "--release", "--locked", "--target", target, "-p", "app", "-p", "zikaron-cli"])
        .env_remove("RUSTFLAGS")
        .env("CARGO_ENCODED_RUSTFLAGS", with_static_runtime(target, encoded_flags(root, &target_dir)))
        .current_dir(root);
    if let Some(epoch) = source_epoch(std::env::var("SOURCE_DATE_EPOCH").ok(), || commit_epoch(root)) {
        build.env("SOURCE_DATE_EPOCH", epoch);
    }
    let built = build
        .status()
        .map_err(|e| format!("{cargo}: {e}"))?;
    if !built.success() {
        return Err(format!("cargo build for {target} failed"));
    }
    let laid = lay_out(root, &target_dir.join(target).join("release"), target, out, &version, own)?;
    let made = finish(root, &laid, out, &version, own, target, msi, &mut |s| run_step(s, root))?;
    Ok((laid, made))
}

pub fn source_epoch(given: Option<String>, commit: impl FnOnce() -> Option<String>) -> Option<String> {
    let valid = |v: String| v.trim().parse::<u64>().is_ok().then(|| v.trim().to_string());
    given.and_then(valid).or_else(|| commit().and_then(valid))
}

fn commit_epoch(root: &Path) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(root).args(["log", "-1", "--format=%ct", "HEAD"]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn lay_out(root: &Path, bin: &Path, target: &str, out: &Path, version: &str, own: &Own) -> Result<PathBuf, String> {
    let at = out.join(folder_name(own, version));
    std::fs::create_dir_all(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    let copy = |from: PathBuf, to: &str| std::fs::copy(&from, at.join(to)).map(|_| ()).map_err(|e| format!("{}: {e}", from.display()));
    copy(bin.join("app.exe"), own.window_exe)?;
    copy(bin.join("zikaron.exe"), own.cli_exe)?;
    crate::notices::lay_own_licences(root, own.licences, &at)?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let fonts: Vec<PathBuf> = FONT_LICENCES.iter().map(|f| root.join(f)).collect();
    let notices = crate::notices::make(&cargo, &root.join("Cargo.toml"), target, &["app", "zikaron-cli"], &fonts)?;
    std::fs::write(at.join(NOTICES), notices).map_err(|e| e.to_string())?;
    Ok(at)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_build_is_given_its_moment_and_else_the_commit_it_stands_at() {
        assert_eq!(super::source_epoch(Some("1763424000".into()), || Some("1".into())), Some("1763424000".into()));
        assert_eq!(super::source_epoch(Some(" 1763424000\n".into()), || None), Some("1763424000".into()));
        assert_eq!(super::source_epoch(Some("later".into()), || Some("1765000000".into())), Some("1765000000".into()));
        assert_eq!(super::source_epoch(None, || Some("1765000000\n".into())), Some("1765000000".into()));
        assert_eq!(super::source_epoch(None, || None), None);
        assert_eq!(super::source_epoch(None, || Some(String::new())), None);
    }

    #[test]
    fn the_narrower_place_is_mapped_later() {
        let (root, target) = (std::path::Path::new("/w/zikaron"), std::path::Path::new("/w/zikaron/target"));
        let m = super::remaps(root, target);
        let names: Vec<&str> = m.iter().map(|(_, to)| *to).collect();
        assert_eq!(names.last(), Some(&"/target"));
        assert!(names.contains(&"/zikaron"));
        if names.contains(&"/home") {
            assert_eq!(names.first(), Some(&"/home"));
        }
        assert!(super::encoded_flags(root, target).contains("--remap-path-prefix=/w/zikaron=/zikaron"));
        assert_eq!(super::plain(std::path::Path::new("/w/zikaron/crates/zikaron-pack/../..")), std::path::Path::new("/w/zikaron"));
    }

    #[test]
    fn the_runtime_is_linked_in_on_msvc_only() {
        assert_eq!(super::with_static_runtime("x86_64-pc-windows-msvc", "a\u{1f}b".into()), "a\u{1f}b\u{1f}-Ctarget-feature=+crt-static");
        assert_eq!(super::with_static_runtime("x86_64-pc-windows-msvc", String::new()), "-Ctarget-feature=+crt-static");
        assert_eq!(super::with_static_runtime("x86_64-pc-windows-gnu", "a".into()), "a");
    }
}
