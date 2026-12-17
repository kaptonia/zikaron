use crate::msidb::{self, Table};
use crate::windows::{self, Language, Made, Own};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MACHINE_ENV: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

pub const USER_ENV: &str = r"HKCU\Environment";

pub const UNINSTALL: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

pub const MENU_DIR: &str = r"Microsoft\Windows\Start Menu\Programs";

pub const MACHINE_FOLDERS: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";

pub const USER_FOLDERS: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";

pub const MACHINE_DESKTOP: &str = "Common Desktop";

pub const USER_DESKTOP: &str = "Desktop";

pub const MARKER: &str = "install-check-marker";

pub const READINGS: &str = "windows-check.json";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact {
    Text(String),
    Int(i64),
    Yes(bool),
    List(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub name: &'static str,
    pub facts: Vec<(&'static str, Fact)>,
    pub ok: bool,
}

impl Cell {
    pub fn new(name: &'static str) -> Cell {
        Cell { name, facts: Vec::new(), ok: true }
    }

    pub fn text(&mut self, k: &'static str, v: impl Into<String>) {
        self.facts.push((k, Fact::Text(v.into())));
    }

    pub fn int(&mut self, k: &'static str, v: i64) {
        self.facts.push((k, Fact::Int(v)));
    }

    pub fn list(&mut self, k: &'static str, v: Vec<String>) {
        self.facts.push((k, Fact::List(v)));
    }

    pub fn check(&mut self, k: &'static str, holds: bool) {
        self.facts.push((k, Fact::Yes(holds)));
        self.ok &= holds;
    }
}

pub fn failing(c: &Cell) -> String {
    let broke: Vec<&str> = c.facts.iter().filter(|(_, f)| matches!(f, Fact::Yes(false))).map(|(k, _)| *k).collect();
    let read: Vec<String> = c.facts.iter().filter_map(|(k, f)| match f {
        Fact::Int(n) => Some(format!("{k} {n}")),
        Fact::Text(t) => Some(format!("{k} {t:?}")),
        _ => None,
    }).collect();
    format!("{}: {} [{}]", c.name, broke.join(", "), read.join(", "))
}

pub fn escaped(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn fact_json(f: &Fact) -> String {
    match f {
        Fact::Text(t) => escaped(t),
        Fact::Int(n) => n.to_string(),
        Fact::Yes(b) => b.to_string(),
        Fact::List(v) => format!("[{}]", v.iter().map(|x| escaped(x)).collect::<Vec<_>>().join(",")),
    }
}

pub fn json(cells: &[Cell]) -> String {
    let rows: Vec<String> = cells
        .iter()
        .map(|c| {
            let facts: Vec<String> = c.facts.iter().map(|(k, v)| format!("{}:{}", escaped(k), fact_json(v))).collect();
            format!("{{\"name\":{},\"ok\":{},\"facts\":{{{}}}}}", escaped(c.name), c.ok, facts.join(","))
        })
        .collect();
    format!("{{\"cells\":[{}],\"ok\":{}}}\n", rows.join(","), !cells.is_empty() && cells.iter().all(|c| c.ok))
}

pub fn around(v: (u32, u32, u32)) -> Result<((u32, u32, u32), (u32, u32, u32)), String> {
    let higher = if v.2 < 65535 {
        (v.0, v.1, v.2 + 1)
    } else if v.1 < 255 {
        (v.0, v.1 + 1, 0)
    } else {
        return Err(format!("no installer version above {}", windows::version_text(v)));
    };
    let lower = if v.2 > 0 {
        (v.0, v.1, v.2 - 1)
    } else if v.1 > 0 {
        (v.0, v.1 - 1, 0)
    } else if v.0 > 0 {
        (v.0 - 1, 0, 0)
    } else {
        return Err(format!("no installer version below {}", windows::version_text(v)));
    };
    Ok((higher, lower))
}

pub fn reg_value(said: &str, name: &str) -> Option<String> {
    said.lines().find_map(|l| {
        let mut parts = l.trim_start().splitn(3, "    ");
        let (n, kind, value) = (parts.next()?, parts.next()?, parts.next().unwrap_or(""));
        (n.eq_ignore_ascii_case(name) && kind.starts_with("REG_")).then(|| value.to_string())
    })
}

pub fn arp_rows(said: &str) -> Vec<(String, String, String)> {
    let mut rows: Vec<(String, String, String)> = Vec::new();
    for l in said.lines() {
        if l.starts_with("HKEY_") {
            rows.push((l.trim().to_string(), String::new(), String::new()));
            continue;
        }
        let Some(last) = rows.last_mut() else { continue };
        if let Some(v) = reg_value(l, "DisplayName") {
            last.1 = v;
        } else if let Some(v) = reg_value(l, "DisplayVersion") {
            last.2 = v;
        }
    }
    rows
}

pub fn expand(text: &str, var: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match var(name) {
                    Some(v) if !name.is_empty() => out.push_str(&v),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn lnk_target(b: &[u8]) -> Option<String> {
    let u16_at = |i: usize| b.get(i..i.checked_add(2)?).map(|s| usize::from(u16::from_le_bytes([s[0], s[1]])));
    let u32_at = |i: usize| b.get(i..i.checked_add(4)?).and_then(|s| usize::try_from(u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok());
    let narrow = |i: usize| {
        let rest = b.get(i..)?;
        let end = rest.iter().position(|&c| c == 0)?;
        Some(String::from_utf8_lossy(&rest[..end]).into_owned())
    };
    let wide = |i: usize| {
        let rest = b.get(i..)?;
        let units: Vec<u16> = rest.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
        let end = units.iter().position(|&u| u == 0)?;
        Some(String::from_utf16_lossy(&units[..end]))
    };
    if u32_at(0)? != 0x4C {
        return None;
    }
    let flags = u32_at(0x14)?;
    let mut info: usize = 0x4C;
    if flags & 1 != 0 {
        info = info.checked_add(2)?.checked_add(u16_at(info)?)?;
    }
    if flags & 2 == 0 || u32_at(info.checked_add(8)?)? & 1 == 0 {
        return None;
    }
    let field = |k: usize| info.checked_add(u32_at(info.checked_add(k)?)?);
    if u32_at(info.checked_add(4)?)? >= 0x24 {
        Some(wide(field(0x1C)?)? + &wide(field(0x20)?)?)
    } else {
        Some(narrow(field(0x10)?)? + &narrow(field(0x18)?)?)
    }
}

pub fn same_dir(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim().trim_end_matches(['\\', '/']).to_lowercase();
    !norm(a).is_empty() && norm(a) == norm(b)
}

pub fn on_path(path: &str, dir: &str) -> bool {
    path.split(';').any(|e| same_dir(e, dir))
}

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn query(key: &str, extra: &[&str]) -> (i32, String) {
    match Command::new("reg").arg("query").arg(key).args(extra).arg("/reg:64").output() {
        Ok(o) => (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned()),
        Err(e) => (-1, e.to_string()),
    }
}

fn read(key: &str, name: &str) -> Option<String> {
    let (code, said) = query(key, &["/v", name]);
    if code != 0 {
        return None;
    }
    reg_value(&said, name)
}

fn msiexec(args: &[&str], log: &Path) -> i32 {
    match Command::new("msiexec").args(args).arg("/l*v").arg(log).status() {
        Ok(s) => s.code().unwrap_or(-1),
        Err(_) => -1,
    }
}

fn installed(code: i32) -> bool {
    code == 0 || code == 3010
}

fn files_in(dir: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn licence_names(own: &Own) -> Vec<String> {
    own.licences.iter().map(|n| crate::notices::own_licence_name(n)).collect()
}

fn laid_files(own: &Own) -> Vec<String> {
    let mut v = vec![own.window_exe.to_string(), own.cli_exe.to_string(), windows::NOTICES.to_string()];
    v.extend(licence_names(own));
    v.sort();
    v
}

fn paths_now() -> (String, String) {
    (read(MACHINE_ENV, "Path").unwrap_or_default(), read(USER_ENV, "Path").unwrap_or_default())
}

fn record(side: &str, own: &Own) -> Option<String> {
    read(&format!(r"{side}\{}", own.registry), windows::RECORD_VALUE)
}

fn products(own: &Own) -> Vec<String> {
    let (_, said) = query(UNINSTALL, &["/s"]);
    arp_rows(&said).into_iter().filter(|(_, n, _)| n == own.product).map(|(_, _, v)| v).collect()
}

fn by_name(c: &mut Cell, own: &Own, dir: &str) {
    let (machine, user) = paths_now();
    let var = |k: &str| std::env::var(k).ok();
    let path = format!("{};{}", expand(&machine, &var), expand(&user, &var));
    let stem = own.cli_exe.trim_end_matches(".exe");
    let found = Command::new("where.exe").arg(stem).env("PATH", &path).output().map(|o| String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or("").trim().to_string()).unwrap_or_default();
    c.text("foundByName", found.clone());
    c.check("foundInTheInstalledFolder", Path::new(&found).parent().is_some_and(|p| same_dir(&p.display().to_string(), dir)));
    let ran = Command::new(stem).arg("contract").env("PATH", &path).output();
    let (code, head) = match ran {
        Ok(o) => (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).chars().take(8).collect::<String>()),
        Err(e) => (-1, e.to_string()),
    };
    c.int("runByNameExit", i64::from(code));
    c.text("runByNameHead", head.clone());
    c.check("runsByName", code == 0 && head.starts_with('{'));
}

fn laid_in(c: &mut Cell, own: &Own, dir: &str) {
    let seen = files_in(dir);
    c.list("files", seen.clone());
    c.check("theFilesLaid", seen == laid_files(own));
    c.check("licencesThere", licence_names(own).iter().all(|n| seen.contains(n)));
}

fn shortcut(own: &Own) -> String {
    format!("{}.lnk", own.menu)
}

fn menu_item(base: &str, own: &Own) -> PathBuf {
    Path::new(base).join(MENU_DIR).join(shortcut(own))
}

fn desktop(machine: bool) -> String {
    let (key, name) = if machine { (MACHINE_FOLDERS, MACHINE_DESKTOP) } else { (USER_FOLDERS, USER_DESKTOP) };
    let var = |k: &str| std::env::var(k).ok();
    expand(&read(key, name).unwrap_or_default(), &var)
}

fn desktop_item(machine: bool, own: &Own) -> PathBuf {
    Path::new(&desktop(machine)).join(shortcut(own))
}

fn desktop_there(c: &mut Cell, machine: bool, own: &Own, dir: &str) {
    let item = desktop_item(machine, own);
    let target = std::fs::read(&item).ok().and_then(|b| lnk_target(&b)).unwrap_or_default();
    c.text("desktopItem", item.display().to_string());
    c.text("desktopItemTarget", target.clone());
    c.check("desktopItemThere", item.is_file());
    c.check("desktopKeyThere", key(if machine { "HKLM" } else { "HKCU" }, own, windows::DESKTOP_RECORD));
    c.check("desktopItemOpensTheWindowProgram", same_dir(&target, &Path::new(dir).join(own.window_exe).display().to_string()));
    let other = desktop_item(!machine, own);
    c.text("otherDesktopItem", other.display().to_string());
    c.check("otherDesktopRead", Path::new(&desktop(!machine)).is_dir());
    c.check("notOnTheOtherDesktop", !other.exists());
}

fn desktop_none(c: &mut Cell, machine: bool, own: &Own) {
    let item = desktop_item(machine, own);
    c.text("desktopItem", item.display().to_string());
    c.check("desktopRead", Path::new(&desktop(machine)).is_dir());
    c.check("noDesktopItem", !item.exists());
    c.check("noDesktopKey", !key(if machine { "HKLM" } else { "HKCU" }, own, windows::DESKTOP_RECORD));
}

pub const TABLES: &[&str] = &["Dialog", "Control", "CheckBox", "ControlEvent", "CustomAction", "InstallUISequence", "InstallExecuteSequence", "Condition", "Property", "Binary"];

pub const DIALOG_PICTURE: &str = "WixUI_Bmp_Dialog";

pub const BANNER_PICTURE: &str = "WixUI_Bmp_Banner";

type Tables = BTreeMap<String, Table>;

fn rows<'a>(t: &'a Tables, table: &str, names: &[&str]) -> Vec<Vec<&'a str>> {
    t.get(table).map(|tb| tb.rows.iter().map(|r| tb.values(r, names)).collect()).unwrap_or_default()
}

fn events<'a>(t: &'a Tables, dialog: &str) -> Vec<(&'a str, &'a str, &'a str, &'a str)> {
    rows(t, "ControlEvent", &["Dialog_", "Control_", "Event", "Argument", "Condition"]).into_iter().filter(|r| r[0] == dialog).map(|r| (r[1], r[2], r[3], r[4])).collect()
}

fn next_dialogs<'a>(t: &'a Tables, dialog: &str) -> Vec<&'a str> {
    let mut v: Vec<&str> = events(t, dialog).into_iter().filter(|e| e.1 == "NewDialog").map(|e| e.2).collect();
    v.sort();
    v.dedup();
    v
}

fn reached<'a>(t: &'a Tables, from: &'a str, stop: &str) -> Vec<&'a str> {
    let mut seen = vec![from];
    let mut i = 0;
    while i < seen.len() {
        let d = seen[i];
        i += 1;
        if d == stop {
            continue;
        }
        for n in next_dialogs(t, d) {
            if !seen.contains(&n) {
                seen.push(n);
            }
        }
    }
    seen
}

fn controls_with<'a>(t: &'a Tables, dialog: &str, wanted: impl Fn(&(&'a str, &'a str, &'a str, &'a str)) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in events(t, dialog).iter().filter(|e| wanted(e)) {
        if !out.iter().any(|c| c == e.0) {
            out.push(e.0.to_string());
        }
    }
    out
}

fn starts_install(t: &Tables, dialog: &str) -> Vec<String> {
    controls_with(t, dialog, |e| e.1 == "EndDialog" && e.2 == "Return")
}

fn ui_action(t: &Tables, action: &str) -> bool {
    rows(t, "InstallUISequence", &["Action"]).iter().any(|r| r[0] == action)
}

fn exec_action(t: &Tables, action: &str) -> bool {
    rows(t, "InstallExecuteSequence", &["Action"]).iter().any(|r| r[0] == action)
}

pub fn options_page(t: &Tables, path_prop: &str, desktop_prop: &str) -> Cell {
    let mut c = Cell::new("optionsPage");
    let missing: Vec<String> = TABLES.iter().filter(|n| **n != "Binary" && !t.contains_key(**n)).map(|n| n.to_string()).collect();
    c.list("tablesMissing", missing.clone());
    c.check("tablesRead", missing.is_empty());
    let boxes = rows(t, "Control", &["Dialog_", "Control", "Type", "Property"]);
    let checkboxes: Vec<&Vec<&str>> = boxes.iter().filter(|r| r[2] == "CheckBox").collect();
    let page = checkboxes.iter().find(|r| r[3] == path_prop).map(|r| r[0].to_string()).unwrap_or_default();
    c.text("page", page.clone());
    c.check("pageThere", !page.is_empty());
    let on_page: Vec<String> = checkboxes.iter().filter(|r| r[0] == page).map(|r| format!("{}={}", r[1], r[3])).collect();
    c.list("checkBoxes", on_page.clone());
    let mut props: Vec<&str> = checkboxes.iter().filter(|r| r[0] == page).map(|r| r[3]).collect();
    props.sort();
    let mut want = vec![path_prop, desktop_prop];
    want.sort();
    c.check("exactlyTheTwoCheckBoxes", props == want);
    let elsewhere: Vec<String> = checkboxes.iter().filter(|r| r[0] != page && (r[3] == path_prop || r[3] == desktop_prop)).map(|r| format!("{}.{}", r[0], r[1])).collect();
    c.list("boundElsewhere", elsewhere.clone());
    c.check("onlyThisPageSetsThem", elsewhere.is_empty());
    let secure = rows(t, "Property", &["Property", "Value"]).into_iter().find(|r| r[0] == "SecureCustomProperties").map(|r| r[1].to_string()).unwrap_or_default();
    c.check("bothSecure", [path_prop, desktop_prop].iter().all(|p| secure.split(';').any(|s| s == *p)));
    let given: Vec<String> = rows(t, "Property", &["Property", "Value"]).into_iter().filter(|r| r[0] == path_prop || r[0] == desktop_prop).map(|r| format!("{}={}", r[0], r[1])).collect();
    c.list("fixedValues", given.clone());
    c.check("noFixedValue", given.is_empty());
    let actions = rows(t, "CustomAction", &["Action", "Type", "Source", "Target"]);
    let mut defaults = Vec::new();
    let mut checked = true;
    for prop in [path_prop, desktop_prop] {
        let value = rows(t, "CheckBox", &["Property", "Value"]).into_iter().find(|r| r[0] == prop).map(|r| r[1].to_string()).unwrap_or_else(|| "1".to_string());
        let set = actions.iter().find(|r| r[1].parse::<i64>().is_ok_and(|ty| ty & 63 == 51) && r[2] == prop && r[3] == value);
        let name = set.map(|r| r[0].to_string()).unwrap_or_default();
        defaults.push(format!("{prop}={value} by {name}"));
        checked &= !name.is_empty() && ui_action(t, &name) && exec_action(t, &name);
    }
    c.list("defaults", defaults);
    c.check("bothCheckedByDefault", checked);
    let start = rows(t, "InstallUISequence", &["Action", "Condition"]).into_iter().find(|r| r[1] == "NOT Installed" && rows(t, "Dialog", &["Dialog"]).iter().any(|d| d[0] == r[0])).map(|r| r[0].to_string()).unwrap_or_default();
    c.text("firstPage", start.clone());
    let direct = controls_with(t, &start, |e| e.1 == "NewDialog" && e.2 == page);
    c.list("firstPageButtonsToThePage", direct.clone());
    c.check("installLeadsToThePage", !page.is_empty() && !direct.is_empty());
    let before = reached(t, &start, &page);
    let routes: Vec<String> = before.iter().filter(|d| **d != start && **d != page && next_dialogs(t, d).contains(&page.as_str())).map(|d| d.to_string()).collect();
    c.list("pagesBefore", before.iter().filter(|d| **d != page).map(|d| d.to_string()).collect());
    c.list("advancedPagesToThePage", routes.clone());
    c.check("advancedLeadsToThePage", !routes.is_empty());
    let early: Vec<String> = before.iter().filter(|d| **d != page).flat_map(|d| starts_install(t, d).into_iter().map(move |ctl| format!("{d}.{ctl}"))).collect();
    c.list("installWithoutThePage", early.clone());
    c.check("noInstallBeforeThePage", early.is_empty());
    let go = starts_install(t, &page);
    c.list("pageInstallButtons", go.clone());
    c.check("thePageStartsTheInstall", !go.is_empty());
    let trees: Vec<String> = boxes.iter().filter(|r| r[2] == "SelectionTree").map(|r| format!("{}.{}", r[0], r[1])).collect();
    c.list("featureTrees", trees.clone());
    c.check("noFeatureTree", trees.is_empty());
    let level = rows(t, "Property", &["Property", "Value"]).into_iter().find(|r| r[0] == "INSTALLLEVEL").and_then(|r| r[1].parse::<i64>().ok()).unwrap_or(1);
    let conds = rows(t, "Condition", &["Feature_", "Level", "Condition"]);
    let page_events = events(t, &page);
    let mut drives = Vec::new();
    let mut features = Vec::new();
    let mut driven = !go.is_empty();
    for prop in [path_prop, desktop_prop] {
        let not = format!("NOT {prop}");
        for ctl in &go {
            let add: Vec<&str> = page_events.iter().filter(|e| e.0 == ctl && e.1 == "AddLocal" && e.3 == prop).map(|e| e.2).collect();
            let remove: Vec<&str> = page_events.iter().filter(|e| e.0 == ctl && e.1 == "Remove" && e.3 == not).map(|e| e.2).collect();
            let feature = add.first().copied().unwrap_or("");
            drives.push(format!("{ctl}: {prop} adds {add:?}, clear removes {remove:?}"));
            driven &= add.len() == 1 && remove == add;
            if ctl == &go[0] {
                features.push(feature.to_string());
                let off = conds.iter().any(|r| r[0] == feature && r[1].parse::<i64>().is_ok_and(|l| l > level) && r[2] == not);
                drives.push(format!("{feature}: off unless {prop}: {off}"));
                driven &= off;
            }
        }
    }
    c.list("drives", drives);
    c.check("boxesDriveTheirFeatures", driven && features.len() == 2 && features[0] != features[1] && features.iter().all(|f| !f.is_empty()));
    c
}

pub fn wizard_pictures(msi: &[u8], t: &Tables, icons: &Path) -> Cell {
    let mut c = Cell::new("wizardPictures");
    let names: Vec<String> = rows(t, "Binary", &["Name"]).into_iter().map(|r| r[0].to_string()).collect();
    c.list("binaries", names.clone());
    let made = crate::art::wizard(icons);
    c.check("madeFromTheIcons", made.is_ok());
    let (dialog, banner) = made.unwrap_or_default();
    let mut bitmaps = Vec::new();
    for n in &names {
        let data = msidb::stream(msi, &format!("Binary.{n}")).unwrap_or_default();
        if data.starts_with(b"BM") {
            bitmaps.push((n.clone(), data));
        }
    }
    c.list("bitmaps", bitmaps.iter().map(|(n, d)| format!("{n} {:?} {} bytes", crate::art::bmp_side(d), d.len())).collect());
    let get = |n: &str| bitmaps.iter().find(|(x, _)| x == n).map(|(_, d)| d.clone()).unwrap_or_default();
    let (d, b) = (get(DIALOG_PICTURE), get(BANNER_PICTURE));
    c.check("dialogPictureIsOurs", !d.is_empty() && d == dialog);
    c.check("bannerPictureIsOurs", !b.is_empty() && b == banner);
    c.check("dialogPictureSize", crate::art::bmp_side(&d).is_some_and(|(w, h, _)| (w, h) == crate::art::DIALOG));
    c.check("bannerPictureSize", crate::art::bmp_side(&b).is_some_and(|(w, h, _)| (w, h) == crate::art::BANNER));
    let others: Vec<String> = bitmaps.iter().filter(|(n, _)| n != DIALOG_PICTURE && n != BANNER_PICTURE).map(|(n, _)| n.clone()).collect();
    c.list("otherBitmaps", others.clone());
    c.check("noOtherBitmap", others.is_empty());
    c
}

pub const OWN_TEXT: &[(&str, &str, &str)] = &[
    ("OptionsDlg", "Title", "OptionsDlgTitle"),
    ("OptionsDlg", "Description", "OptionsDlgDescription"),
    ("OptionsDlg", "PathBox", "OptionsDlgPath"),
    ("OptionsDlg", "DesktopBox", "OptionsDlgDesktop"),
    ("WelcomeLicenceDlg", "DescriptionPerMachine", "WelcomeDescriptionPerMachine"),
    ("WelcomeLicenceDlg", "DescriptionPerUser", "WelcomeDescriptionPerUser"),
];

pub const DOWNGRADE_TEXT: &str = "DowngradeRefused";

pub const STOCK_TEXT: &[(&str, &str, &str, &str)] = &[
    ("WelcomeLicenceDlg", "Next", "&Next", "下一步(&N)"),
    ("WelcomeLicenceDlg", "Advanced", "A&dvanced", "高级(&D)"),
    ("OptionsDlg", "Install", "&Install", "安装(&I)"),
    ("InstallScopeDlg", "Title", "{\\WixUI_Font_Title}Installation Scope", "{\\WixUI_Font_Title}安装范围"),
    ("VerifyReadyDlg", "InstallTitle", "{\\WixUI_Font_Title}Ready to install [ProductName]", "{\\WixUI_Font_Title}已准备好安装 [ProductName]"),
];

pub fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(end) = tail.find(';') else {
            out.push_str(tail);
            return out;
        };
        let entity = &tail[1..end];
        let ch = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity.strip_prefix("#x").and_then(|h| u32::from_str_radix(h, 16).ok()).or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok())).and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &tail[end + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn attribute(element: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let at = element.find(&key)? + key.len();
    let end = element[at..].find('"')?;
    Some(unescape(&element[at..at + end]))
}

pub fn localization(wxl: &str) -> Vec<(String, String)> {
    wxl.split("<String ").skip(1).filter_map(|e| {
        let e = &e[..e.find("/>").or_else(|| e.find('>'))?];
        Some((attribute(&format!(" {e}"), "Id")?, attribute(&format!(" {e}"), "Value")?))
    }).collect()
}

fn element_with_id<'a>(xml: &'a str, tag: &str, id: &str) -> Option<&'a str> {
    let open = format!("<{tag} ");
    let mut from = 0;
    while let Some(i) = xml[from..].find(&open) {
        let start = from + i;
        let head_end = start + xml[start..].find('>')?;
        let head = &xml[start..=head_end];
        if attribute(head, "Id").as_deref() == Some(id) {
            let end = if head.ends_with("/>") { head_end + 1 } else { xml[start..].find(&format!("</{tag}>")).map(|e| start + e).unwrap_or(head_end + 1) };
            return Some(&xml[start..end]);
        }
        from = head_end + 1;
    }
    None
}

pub fn control_text(decompiled: &str, dialog: &str, control: &str) -> Option<String> {
    let d = element_with_id(decompiled, "Dialog", dialog)?;
    let c = element_with_id(d, "Control", control)?;
    let head = &c[..=c.find('>')?];
    attribute(head, "Text").or_else(|| {
        let at = c.find("<Text>")? + "<Text>".len();
        let end = c[at..].find("</Text>")?;
        Some(unescape(&c[at..at + end]))
    })
}

fn product_language(t: &Tables) -> String {
    rows(t, "Property", &["Property", "Value"]).into_iter().find(|r| r[0] == "ProductLanguage").map(|r| r[1].to_string()).unwrap_or_default()
}

fn wizard_text(c: &mut Cell, language: &Language, decompiled: &str, wxl: &str) {
    let own = localization(wxl);
    let value = |id: &str| own.iter().find(|(k, _)| k == id).map(|(_, v)| v.clone());
    c.check("stringsAreThisLanguage", wxl.contains(&format!("Culture=\"{}\"", language.culture)) && wxl.contains(&format!("Codepage=\"{}\"", language.codepage)));
    let mut read = Vec::new();
    let mut same = !decompiled.is_empty();
    for (dialog, control, id) in OWN_TEXT {
        let want = value(id);
        let got = control_text(decompiled, dialog, control);
        read.push(format!("{dialog}.{control}: {}", got.clone().unwrap_or_default()));
        same &= want.is_some() && got == want;
    }
    c.list("ownText", read);
    c.check("ownTextIsTheWritten", same);
    let downgrade = value(DOWNGRADE_TEXT).unwrap_or_default();
    c.text("downgradeText", downgrade.clone());
    c.check("downgradeTextInThePackage", !downgrade.is_empty() && unescape(decompiled).contains(&downgrade));
    let mut stock = Vec::new();
    let mut shown = !decompiled.is_empty();
    for (dialog, control, english, chinese) in STOCK_TEXT {
        let want = if language.id == windows::CHINESE.id { chinese } else { english };
        let got = control_text(decompiled, dialog, control);
        stock.push(format!("{dialog}.{control}: {}", got.clone().unwrap_or_default()));
        shown &= got.as_deref() == Some(*want);
    }
    c.list("stockText", stock);
    c.check("stockPagesInThisLanguage", shown);
}

pub fn wizard_language(t: &Tables, codepage: u32, summary: &msidb::Summary, storages: &[String], decompiled: &str, wxl: &str) -> Cell {
    let base = windows::BASE;
    let mut c = Cell::new("wizardLanguage");
    c.int("databaseCodepage", i64::from(codepage));
    c.check("databaseIsTheBase", codepage == base.codepage);
    c.int("summaryCodepage", summary.codepage.unwrap_or(0));
    c.check("summaryIsTheBase", summary.codepage == Some(i64::from(base.codepage)));
    let template = summary.template.clone().unwrap_or_default();
    c.text("template", template.clone());
    let languages: Vec<String> = template.split_once(';').map(|(_, l)| l.split(',').map(str::to_string).collect()).unwrap_or_default();
    c.list("languages", languages.clone());
    c.check("englishAndChinese", languages == [base.id, windows::CHINESE.id]);
    let product = product_language(t);
    c.text("productLanguage", product.clone());
    c.check("productLanguageIsTheBase", product == base.id);
    c.list("storages", storages.to_vec());
    c.check("oneChineseTransform", storages == [windows::CHINESE.id]);
    wizard_text(&mut c, &base, decompiled, wxl);
    c
}

pub fn chinese_wizard(t: &Tables, codepage: u32, decompiled: &str, wxl: &str, inside: &Result<Vec<(String, Vec<u8>)>, String>, made: &Result<Vec<(String, Vec<u8>)>, String>) -> Cell {
    let zh = windows::CHINESE;
    let mut c = Cell::new("chineseWizard");
    c.int("databaseCodepage", i64::from(codepage));
    c.check("databaseIsChinese", codepage == zh.codepage);
    let product = product_language(t);
    c.text("productLanguage", product.clone());
    c.check("productLanguageIsChinese", product == zh.id);
    let names = |r: &Result<Vec<(String, Vec<u8>)>, String>| match r {
        Ok(v) => v.iter().map(|(n, d)| format!("{} {} bytes", n.escape_unicode(), d.len())).collect(),
        Err(e) => vec![e.clone()],
    };
    c.list("streamsInThePackage", names(inside));
    c.list("streamsMade", names(made));
    c.check("transformIsTheOneMade", matches!((inside, made), (Ok(a), Ok(b)) if !a.is_empty() && a == b));
    wizard_text(&mut c, &zh, decompiled, wxl);
    c
}

pub fn logged_language(log: &[u8]) -> String {
    let wide = log.strip_prefix(&[0xFF, 0xFE][..]).or_else(|| (log.len() >= 2 && log.iter().skip(1).step_by(2).take(64).all(|&b| b == 0)).then_some(log));
    let said = if let Some(wide) = wide {
        String::from_utf16_lossy(&wide.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect::<Vec<_>>())
    } else {
        String::from_utf8_lossy(log).into_owned()
    };
    said.lines().filter_map(|l| l.split_once("ProductLanguage = ").map(|(_, v)| v.trim().to_string())).last().unwrap_or_default()
}

fn key(side: &str, own: &Own, name: &str) -> bool {
    read(&format!(r"{side}\{}", own.registry), name).is_some()
}

pub fn run(root: &Path, dist: &Path, out: &Path, own: &Own) -> Result<Vec<Cell>, String> {
    if !cfg!(windows) {
        return Err("windows-check installs and removes the installer on this machine: it runs on Windows only".into());
    }
    let version = windows::version(root)?;
    let v = windows::msi_version(&version)?;
    let laid = dist.join(windows::folder_name(own, &version));
    let msi = dist.join(windows::msi_name(own, &version));
    if !msi.is_file() || !laid.is_dir() {
        return Err(format!("{} and {} are made by `windows` first", msi.display(), laid.display()));
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let work = std::env::temp_dir().join(format!("windows-check-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    let got = cells_of(root, out, &work, own, &laid, &msi, v);
    let _ = std::fs::remove_dir_all(&work);
    got
}

fn cells_of(root: &Path, out: &Path, work: &Path, own: &Own, laid: &Path, msi: &Path, v: (u32, u32, u32)) -> Result<Vec<Cell>, String> {
    let (hi, lo) = around(v)?;
    let kept = work.join("chinese");
    let other = |v: (u32, u32, u32), into: &str, keep: Option<&Path>| -> Result<PathBuf, String> {
        match windows::make_msi_keeping(root, laid, &work.join(into), &windows::version_text(v), own, windows::TARGET, keep, &mut |s| windows::run_step(s, root))? {
            Made::Msi(p) => Ok(p),
            other => Err(format!("{into}: {other:?}")),
        }
    };
    let higher = other(hi, "higher", Some(&kept))?;
    let lower = other(lo, "lower", None)?;
    let (msi_s, higher_s, lower_s) = (msi.display().to_string(), higher.display().to_string(), lower.display().to_string());
    let log = |n: &str| out.join(format!("{n}.log"));
    let mut cells = Vec::new();

    let mut c = Cell::new("noMachinePaths");
    let cwd = std::env::current_dir().ok().map(|p| p.display().to_string());
    let needles = crate::paths::needles(|k| std::env::var(k).ok(), cwd);
    let bytes = std::fs::read(&msi).map_err(|e| format!("{msi_s}: {e}"))?;
    let hits: Vec<String> = crate::paths::found(&bytes, &needles).into_iter().map(|(p, at, form)| format!("{form} {p} at {at}")).collect();
    c.list("searched", needles.clone());
    c.list("hits", hits.clone());
    c.check("none", hits.is_empty());
    cells.push(c);

    match msidb::read(&bytes, TABLES) {
        Ok(tables) => {
            cells.push(options_page(&tables, windows::PATH_PROPERTY, windows::DESKTOP_PROPERTY));
            cells.push(wizard_pictures(&bytes, &tables, &root.join(windows::ICONS)));
            let decompiled_at = work.join("decompiled.wxs");
            let ran = Command::new(windows::wix_tool()).args(["msi", "decompile"]).arg(msi).arg("-o").arg(&decompiled_at).status();
            let decompiled = std::fs::read_to_string(&decompiled_at).unwrap_or_default();
            let _ = std::fs::copy(&decompiled_at, out.join("decompiled.wxs"));
            let wxl = std::fs::read_to_string(root.join(windows::BASE.localization)).unwrap_or_default();
            let mut c = wizard_language(&tables, msidb::codepage(&bytes).unwrap_or(0), &msidb::summary(&bytes).unwrap_or_default(), &msidb::storages(&bytes).unwrap_or_default(), &decompiled, &wxl);
            c.text("decompile", format!("{ran:?}"));
            cells.push(c);
        }
        Err(why) => {
            for name in ["optionsPage", "wizardPictures", "wizardLanguage"] {
                let mut c = Cell::new(name);
                c.text("unread", why.clone());
                c.check("tablesRead", false);
                cells.push(c);
            }
        }
    }

    let chinese_at = kept.join(format!("{}.msi", windows::CHINESE.culture));
    let chinese = std::fs::read(&chinese_at).unwrap_or_default();
    let chinese_decompiled_at = work.join("decompiled-chinese.wxs");
    let ran = Command::new(windows::wix_tool()).args(["msi", "decompile"]).arg(&chinese_at).arg("-o").arg(&chinese_decompiled_at).status();
    let chinese_decompiled = std::fs::read_to_string(&chinese_decompiled_at).unwrap_or_default();
    let _ = std::fs::copy(&chinese_decompiled_at, out.join("decompiled-chinese.wxs"));
    let zh_wxl = std::fs::read_to_string(root.join(windows::CHINESE.localization)).unwrap_or_default();
    let higher_bytes = std::fs::read(&higher).unwrap_or_default();
    let inside = msidb::storage_streams(&higher_bytes, windows::CHINESE.id);
    let made = std::fs::read(kept.join(format!("{}.mst", windows::CHINESE.id))).map_err(|e| e.to_string()).and_then(|b| msidb::top_streams(&b));
    let zh_tables = msidb::read(&chinese, &["Property"]).unwrap_or_default();
    let mut c = chinese_wizard(&zh_tables, msidb::codepage(&chinese).unwrap_or(0), &chinese_decompiled, &zh_wxl, &inside, &made);
    c.text("decompile", format!("{ran:?}"));
    cells.push(c);

    let data = Path::new(&env("LOCALAPPDATA")).join(own.data);
    let marker = data.join(MARKER);
    let made_data = !data.exists();
    let _ = std::fs::create_dir_all(&data);
    let _ = std::fs::write(&marker, b"kept");

    let machine_dir = Path::new(&env("ProgramW6432")).join(own.folder).display().to_string();
    let mut c = Cell::new("machineInstall");
    let code = msiexec(&["/i", &msi_s, "/qn", "/norestart", "ALLUSERS=1"], &log("machine-install"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let rec = record("HKLM", own).unwrap_or_default();
    c.text("machineRecord", rec.clone());
    c.check("recordIsTheProgramsFolder", same_dir(&rec, &machine_dir));
    let (wide, narrow) = (env("ProgramW6432"), env("ProgramFiles(x86)"));
    c.text("programFiles64", wide.clone());
    c.text("programFiles32", narrow.clone());
    let under = Path::new(&rec).parent().map(|p| p.display().to_string()).unwrap_or_default();
    c.check("inThe64BitProgramFiles", !wide.is_empty() && same_dir(&under, &wide) && !same_dir(&under, &narrow));
    c.check("noUserRecord", record("HKCU", own).is_none());
    laid_in(&mut c, own, &rec);
    let (mp, up) = paths_now();
    c.text("machinePath", mp.clone());
    c.check("onMachinePath", on_path(&mp, &rec));
    c.check("notOnUserPath", !on_path(&up, &rec));
    c.check("pathKeyThere", key("HKLM", own, windows::PATH_RECORD));
    let item = menu_item(&env("ProgramData"), own);
    c.text("menuItem", item.display().to_string());
    c.check("menuItemThere", item.is_file());
    desktop_there(&mut c, true, own, &rec);
    by_name(&mut c, own, &rec);
    cells.push(c);

    let mut c = Cell::new("sameVersionAgain");
    let code = msiexec(&["/i", &msi_s, "/qn", "/norestart", "ALLUSERS=1"], &log("same-again"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let listed = products(own);
    c.list("listedVersions", listed.clone());
    c.check("listedOnce", listed.len() == 1);
    cells.push(c);

    let mut c = Cell::new("upgrade");
    let code = msiexec(&["/i", &higher_s, "/qn", "/norestart", "ALLUSERS=1"], &log("upgrade"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let listed = products(own);
    c.list("listedVersions", listed.clone());
    c.check("onlyTheHigherListed", listed == [windows::version_text(hi)]);
    let rec = record("HKLM", own).unwrap_or_default();
    c.text("machineRecord", rec.clone());
    laid_in(&mut c, own, &rec);
    desktop_there(&mut c, true, own, &rec);
    by_name(&mut c, own, &rec);
    cells.push(c);

    let mut c = Cell::new("downgradeRefused");
    let code = msiexec(&["/i", &lower_s, "/qn", "/norestart", "ALLUSERS=1"], &log("downgrade"));
    c.int("exit", i64::from(code));
    c.check("refused", !installed(code));
    let listed = products(own);
    c.list("listedVersions", listed.clone());
    c.check("theHigherStays", listed == [windows::version_text(hi)]);
    laid_in(&mut c, own, &rec);
    cells.push(c);

    let mut c = Cell::new("machineRemove");
    let code = msiexec(&["/x", &higher_s, "/qn", "/norestart"], &log("machine-remove"));
    c.int("exit", i64::from(code));
    c.check("removed", installed(code));
    c.check("folderGone", !Path::new(&machine_dir).exists());
    c.check("recordGone", record("HKLM", own).is_none());
    let (mp, _) = paths_now();
    c.text("machinePath", mp.clone());
    c.check("offMachinePath", !on_path(&mp, &machine_dir));
    c.check("menuItemGone", !menu_item(&env("ProgramData"), own).exists());
    desktop_none(&mut c, true, own);
    c.check("listedNone", products(own).is_empty());
    c.check("dataKept", marker.is_file());
    cells.push(c);

    let mut c = Cell::new("userInstall");
    let code = msiexec(&["/i", &msi_s, "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1"], &log("user-install"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let rec = record("HKCU", own).unwrap_or_default();
    c.text("userRecord", rec.clone());
    c.check("recordUnderTheUsersFolder", !rec.is_empty() && rec.to_lowercase().starts_with(&env("LOCALAPPDATA").to_lowercase()));
    c.check("noMachineRecord", record("HKLM", own).is_none());
    laid_in(&mut c, own, &rec);
    c.check("recordIsTheCommandLinesFolder", Path::new(&rec).join(own.cli_exe).is_file());
    let (mp, up) = paths_now();
    c.text("userPath", up.clone());
    c.check("onUserPath", on_path(&up, &rec));
    c.check("notOnMachinePath", !on_path(&mp, &rec));
    c.check("pathKeyThere", key("HKCU", own, windows::PATH_RECORD));
    let item = menu_item(&env("APPDATA"), own);
    c.text("menuItem", item.display().to_string());
    c.check("menuItemThere", item.is_file());
    desktop_there(&mut c, false, own, &rec);
    by_name(&mut c, own, &rec);
    cells.push(c);

    let mut c = Cell::new("userRemove");
    let code = msiexec(&["/x", &msi_s, "/qn", "/norestart"], &log("user-remove"));
    c.int("exit", i64::from(code));
    c.check("removed", installed(code));
    c.check("folderGone", !rec.is_empty() && !Path::new(&rec).exists());
    c.check("recordGone", record("HKCU", own).is_none());
    let (_, up) = paths_now();
    c.text("userPath", up.clone());
    c.check("offUserPath", !on_path(&up, &rec));
    c.check("menuItemGone", !menu_item(&env("APPDATA"), own).exists());
    desktop_none(&mut c, false, own);
    c.check("dataKept", marker.is_file());
    cells.push(c);

    let path_off = format!("{}=0", windows::PATH_PROPERTY);
    let desktop_off = format!("{}=0", windows::DESKTOP_PROPERTY);

    let mut c = Cell::new("withoutPathInstall");
    let code = msiexec(&["/i", &msi_s, "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1", &path_off], &log("without-path-install"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let rec = record("HKCU", own).unwrap_or_default();
    c.text("userRecord", rec.clone());
    c.check("recordIsTheCommandLinesFolder", !rec.is_empty() && Path::new(&rec).join(own.cli_exe).is_file());
    let (mp, up) = paths_now();
    c.text("userPath", up.clone());
    c.text("machinePath", mp.clone());
    c.check("offUserPath", !on_path(&up, &rec));
    c.check("offMachinePath", !on_path(&mp, &rec));
    c.check("noPathKey", !key("HKCU", own, windows::PATH_RECORD));
    desktop_there(&mut c, false, own, &rec);
    cells.push(c);

    let mut c = Cell::new("withoutPathUpgrade");
    let code = msiexec(&["/i", &higher_s, "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1"], &log("without-path-upgrade"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let listed = products(own);
    c.list("listedVersions", listed.clone());
    c.check("onlyTheHigherListed", listed == [windows::version_text(hi)]);
    let rec = record("HKCU", own).unwrap_or_default();
    c.text("userRecord", rec.clone());
    laid_in(&mut c, own, &rec);
    let (mp, up) = paths_now();
    c.text("userPath", up.clone());
    c.check("stillOffUserPath", !on_path(&up, &rec));
    c.check("stillOffMachinePath", !on_path(&mp, &rec));
    c.check("noPathKey", !key("HKCU", own, windows::PATH_RECORD));
    desktop_there(&mut c, false, own, &rec);
    cells.push(c);

    let mut c = Cell::new("withoutPathRemove");
    let code = msiexec(&["/x", &higher_s, "/qn", "/norestart"], &log("without-path-remove"));
    c.int("exit", i64::from(code));
    c.check("removed", installed(code));
    c.check("folderGone", !rec.is_empty() && !Path::new(&rec).exists());
    c.check("recordGone", record("HKCU", own).is_none());
    c.check("listedNone", products(own).is_empty());
    let (mp, up) = paths_now();
    c.check("offUserPath", !on_path(&up, &rec));
    c.check("offMachinePath", !on_path(&mp, &rec));
    desktop_none(&mut c, false, own);
    cells.push(c);

    let mut c = Cell::new("withoutDesktopInstall");
    let code = msiexec(&["/i", &msi_s, "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1", &desktop_off], &log("without-desktop-install"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let rec = record("HKCU", own).unwrap_or_default();
    c.text("userRecord", rec.clone());
    c.check("recordIsTheCommandLinesFolder", !rec.is_empty() && Path::new(&rec).join(own.cli_exe).is_file());
    let (_, up) = paths_now();
    c.check("onUserPath", on_path(&up, &rec));
    c.check("pathKeyThere", key("HKCU", own, windows::PATH_RECORD));
    desktop_none(&mut c, false, own);
    cells.push(c);

    let mut c = Cell::new("withoutDesktopUpgrade");
    let code = msiexec(&["/i", &higher_s, "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1"], &log("without-desktop-upgrade"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let listed = products(own);
    c.list("listedVersions", listed.clone());
    c.check("onlyTheHigherListed", listed == [windows::version_text(hi)]);
    let rec = record("HKCU", own).unwrap_or_default();
    c.text("userRecord", rec.clone());
    laid_in(&mut c, own, &rec);
    let (_, up) = paths_now();
    c.check("stillOnUserPath", on_path(&up, &rec));
    c.check("pathKeyThere", key("HKCU", own, windows::PATH_RECORD));
    desktop_none(&mut c, false, own);
    cells.push(c);

    let mut c = Cell::new("withoutDesktopRemove");
    let code = msiexec(&["/x", &higher_s, "/qn", "/norestart"], &log("without-desktop-remove"));
    c.int("exit", i64::from(code));
    c.check("removed", installed(code));
    c.check("folderGone", !rec.is_empty() && !Path::new(&rec).exists());
    c.check("recordGone", record("HKCU", own).is_none());
    c.check("listedNone", products(own).is_empty());
    let (_, up) = paths_now();
    c.check("offUserPath", !on_path(&up, &rec));
    desktop_none(&mut c, false, own);
    cells.push(c);

    let mut c = Cell::new("neitherInstall");
    let code = msiexec(&["/i", &msi_s, "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1", &path_off, &desktop_off], &log("neither-install"));
    c.int("exit", i64::from(code));
    c.check("installed", installed(code));
    let rec = record("HKCU", own).unwrap_or_default();
    c.text("userRecord", rec.clone());
    laid_in(&mut c, own, &rec);
    let item = menu_item(&env("APPDATA"), own);
    c.text("menuItem", item.display().to_string());
    c.check("menuItemThere", item.is_file());
    let (mp, up) = paths_now();
    c.check("offUserPath", !on_path(&up, &rec));
    c.check("offMachinePath", !on_path(&mp, &rec));
    c.check("noPathKey", !key("HKCU", own, windows::PATH_RECORD));
    desktop_none(&mut c, false, own);
    cells.push(c);

    let mut c = Cell::new("neitherRemove");
    let code = msiexec(&["/x", &msi_s, "/qn", "/norestart"], &log("neither-remove"));
    c.int("exit", i64::from(code));
    c.check("removed", installed(code));
    c.check("folderGone", !rec.is_empty() && !Path::new(&rec).exists());
    c.check("recordGone", record("HKCU", own).is_none());
    c.check("listedNone", products(own).is_empty());
    c.check("menuItemGone", !menu_item(&env("APPDATA"), own).exists());
    desktop_none(&mut c, false, own);
    cells.push(c);

    for (name, language, transform, tag) in [("chineseInstall", windows::CHINESE, true, "chinese"), ("englishInstall", windows::BASE, false, "english")] {
        let mut c = Cell::new(name);
        let chosen = format!("TRANSFORMS=:{}", windows::CHINESE.id);
        let mut args = vec!["/i", msi_s.as_str(), "/qn", "/norestart", "ALLUSERS=2", "MSIINSTALLPERUSER=1"];
        if transform {
            args.push(&chosen);
        }
        let install_log = log(&format!("{tag}-install"));
        let code = msiexec(&args, &install_log);
        c.int("exit", i64::from(code));
        c.check("installed", installed(code));
        let shown = logged_language(&std::fs::read(&install_log).unwrap_or_default());
        c.text("productLanguage", shown.clone());
        c.check("inThisLanguage", shown == language.id);
        let rec = record("HKCU", own).unwrap_or_default();
        c.text("userRecord", rec.clone());
        laid_in(&mut c, own, &rec);
        let code = msiexec(&["/x", &msi_s, "/qn", "/norestart"], &log(&format!("{tag}-remove")));
        c.int("removeExit", i64::from(code));
        c.check("removedByThePackage", installed(code));
        c.check("folderGone", !rec.is_empty() && !Path::new(&rec).exists());
        c.check("recordGone", record("HKCU", own).is_none());
        c.check("listedNone", products(own).is_empty());
        cells.push(c);
    }

    let _ = std::fs::remove_file(&marker);
    if made_data {
        let _ = std::fs::remove_dir(&data);
    }
    std::fs::write(out.join(READINGS), json(&cells)).map_err(|e| format!("{}: {e}", out.join(READINGS).display()))?;
    Ok(cells)
}
