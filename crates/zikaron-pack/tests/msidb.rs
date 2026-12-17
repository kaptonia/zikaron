use std::collections::BTreeMap;
use std::path::PathBuf;
use zikaron_pack::installcheck::{self as check, Fact};
use zikaron_pack::msidb::{self, Table};
use zikaron_pack::windows as w;

const END: u32 = 0xFFFF_FFFE;
const FREE: u32 = 0xFFFF_FFFF;
const FAT_SECTOR: u32 = 0xFFFF_FFFD;
const STRING: u16 = 0x0D48;
const SHORT: u16 = 0x0502;
const LONG: u16 = 0x0104;
const OBJECT: u16 = 0x0900;

type Storage = (Vec<u16>, Vec<(Vec<u16>, Vec<u8>)>);

fn compound(top: &[(Vec<u16>, Vec<u8>)], storages: &[Storage]) -> Vec<u8> {
    let mut all: Vec<(Vec<u16>, Vec<u8>)> = top.to_vec();
    for (_, inside) in storages {
        all.extend(inside.iter().cloned());
    }
    let streams = &all;
    let mut mini = Vec::new();
    let mut minifat: Vec<u32> = Vec::new();
    let mut starts = Vec::new();
    let mut big: Vec<usize> = Vec::new();
    for (i, (_, d)) in streams.iter().enumerate() {
        if d.len() >= 4096 {
            starts.push(0);
            big.push(i);
            continue;
        }
        if d.is_empty() {
            starts.push(END);
            continue;
        }
        let first = minifat.len() as u32;
        let n = d.len().div_ceil(64);
        for k in 0..n {
            minifat.push(if k + 1 == n { END } else { first + k as u32 + 1 });
        }
        mini.extend_from_slice(d);
        mini.resize(minifat.len() * 64, 0);
        starts.push(first);
    }
    let entries = (streams.len() + storages.len() + 1).div_ceil(4) * 4;
    let tops = top.len() + storages.len();
    let mut blobs: Vec<Vec<u8>> = vec![vec![0; entries * 128], minifat.iter().flat_map(|x| x.to_le_bytes()).collect(), mini.clone()];
    for &i in &big {
        blobs.push(streams[i].1.clone());
    }
    let data: usize = blobs.iter().map(|b| b.len().div_ceil(512)).sum();
    let mut fats = 1usize;
    while fats * 128 < data + fats {
        fats += 1;
    }
    let mut fat: Vec<u32> = vec![FAT_SECTOR; fats];
    let mut at = Vec::new();
    for b in &blobs {
        let n = b.len().div_ceil(512);
        let first = fat.len() as u32;
        at.push(if n == 0 { END } else { first });
        for k in 0..n {
            fat.push(if k + 1 == n { END } else { first + k as u32 + 1 });
        }
    }
    fat.resize(fats * 128, FREE);
    for (j, &i) in big.iter().enumerate() {
        starts[i] = at[3 + j];
    }
    let entry = |name: &[u16], kind: u8, start: u32, size: usize, right: u32, child: u32| -> Vec<u8> {
        let mut e = vec![0u8; 128];
        for (k, u) in name.iter().enumerate() {
            e[k * 2..k * 2 + 2].copy_from_slice(&u.to_le_bytes());
        }
        e[0x40..0x42].copy_from_slice(&(((name.len() + 1) * 2) as u16).to_le_bytes());
        e[0x42] = kind;
        e[0x43] = 1;
        e[0x44..0x48].copy_from_slice(&FREE.to_le_bytes());
        e[0x48..0x4C].copy_from_slice(&right.to_le_bytes());
        e[0x4C..0x50].copy_from_slice(&child.to_le_bytes());
        e[0x74..0x78].copy_from_slice(&start.to_le_bytes());
        e[0x78..0x7C].copy_from_slice(&(size as u32).to_le_bytes());
        e
    };
    let root: Vec<u16> = "Root Entry".encode_utf16().collect();
    let mut dir = entry(&root, 5, if mini.is_empty() { END } else { at[2] }, mini.len(), FREE, if tops == 0 { FREE } else { 1 });
    for (i, (name, d)) in top.iter().enumerate() {
        let right = if i + 1 < tops { i as u32 + 2 } else { FREE };
        dir.extend(entry(name, 2, starts[i], d.len(), right, FREE));
    }
    let mut first = 1 + tops;
    for (j, (name, inside)) in storages.iter().enumerate() {
        let i = top.len() + j;
        let right = if i + 1 < tops { i as u32 + 2 } else { FREE };
        dir.extend(entry(name, 1, END, 0, right, if inside.is_empty() { FREE } else { first as u32 }));
        first += inside.len();
    }
    let mut k = top.len();
    for (_, inside) in storages {
        let base = 1 + k + storages.len();
        for (m, (name, d)) in inside.iter().enumerate() {
            let right = if m + 1 < inside.len() { (base + m + 1) as u32 } else { FREE };
            dir.extend(entry(name, 2, starts[k + m], d.len(), right, FREE));
        }
        k += inside.len();
    }
    dir.resize(entries * 128, 0);
    blobs[0] = dir;
    let mut out = vec![0u8; 512];
    out[..8].copy_from_slice(&msidb::SIGNATURE);
    out[0x18..0x1A].copy_from_slice(&0x3Eu16.to_le_bytes());
    out[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    out[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    out[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    out[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
    out[0x2C..0x30].copy_from_slice(&(fats as u32).to_le_bytes());
    out[0x30..0x34].copy_from_slice(&at[0].to_le_bytes());
    out[0x38..0x3C].copy_from_slice(&4096u32.to_le_bytes());
    out[0x3C..0x40].copy_from_slice(&at[1].to_le_bytes());
    out[0x40..0x44].copy_from_slice(&(minifat.len().div_ceil(128) as u32).to_le_bytes());
    out[0x44..0x48].copy_from_slice(&END.to_le_bytes());
    for k in 0..109 {
        let v = if k < fats { k as u32 } else { FREE };
        out[0x4C + k * 4..0x50 + k * 4].copy_from_slice(&v.to_le_bytes());
    }
    for chunk in fat.chunks(128) {
        out.extend(chunk.iter().flat_map(|x| x.to_le_bytes()));
    }
    for b in &blobs {
        let mut b = b.clone();
        b.resize(b.len().div_ceil(512) * 512, 0);
        out.extend(b);
    }
    out
}

#[derive(Clone)]
enum V {
    S(String),
    I(i64),
    N,
}

fn s(x: &str) -> V {
    V::S(x.to_string())
}

#[derive(Default)]
struct Db {
    strings: Vec<String>,
    wide: bool,
    tables: Vec<(String, Vec<(String, u16)>, Vec<Vec<V>>)>,
    extra: Vec<(Vec<u16>, Vec<u8>)>,
    codepage: u32,
    encoded: Vec<(String, Vec<u8>)>,
    storages: Vec<Storage>,
}

impl Db {
    fn id(&mut self, x: &str) -> usize {
        if let Some(i) = self.strings.iter().position(|y| y == x) {
            return i + 1;
        }
        self.strings.push(x.to_string());
        self.strings.len()
    }

    fn table(&mut self, name: &str, cols: &[(&str, u16)], rows: Vec<Vec<V>>) {
        self.tables.push((name.to_string(), cols.iter().map(|(n, t)| (n.to_string(), *t)).collect(), rows));
    }

    fn bytes(mut self) -> Vec<u8> {
        let w = if self.wide { 3 } else { 2 };
        let refer = |out: &mut Vec<u8>, id: usize| out.extend_from_slice(&id.to_le_bytes()[..w]);
        let mut columns: Vec<(usize, i64, usize, u16)> = Vec::new();
        let mut streams = Vec::new();
        let tables = std::mem::take(&mut self.tables);
        for (name, cols, rows) in &tables {
            let tid = self.id(name);
            for (k, (c, t)) in cols.iter().enumerate() {
                let cid = self.id(c);
                columns.push((tid, k as i64 + 1, cid, *t));
            }
            let mut ids: Vec<Vec<usize>> = Vec::new();
            for r in rows {
                ids.push(r.iter().map(|v| if let V::S(x) = v { if x.is_empty() { 0 } else { self.id(x) } } else { 0 }).collect());
            }
            let mut out = Vec::new();
            for (k, (_, t)) in cols.iter().enumerate() {
                for (r, row) in rows.iter().enumerate() {
                    match (&row[k], *t) {
                        (_, OBJECT) => out.extend_from_slice(&0u16.to_le_bytes()),
                        (V::S(_), _) => refer(&mut out, ids[r][k]),
                        (V::N, STRING) => refer(&mut out, 0),
                        (V::N, LONG) => out.extend_from_slice(&0u32.to_le_bytes()),
                        (V::N, _) => out.extend_from_slice(&0u16.to_le_bytes()),
                        (V::I(v), LONG) => out.extend_from_slice(&((v + 0x8000_0000) as u32).to_le_bytes()),
                        (V::I(v), _) => out.extend_from_slice(&((v + 0x8000) as u16).to_le_bytes()),
                    }
                }
            }
            streams.push((msidb::stream_name(name), out));
        }
        let mut col = Vec::new();
        for c in &columns {
            refer(&mut col, c.0);
        }
        for c in &columns {
            col.extend_from_slice(&((c.1 + 0x8000) as u16).to_le_bytes());
        }
        for c in &columns {
            refer(&mut col, c.2);
        }
        for c in &columns {
            col.extend_from_slice(&(c.3 ^ 0x8000).to_le_bytes());
        }
        let mut pool = Vec::new();
        let codepage = if self.codepage == 0 { msidb::UTF8 } else { self.codepage };
        pool.extend_from_slice(&(codepage | if self.wide { 0x8000_0000 } else { 0 }).to_le_bytes());
        let mut text = Vec::new();
        for x in &self.strings {
            let raw = self.encoded.iter().find(|(k, _)| k == x).map(|(_, b)| b.clone()).unwrap_or_else(|| x.as_bytes().to_vec());
            let n = raw.len();
            if n > 0xFFFF {
                pool.extend_from_slice(&[0, 0, 1, 0]);
                pool.extend_from_slice(&((n & 0xFFFF) as u16).to_le_bytes());
                pool.extend_from_slice(&((n >> 16) as u16).to_le_bytes());
            } else {
                pool.extend_from_slice(&(n as u16).to_le_bytes());
                pool.extend_from_slice(&1u16.to_le_bytes());
            }
            text.extend_from_slice(&raw);
        }
        streams.push((msidb::stream_name("_StringPool"), pool));
        streams.push((msidb::stream_name("_StringData"), text));
        streams.push((msidb::stream_name("_Columns"), col));
        streams.extend(self.extra);
        compound(&streams, &self.storages)
    }
}

fn sample(wide: bool) -> Db {
    let mut db = Db { wide, ..Db::default() };
    db.table(
        "Property",
        &[("Property", STRING), ("Value", STRING)],
        vec![vec![s("ProductName"), s("Zikaron")], vec![s("INSTALLLEVEL"), s("1")], vec![s("Long"), V::S("x".repeat(70_000))]],
    );
    db.table(
        "Numbers",
        &[("Name", STRING), ("Small", SHORT), ("Big", LONG), ("Blob", OBJECT)],
        vec![vec![s("a"), V::I(-3), V::I(100_000), V::N], vec![s("b"), V::N, V::I(-7), V::N], vec![s(""), V::I(32767), V::N, V::N]],
    );
    db
}

#[test]
fn an_msi_built_here_is_read_back_table_by_table() {
    for wide in [false, true] {
        let bytes = sample(wide).bytes();
        let t = msidb::read(&bytes, &["Property", "Numbers"]).expect("read");
        let p = &t["Property"];
        assert_eq!(p.columns, ["Property", "Value"]);
        assert_eq!(p.rows[0], ["ProductName", "Zikaron"]);
        assert_eq!(p.rows[1], ["INSTALLLEVEL", "1"]);
        assert_eq!(p.rows[2][1].len(), 70_000, "a string past 64k");
        let n = &t["Numbers"];
        assert_eq!(n.rows, vec![vec!["a", "-3", "100000", ""], vec!["b", "", "-7", ""], vec!["", "32767", "", ""]]);
        assert_eq!(n.values(&n.rows[0], &["Big", "Name", "Gone"]), ["100000", "a", ""]);
    }
}

#[test]
fn streams_above_and_below_the_mini_cutoff_are_read_whole() {
    let small: Vec<u8> = (0..200u32).map(|i| i as u8).collect();
    let large: Vec<u8> = (0..70_000u32).map(|i| (i * 7) as u8).collect();
    let mut db = sample(false);
    db.extra = vec![(msidb::packed("Binary.Small"), small.clone()), (msidb::packed("Binary.Large"), large.clone()), (msidb::packed("Binary.Empty"), Vec::new())];
    let bytes = db.bytes();
    assert_eq!(msidb::stream(&bytes, "Binary.Small").expect("small"), small);
    assert_eq!(msidb::stream(&bytes, "Binary.Large").expect("large"), large);
    assert_eq!(msidb::stream(&bytes, "Binary.Empty").expect("empty"), Vec::<u8>::new());
    assert!(msidb::stream(&bytes, "Binary.None").is_err_and(|e| e.contains("Binary.None")));
}

#[test]
fn stream_names_are_packed_as_windows_installer_packs_them() {
    assert_eq!(msidb::stream_name("_Columns"), vec![0x4840, 0x3800 + 63 + (12 << 6), 0x3800 + 50 + (47 << 6), 0x3800 + 56 + (48 << 6), 0x3800 + 49 + (54 << 6)]);
    assert_eq!(msidb::packed("A.b"), vec![0x3800 + 10 + (62 << 6), 0x4800 + 37]);
    assert_eq!(msidb::packed("a-b"), vec![0x4800 + 36, u16::from(b'-'), 0x4800 + 37]);
}

#[test]
fn a_file_that_is_not_a_whole_msi_is_refused_by_name() {
    let bytes = sample(false).bytes();
    assert!(msidb::read(b"short", &["Property"]).is_err_and(|e| e.contains("compound")));
    assert!(msidb::read(&bytes[..bytes.len() - 600], &["Property"]).is_err(), "a cut file");
    assert!(msidb::read(&bytes, &["Property", "Dialog"]).is_err_and(|e| e.contains("no table Dialog")));
    let mut looped = bytes.clone();
    let dir = u32::from_le_bytes([bytes[0x30], bytes[0x31], bytes[0x32], bytes[0x33]]);
    let at = 512 + dir as usize * 4;
    looped[at..at + 4].copy_from_slice(&dir.to_le_bytes());
    assert!(msidb::read(&looped, &["Property"]).is_err(), "a looping sector chain");
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn table(cols: &[&str], rows: &[&[&str]]) -> Table {
    Table { columns: cols.iter().map(|c| c.to_string()).collect(), rows: rows.iter().map(|r| r.iter().map(|v| v.to_string()).collect()).collect() }
}

const P: &str = w::PATH_PROPERTY;
const D: &str = w::DESKTOP_PROPERTY;

fn wizard() -> BTreeMap<String, Table> {
    let mut t = BTreeMap::new();
    let dialogs = ["WelcomeLicenceDlg", "OptionsDlg", "InstallScopeDlg", "InstallDirDlg", "MaintenanceTypeDlg", "VerifyReadyDlg", "BrowseDlg", "ExitDialog"];
    t.insert("Dialog".into(), Table { columns: vec!["Dialog".into()], rows: dialogs.iter().map(|d| vec![d.to_string()]).collect() });
    let mut controls: Vec<Vec<&str>> = vec![
        vec!["WelcomeLicenceDlg", "BannerBitmap", "Bitmap", ""],
        vec!["WelcomeLicenceDlg", "LicenseAcceptedCheckBox", "CheckBox", "LicenseAccepted"],
        vec!["WelcomeLicenceDlg", "Print", "PushButton", ""],
        vec!["WelcomeLicenceDlg", "Advanced", "PushButton", ""],
        vec!["WelcomeLicenceDlg", "Next", "PushButton", ""],
        vec!["WelcomeLicenceDlg", "Cancel", "PushButton", ""],
        vec!["WelcomeLicenceDlg", "LicenseText", "ScrollableText", ""],
        vec!["WelcomeLicenceDlg", "BottomLine", "Line", ""],
        vec!["WelcomeLicenceDlg", "Title", "Text", ""],
        vec!["WelcomeLicenceDlg", "DescriptionPerMachine", "Text", ""],
        vec!["WelcomeLicenceDlg", "DescriptionPerUser", "Text", ""],
        vec!["OptionsDlg", "BannerBitmap", "Bitmap", ""],
        vec!["OptionsDlg", "PathBox", "CheckBox", P],
        vec!["OptionsDlg", "DesktopBox", "CheckBox", D],
        vec!["OptionsDlg", "Back", "PushButton", ""],
        vec!["OptionsDlg", "Install", "PushButton", ""],
        vec!["OptionsDlg", "InstallNoShield", "PushButton", ""],
        vec!["OptionsDlg", "Next", "PushButton", ""],
        vec!["OptionsDlg", "Cancel", "PushButton", ""],
        vec!["OptionsDlg", "Description", "Text", ""],
        vec!["OptionsDlg", "BottomLine", "Line", ""],
        vec!["OptionsDlg", "Title", "Text", ""],
        vec!["OptionsDlg", "BannerLine", "Line", ""],
    ];
    controls.push(vec!["InstallScopeDlg", "Next", "PushButton", ""]);
    let controls: Vec<&[&str]> = controls.iter().map(|r| r.as_slice()).collect();
    t.insert("Control".into(), table(&["Dialog_", "Control", "Type", "Property"], &controls));
    t.insert("CheckBox".into(), table(&["Property", "Value"], &[&["LicenseAccepted", "1"], &[P, "1"], &[D, "1"]]));
    let np = format!("NOT {P}");
    let nd = format!("NOT {D}");
    let mut ev: Vec<Vec<String>> = Vec::new();
    let mut e = |row: [&str; 5]| ev.push(row.iter().map(|v| v.to_string()).collect());
    e(["WelcomeLicenceDlg", "Print", "DoAction", "WixUIPrintEula_X64", "1"]);
    e(["WelcomeLicenceDlg", "Advanced", "[ViaAdvanced]", "1", "1"]);
    e(["WelcomeLicenceDlg", "Advanced", "NewDialog", "InstallScopeDlg", "1"]);
    e(["WelcomeLicenceDlg", "Next", "[ViaAdvanced]", "{}", "1"]);
    e(["WelcomeLicenceDlg", "Next", "NewDialog", "OptionsDlg", "1"]);
    e(["WelcomeLicenceDlg", "Cancel", "SpawnDialog", "CancelDlg", "1"]);
    e(["OptionsDlg", "Back", "NewDialog", "MaintenanceTypeDlg", "Installed"]);
    e(["OptionsDlg", "Back", "NewDialog", "WelcomeLicenceDlg", "NOT Installed AND NOT ViaAdvanced"]);
    e(["OptionsDlg", "Back", "NewDialog", "InstallScopeDlg", "NOT Installed AND ViaAdvanced AND WixAppFolder = \"WixPerUserFolder\""]);
    e(["OptionsDlg", "Back", "NewDialog", "InstallDirDlg", "NOT Installed AND ViaAdvanced AND WixAppFolder = \"WixPerMachineFolder\""]);
    for button in ["Install", "InstallNoShield"] {
        e(["OptionsDlg", button, "AddLocal", "OnPath", P]);
        e(["OptionsDlg", button, "Remove", "OnPath", &np]);
        e(["OptionsDlg", button, "AddLocal", "OnDesktop", D]);
        e(["OptionsDlg", button, "Remove", "OnDesktop", &nd]);
        e(["OptionsDlg", button, "SpawnWaitDialog", "WaitForCostingDlg", "1 OR CostingComplete = 1"]);
        e(["OptionsDlg", button, "EndDialog", "Return", "OutOfDiskSpace <> 1"]);
        e(["OptionsDlg", button, "SpawnDialog", "OutOfRbDiskDlg", "OutOfDiskSpace = 1 AND OutOfNoRbDiskSpace = 0 AND (PROMPTROLLBACKCOST=\"P\" OR NOT PROMPTROLLBACKCOST)"]);
        e(["OptionsDlg", button, "EndDialog", "Return", "OutOfDiskSpace = 1 AND OutOfNoRbDiskSpace = 0 AND PROMPTROLLBACKCOST=\"D\""]);
        e(["OptionsDlg", button, "EnableRollback", "False", "OutOfDiskSpace = 1 AND OutOfNoRbDiskSpace = 0 AND PROMPTROLLBACKCOST=\"D\""]);
        e(["OptionsDlg", button, "SpawnDialog", "OutOfDiskDlg", "(OutOfDiskSpace = 1 AND OutOfNoRbDiskSpace = 1) OR (OutOfDiskSpace = 1 AND PROMPTROLLBACKCOST=\"F\")"]);
    }
    e(["OptionsDlg", "Next", "AddLocal", "OnPath", P]);
    e(["OptionsDlg", "Next", "Remove", "OnPath", &np]);
    e(["OptionsDlg", "Next", "AddLocal", "OnDesktop", D]);
    e(["OptionsDlg", "Next", "Remove", "OnDesktop", &nd]);
    e(["OptionsDlg", "Next", "NewDialog", "VerifyReadyDlg", "1"]);
    e(["OptionsDlg", "Cancel", "SpawnDialog", "CancelDlg", "1"]);
    e(["InstallScopeDlg", "Back", "NewDialog", "WelcomeLicenceDlg", "1"]);
    e(["InstallScopeDlg", "Next", "NewDialog", "OptionsDlg", "per user"]);
    e(["InstallScopeDlg", "Next", "NewDialog", "InstallDirDlg", "per machine"]);
    e(["InstallDirDlg", "Next", "NewDialog", "OptionsDlg", "valid"]);
    e(["InstallDirDlg", "ChangeFolder", "SpawnDialog", "BrowseDlg", "1"]);
    e(["BrowseDlg", "OK", "EndDialog", "Return", "1"]);
    e(["MaintenanceTypeDlg", "ChangeButton", "NewDialog", "OptionsDlg", "1"]);
    e(["VerifyReadyDlg", "Install", "EndDialog", "Return", "1"]);
    let ev: Vec<Vec<&str>> = ev.iter().map(|r| r.iter().map(String::as_str).collect()).collect();
    let ev: Vec<&[&str]> = ev.iter().map(|r| r.as_slice()).collect();
    t.insert("ControlEvent".into(), table(&["Dialog_", "Control_", "Event", "Argument", "Condition"], &ev));
    t.insert("CustomAction".into(), table(&["Action", "Type", "Source", "Target"], &[&["PathByDefault", "51", P, "1"], &["PathCleared", "51", P, ""], &["DesktopByDefault", "51", D, "1"]]));
    let seq = table(&["Action", "Condition"], &[&["PathByDefault", ""], &["DesktopByDefault", ""], &["WelcomeLicenceDlg", "NOT Installed"], &["MaintenanceWelcomeDlg", "Installed AND NOT RESUME"]]);
    t.insert("InstallUISequence".into(), seq.clone());
    t.insert("InstallExecuteSequence".into(), seq);
    t.insert("Condition".into(), table(&["Feature_", "Level", "Condition"], &[&["OnPath", "2", &np], &["OnDesktop", "2", &nd]]));
    let secure = format!("PRIOR_USER;{P};{D}");
    t.insert("Property".into(), table(&["Property", "Value"], &[&["SecureCustomProperties", &secure], &["ProductName", "Zikaron"]]));
    t
}

fn failed(c: &check::Cell) -> Vec<&'static str> {
    c.facts.iter().filter(|(_, f)| *f == Fact::Yes(false)).map(|(k, _)| *k).collect()
}

#[test]
fn the_options_page_judge_passes_the_wizard_as_it_is_made() {
    let c = check::options_page(&wizard(), P, D);
    assert!(c.ok, "{:?}", failed(&c));
    let mut keys: Vec<&str> = c.facts.iter().map(|(k, _)| *k).collect();
    let n = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), n, "each fact once");
    let fact = |k: &str| c.facts.iter().find(|(x, _)| *x == k).map(|(_, f)| f.clone());
    assert_eq!(fact("page"), Some(Fact::Text("OptionsDlg".into())));
    assert_eq!(fact("firstPage"), Some(Fact::Text("WelcomeLicenceDlg".into())));
    assert_eq!(fact("advancedPagesToThePage"), Some(Fact::List(vec!["InstallScopeDlg".into(), "InstallDirDlg".into()])));
    assert_eq!(fact("pageInstallButtons"), Some(Fact::List(vec!["Install".into(), "InstallNoShield".into()])));
    assert_eq!(fact("firstPageButtonsToThePage"), Some(Fact::List(vec!["Next".into()])));
}

#[test]
fn a_button_that_starts_the_install_on_more_than_one_condition_is_one_button() {
    let mut t = wizard();
    push(&mut t, "ControlEvent", &["OptionsDlg", "Install", "EndDialog", "Return", "UILevel = 2"]);
    push(&mut t, "ControlEvent", &["WelcomeLicenceDlg", "Next", "NewDialog", "OptionsDlg", "ALLUSERS"]);
    let c = check::options_page(&t, P, D);
    assert!(c.ok, "{:?}", failed(&c));
    let fact = |k: &str| c.facts.iter().find(|(x, _)| *x == k).map(|(_, f)| f.clone());
    assert_eq!(fact("pageInstallButtons"), Some(Fact::List(vec!["Install".into(), "InstallNoShield".into()])));
    assert_eq!(fact("firstPageButtonsToThePage"), Some(Fact::List(vec!["Next".into()])));
    push(&mut t, "ControlEvent", &["InstallDirDlg", "Next", "EndDialog", "Return", "a"]);
    push(&mut t, "ControlEvent", &["InstallDirDlg", "Next", "EndDialog", "Return", "b"]);
    let c = check::options_page(&t, P, D);
    assert_eq!(failed(&c), ["noInstallBeforeThePage"]);
    assert_eq!(c.facts.iter().find(|(x, _)| *x == "installWithoutThePage").map(|(_, f)| f.clone()), Some(Fact::List(vec!["InstallDirDlg.Next".into()])));
}

fn edited(f: impl Fn(&mut BTreeMap<String, Table>)) -> Vec<&'static str> {
    let mut t = wizard();
    f(&mut t);
    let c = check::options_page(&t, P, D);
    assert!(!c.ok);
    failed(&c)
}

fn push(t: &mut BTreeMap<String, Table>, name: &str, row: &[&str]) {
    t.get_mut(name).expect("table").rows.push(row.iter().map(|v| v.to_string()).collect());
}

fn drop_row(t: &mut BTreeMap<String, Table>, name: &str, keep: impl Fn(&[String]) -> bool) {
    t.get_mut(name).expect("table").rows.retain(|r| keep(r));
}

#[test]
fn the_options_page_judge_turns_red_on_each_way_the_wizard_could_go_wrong() {
    assert_eq!(edited(|t| push(t, "Control", &["OptionsDlg", "Third", "CheckBox", "OTHER"])), ["exactlyTheTwoCheckBoxes"]);
    assert_eq!(edited(|t| push(t, "Control", &["FeaturesDlg", "Tree", "SelectionTree", "_BrowseProperty"])), ["noFeatureTree"]);
    assert_eq!(edited(|t| push(t, "Control", &["FeaturesDlg", "Box", "CheckBox", P])), ["onlyThisPageSetsThem"]);
    assert_eq!(edited(|t| push(t, "ControlEvent", &["WelcomeLicenceDlg", "Install", "EndDialog", "Return", "1"])), ["noInstallBeforeThePage"]);
    assert_eq!(edited(|t| push(t, "ControlEvent", &["InstallDirDlg", "Next", "EndDialog", "Return", "1"])), ["noInstallBeforeThePage"]);
    assert_eq!(edited(|t| drop_row(t, "ControlEvent", |r| !(r[0] == "WelcomeLicenceDlg" && r[3] == "OptionsDlg"))), ["installLeadsToThePage"]);
    assert_eq!(edited(|t| drop_row(t, "ControlEvent", |r| !(r[3] == "OptionsDlg" && (r[0] == "InstallScopeDlg" || r[0] == "InstallDirDlg")))), ["advancedLeadsToThePage"]);
    assert_eq!(edited(|t| drop_row(t, "ControlEvent", |r| !(r[0] == "OptionsDlg" && r[2] == "EndDialog"))), ["thePageStartsTheInstall", "boxesDriveTheirFeatures"]);
    assert_eq!(edited(|t| drop_row(t, "ControlEvent", |r| !(r[0] == "OptionsDlg" && r[2] == "Remove" && r[3] == "OnDesktop"))), ["boxesDriveTheirFeatures"]);
    assert_eq!(edited(|t| drop_row(t, "Condition", |r| r[0] != "OnPath")), ["boxesDriveTheirFeatures"]);
    assert_eq!(edited(|t| t.get_mut("Condition").expect("c").rows[1][1] = "1".into()), ["boxesDriveTheirFeatures"]);
    assert_eq!(edited(|t| drop_row(t, "InstallExecuteSequence", |r| r[0] != "DesktopByDefault")), ["bothCheckedByDefault"]);
    assert_eq!(edited(|t| t.get_mut("CustomAction").expect("ca").rows[0][3] = "0".into()), ["bothCheckedByDefault"]);
    assert_eq!(edited(|t| push(t, "Property", &[P, "0"])), ["noFixedValue"]);
    assert_eq!(edited(|t| t.get_mut("Property").expect("p").rows[0][1] = "PRIOR_USER".into()), ["bothSecure"]);
    assert_eq!(edited(|t| drop_row(t, "Control", |r| r[3] != P)), ["pageThere", "exactlyTheTwoCheckBoxes", "onlyThisPageSetsThem", "installLeadsToThePage", "advancedLeadsToThePage", "noInstallBeforeThePage", "thePageStartsTheInstall", "boxesDriveTheirFeatures"]);
    assert_eq!(edited(|t| {
        t.remove("CheckBox");
    }), ["tablesRead"]);
}

#[test]
fn the_wizard_pictures_cell_reads_the_two_bitmaps_from_the_package() {
    let icons = root().join(w::ICONS);
    let (dialog, banner) = zikaron_pack::art::wizard(&icons).expect("pictures");
    let ico = vec![0u8, 0, 1, 0, 1, 0];
    let make = |pictures: Vec<(&str, Vec<u8>)>| -> (Vec<u8>, BTreeMap<String, Table>) {
        let mut db = Db::default();
        db.table("Binary", &[("Name", STRING), ("Data", OBJECT)], pictures.iter().map(|(n, _)| vec![s(n), V::N]).collect());
        db.extra = pictures.iter().map(|(n, d)| (msidb::packed(&format!("Binary.{n}")), d.clone())).collect();
        let bytes = db.bytes();
        let t = msidb::read(&bytes, &["Binary"]).expect("read");
        (bytes, t)
    };
    let (bytes, t) = make(vec![(check::DIALOG_PICTURE, dialog.clone()), (check::BANNER_PICTURE, banner.clone()), ("WixUI_Ico_Info", ico.clone())]);
    let c = check::wizard_pictures(&bytes, &t, &icons);
    assert!(c.ok, "{:?}", failed(&c));
    let mut stock = dialog.clone();
    stock[100] ^= 1;
    let (bytes, t) = make(vec![(check::DIALOG_PICTURE, stock), (check::BANNER_PICTURE, banner.clone())]);
    assert_eq!(failed(&check::wizard_pictures(&bytes, &t, &icons)), ["dialogPictureIsOurs"]);
    let (bytes, t) = make(vec![(check::DIALOG_PICTURE, dialog.clone()), (check::BANNER_PICTURE, banner.clone()), ("Extra", banner.clone())]);
    assert_eq!(failed(&check::wizard_pictures(&bytes, &t, &icons)), ["noOtherBitmap"]);
    let (bytes, t) = make(vec![(check::DIALOG_PICTURE, dialog)]);
    assert_eq!(failed(&check::wizard_pictures(&bytes, &t, &icons)), ["bannerPictureIsOurs", "bannerPictureSize"]);
}

fn summary_stream(codepage: i16, template: &str) -> Vec<u8> {
    let mut props: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut cp = 2u32.to_le_bytes().to_vec();
    cp.extend_from_slice(&codepage.to_le_bytes());
    cp.extend_from_slice(&[0, 0]);
    props.push((1, cp));
    let mut t = 30u32.to_le_bytes().to_vec();
    let mut text = template.as_bytes().to_vec();
    text.push(0);
    t.extend_from_slice(&(text.len() as u32).to_le_bytes());
    t.extend_from_slice(&text);
    t.resize(t.len().div_ceil(4) * 4, 0);
    props.push((7, t));
    let mut section = Vec::new();
    let head = 8 + props.len() * 8;
    let mut at = head;
    let mut table = Vec::new();
    let mut body = Vec::new();
    for (pid, v) in &props {
        table.extend_from_slice(&pid.to_le_bytes());
        table.extend_from_slice(&(at as u32).to_le_bytes());
        at += v.len();
        body.extend_from_slice(v);
    }
    section.extend_from_slice(&(at as u32).to_le_bytes());
    section.extend_from_slice(&(props.len() as u32).to_le_bytes());
    section.extend(table);
    section.extend(body);
    let mut out = vec![0xFE, 0xFF, 0, 0, 2, 0, 2, 0];
    out.extend_from_slice(&[0; 16]);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&[0xE0, 0x85, 0x9F, 0xF2, 0xF9, 0x4F, 0x68, 0x10, 0xAB, 0x91, 0x08, 0x00, 0x2B, 0x27, 0xB3, 0xD9]);
    out.extend_from_slice(&48u32.to_le_bytes());
    out.extend(section);
    out
}

const GBK_FUJIA: &[u8] = &[0xB8, 0xBD, 0xBC, 0xD3];

#[test]
fn strings_are_read_by_the_databases_codepage_and_bytes_it_cannot_take_are_shown_not_guessed() {
    let mut db = Db { codepage: 65001, ..Db::default() };
    db.table("Property", &[("Property", STRING), ("Value", STRING)], vec![vec![s("Title"), s("附加任务")]]);
    let bytes = db.bytes();
    assert_eq!(msidb::codepage(&bytes), Ok(65001));
    assert_eq!(msidb::read(&bytes, &["Property"]).expect("read")["Property"].rows[0][1], "附加任务");

    let mut db = Db { codepage: w::CHINESE.codepage, encoded: vec![("附加 PATH".into(), [GBK_FUJIA, b" PATH"].concat())], ..Db::default() };
    db.table("Property", &[("Property", STRING), ("Value", STRING)], vec![vec![s("Title"), s("附加 PATH")]]);
    let bytes = db.bytes();
    assert_eq!(msidb::codepage(&bytes), Ok(w::CHINESE.codepage));
    assert_eq!(msidb::read(&bytes, &["Property"]).expect("read")["Property"].rows[0][1], "\\xB8\\xBD\\xBC\\xD3 PATH");
    assert_eq!(msidb::text(b"Zikaron", w::CHINESE.codepage), "Zikaron");
    assert_eq!(msidb::text("安装".as_bytes(), msidb::UTF8), "安装");
    assert_eq!(msidb::text(&[0xFF, b'a'], msidb::UTF8), "\\xFFa");
}

#[test]
fn the_summary_and_the_storages_of_a_package_are_read() {
    let mut db = Db { codepage: w::CHINESE.codepage, ..Db::default() };
    db.table("Property", &[("Property", STRING), ("Value", STRING)], vec![vec![s("ProductLanguage"), s("2052")]]);
    db.extra.push((msidb::SUMMARY.encode_utf16().collect(), summary_stream(936, "x64;2052")));
    let bytes = db.bytes();
    assert_eq!(msidb::summary(&bytes), Ok(msidb::Summary { codepage: Some(936), template: Some("x64;2052".into()) }));
    assert_eq!(msidb::storages(&bytes), Ok(vec![]));

    let mut db = Db::default();
    db.table("Property", &[("Property", STRING), ("Value", STRING)], vec![vec![s("ProductLanguage"), s("1033")]]);
    db.storages.push(("1033".encode_utf16().collect(), Vec::new()));
    let bytes = db.bytes();
    assert_eq!(msidb::storages(&bytes), Ok(vec!["1033".to_string()]));
    assert!(msidb::summary(&bytes).is_err());
}

fn shown(l: &w::Language) -> (String, String) {
    let wxl = std::fs::read_to_string(root().join(l.localization)).expect("localization");
    let own = check::localization(&wxl);
    let v = |id: &str| own.iter().find(|(k, _)| k == id).map(|(_, v)| v.replace('&', "&amp;").replace('"', "&quot;")).expect(id);
    let mut x = String::from("<Wix><Package><CustomAction Id=\"WixDowngradePrevented\" Error=\"");
    x += &v(check::DOWNGRADE_TEXT);
    x += "\" />\n<UI>\n";
    let mut dialogs: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for (d, c, id) in check::OWN_TEXT {
        dialogs.entry(d).or_default().push((c.to_string(), v(id)));
    }
    for (d, c, english, chinese) in check::STOCK_TEXT {
        let t = if l.id == w::CHINESE.id { chinese } else { english };
        dialogs.entry(d).or_default().push((c.to_string(), t.replace('&', "&amp;")));
    }
    for (d, controls) in dialogs {
        x += &format!("<Dialog Id=\"{d}\" Width=\"370\" Height=\"270\">\n");
        for (c, t) in controls {
            x += &format!("  <Control Id=\"{c}\" Type=\"Text\" Text=\"{t}\" />\n");
        }
        x += "</Dialog>\n";
    }
    x += "</UI></Package></Wix>\n";
    (x, wxl)
}

fn language_tables(product: &str) -> BTreeMap<String, Table> {
    let mut t = BTreeMap::new();
    t.insert("Property".into(), table(&["Property", "Value"], &[&["ProductLanguage", product]]));
    t
}

#[test]
fn the_language_judge_passes_an_english_package_carrying_one_chinese_transform_and_names_each_way_it_could_be_otherwise() {
    let (x, wxl) = shown(&w::BASE);
    let two = msidb::Summary { codepage: Some(1252), template: Some("x64;1033,2052".into()) };
    let zh: Vec<String> = vec!["2052".into()];
    let c = check::wizard_language(&language_tables("1033"), 1252, &two, &zh, &x, &wxl);
    assert!(c.ok, "{:?}", failed(&c));

    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 936, &two, &zh, &x, &wxl)), ["databaseIsTheBase"]);
    let only = msidb::Summary { codepage: Some(936), template: Some("x64;2052".into()) };
    assert_eq!(failed(&check::wizard_language(&language_tables("2052"), 1252, &only, &[], &x, &wxl)), ["summaryIsTheBase", "englishAndChinese", "productLanguageIsTheBase", "oneChineseTransform"]);
    let english = msidb::Summary { codepage: Some(1252), template: Some("x64;1033".into()) };
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &english, &[], &x, &wxl)), ["englishAndChinese", "oneChineseTransform"]);
    let backwards = msidb::Summary { codepage: Some(1252), template: Some("x64;2052,1033".into()) };
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &backwards, &zh, &x, &wxl)), ["englishAndChinese"]);
    let more: Vec<String> = vec!["2052".into(), "1041".into()];
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &two, &more, &x, &wxl)), ["oneChineseTransform"]);
    let (chinese_x, chinese_wxl) = shown(&w::CHINESE);
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &two, &zh, &chinese_x, &wxl)), ["ownTextIsTheWritten", "downgradeTextInThePackage", "stockPagesInThisLanguage"]);
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &two, &zh, &x, &chinese_wxl)), ["stringsAreThisLanguage", "ownTextIsTheWritten", "downgradeTextInThePackage"]);
    let stock = x.replace("Installation Scope", "安装范围");
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &two, &zh, &stock, &wxl)), ["stockPagesInThisLanguage"]);
    let downgrade = x.replace("A newer version", "已安装更新版本");
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &two, &zh, &downgrade, &wxl)), ["downgradeTextInThePackage"]);
    assert_eq!(failed(&check::wizard_language(&language_tables("1033"), 1252, &two, &zh, "", &wxl)), ["ownTextIsTheWritten", "downgradeTextInThePackage", "stockPagesInThisLanguage"]);
}

#[test]
fn the_chinese_wizard_judge_reads_the_chinese_build_and_the_transform_inside_the_package() {
    let (x, wxl) = shown(&w::CHINESE);
    let streams: Vec<(String, Vec<u8>)> = vec![("a".into(), vec![1, 2]), ("b".into(), vec![3])];
    let c = check::chinese_wizard(&language_tables("2052"), 936, &x, &wxl, &Ok(streams.clone()), &Ok(streams.clone()));
    assert!(c.ok, "{:?}", failed(&c));
    let other: Vec<(String, Vec<u8>)> = vec![("a".into(), vec![1, 2]), ("b".into(), vec![4])];
    assert_eq!(failed(&check::chinese_wizard(&language_tables("2052"), 936, &x, &wxl, &Ok(streams.clone()), &Ok(other))), ["transformIsTheOneMade"]);
    assert_eq!(failed(&check::chinese_wizard(&language_tables("2052"), 936, &x, &wxl, &Err("no storage 2052".into()), &Ok(streams.clone()))), ["transformIsTheOneMade"]);
    assert_eq!(failed(&check::chinese_wizard(&language_tables("2052"), 936, &x, &wxl, &Ok(Vec::new()), &Ok(Vec::new()))), ["transformIsTheOneMade"]);
    assert_eq!(failed(&check::chinese_wizard(&language_tables("1033"), 1252, &x, &wxl, &Ok(streams.clone()), &Ok(streams.clone()))), ["databaseIsChinese", "productLanguageIsChinese"]);
    let (english_x, _) = shown(&w::BASE);
    assert_eq!(failed(&check::chinese_wizard(&language_tables("2052"), 936, &english_x, &wxl, &Ok(streams.clone()), &Ok(streams))), ["ownTextIsTheWritten", "downgradeTextInThePackage", "stockPagesInThisLanguage"]);
}

#[test]
fn the_streams_inside_a_storage_are_read_apart_from_the_same_names_at_the_top() {
    let name = |x: &str| -> Vec<u16> { x.encode_utf16().collect() };
    let small = vec![7u8; 100];
    let big: Vec<u8> = (0..5000u32).map(|i| (i % 251) as u8).collect();
    let made = compound(&[(name("_StringPool"), small.clone()), (name("_Big"), big.clone())], &[]);
    let package = compound(&[(name("_StringPool"), vec![1, 2, 3])], &[(name("2052"), vec![(name("_StringPool"), small.clone()), (name("_Big"), big.clone())]), (name("1041"), vec![(name("_StringPool"), vec![9])])]);
    let wanted = vec![("_Big".to_string(), big.clone()), ("_StringPool".to_string(), small.clone())];
    assert_eq!(msidb::top_streams(&made), Ok(wanted.clone()));
    assert_eq!(msidb::storage_streams(&package, "2052"), Ok(wanted));
    assert_eq!(msidb::storage_streams(&package, "1041"), Ok(vec![("_StringPool".to_string(), vec![9])]));
    assert_eq!(msidb::top_streams(&package), Ok(vec![("_StringPool".to_string(), vec![1, 2, 3])]));
    assert_eq!(msidb::storages(&package), Ok(vec!["2052".to_string(), "1041".to_string()]));
    assert!(msidb::storage_streams(&package, "1033").is_err());
}

#[test]
fn an_added_language_is_taken_only_when_the_package_holds_the_transform_made_and_names_both_languages() {
    let name = |x: &str| -> Vec<u16> { x.encode_utf16().collect() };
    let dir = std::env::temp_dir().join(format!("zikaron-pack-added-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    let inside = vec![(name("_StringPool"), vec![1u8, 2]), (name("_Rows"), vec![3u8; 70])];
    let summary = (msidb::SUMMARY.encode_utf16().collect::<Vec<u16>>(), summary_stream(1252, "x64;1033,2052"));
    let transform = dir.join("2052.mst");
    std::fs::write(&transform, compound(&inside, &[])).expect("transform");
    let package = dir.join("p.msi");
    let write = |top: Vec<(Vec<u16>, Vec<u8>)>, storages: Vec<Storage>| std::fs::write(&package, compound(&top, &storages)).expect("package");
    write(vec![summary.clone()], vec![(name("2052"), inside.clone())]);
    assert_eq!(w::added_as_made(&package, "2052", &transform, "x64;1033,2052"), Ok(()));
    assert!(w::added_as_made(&package, "2052", &transform, "x64;1033").expect_err("template").contains("languages"));
    write(vec![summary.clone()], vec![(name("2052"), vec![(name("_StringPool"), vec![1u8, 2])])]);
    assert!(w::added_as_made(&package, "2052", &transform, "x64;1033,2052").expect_err("short").contains("not the one made"));
    write(vec![summary.clone()], vec![(name("2052"), inside.clone()), (name("1041"), Vec::new())]);
    assert!(w::added_as_made(&package, "2052", &transform, "x64;1033,2052").expect_err("two").contains("not only 2052"));
    write(vec![summary], Vec::new());
    assert!(w::added_as_made(&package, "2052", &transform, "x64;1033,2052").expect_err("none").contains("no storage 2052"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_language_an_install_ran_in_is_read_from_its_log_in_either_encoding() {
    let log = "MSI (c) Property(C): ProductLanguage = 1033\r\nPROPERTY CHANGE: Modifying ProductLanguage property.\r\nMSI (s) Property(S): ProductLanguage = 2052\r\n";
    assert_eq!(check::logged_language(log.as_bytes()), "2052");
    let wide: Vec<u8> = log.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    assert_eq!(check::logged_language(&wide), "2052");
    let marked: Vec<u8> = [0xFF, 0xFE].into_iter().chain(wide.iter().copied()).collect();
    assert_eq!(check::logged_language(&marked), "2052");
    assert_eq!(check::logged_language(b"no such line"), "");
}

#[test]
fn the_chinese_strings_are_read_with_their_escapes() {
    let own = check::localization("<WixLocalization><String Id=\"A\" Value=\"上一步(&amp;B)\" />\n<String Id=\"B\" Overridable=\"yes\" Value=\"单击&#x201C;下一步&#8221;\"/></WixLocalization>");
    assert_eq!(own, vec![("A".to_string(), "上一步(&B)".to_string()), ("B".to_string(), "单击\u{201C}下一步\u{201D}".to_string())]);
    assert_eq!(check::control_text("<Dialog Id=\"D\"><Control Id=\"T\" Type=\"Text\"><Text>附加&amp;任务</Text></Control></Dialog>", "D", "T"), Some("附加&任务".to_string()));
    assert_eq!(check::control_text("<Dialog Id=\"D\"><Control Id=\"T\" Text=\"x\" /></Dialog>", "D", "U"), None);
}

#[test]
fn a_failing_cell_names_the_checks_that_broke_and_what_it_read() {
    let mut c = check::Cell::new("englishInstall");
    c.int("exit", 0);
    c.check("installed", true);
    c.text("productLanguage", "");
    c.check("inThisLanguage", false);
    assert_eq!(check::failing(&c), "englishInstall: inThisLanguage [exit 0, productLanguage \"\"]");
}

fn swapped(bytes: &[u8], i: u32, j: u32) -> Vec<u8> {
    let mut out = bytes.to_vec();
    let sector = u32::from_le_bytes(out[0x30..0x34].try_into().expect("four bytes")) as usize;
    let at = |k: u32| 512 + sector * 512 + k as usize * 128;
    let (a, b) = (at(i), at(j));
    let (x, y) = (out[a..a + 128].to_vec(), out[b..b + 128].to_vec());
    out[a..a + 128].copy_from_slice(&y);
    out[b..b + 128].copy_from_slice(&x);
    let count = (0..).take_while(|k| at(*k) + 128 <= out.len() && out[at(*k) + 0x42] != 0).count() as u32;
    for k in 0..count {
        for f in [0x44usize, 0x48, 0x4C] {
            let o = at(k) + f;
            let v = u32::from_le_bytes(out[o..o + 4].try_into().expect("four bytes"));
            let w = if v == i { j } else if v == j { i } else { v };
            out[o..o + 4].copy_from_slice(&w.to_le_bytes());
        }
    }
    out
}

#[test]
fn a_stream_is_taken_by_its_name_among_the_roots_own_even_when_a_storage_lists_the_same_name_first() {
    let name = |x: &str| -> Vec<u16> { x.encode_utf16().collect() };
    let pool = |cp: u16| -> Vec<u8> { [cp.to_le_bytes(), [0, 0]].concat() };
    let made = compound(&[(msidb::stream_name("_StringPool"), pool(1252)), (msidb::packed("Binary.Pic"), vec![1, 2, 3])], &[(name("2052"), vec![(msidb::stream_name("_StringPool"), pool(936)), (msidb::packed("Binary.Pic"), vec![9])])]);
    let first = swapped(&swapped(&made, 1, 4), 2, 5);
    for (tag, bytes) in [("in order", &made), ("a storage's entries listed first", &first)] {
        assert_eq!(msidb::codepage(bytes), Ok(1252), "{tag}: guards the package's own string pool read, not the Chinese transform's; victim: one whose English installer is judged by the Chinese strings");
        assert_eq!(msidb::stream(bytes, "Binary.Pic"), Ok(vec![1, 2, 3]), "{tag}");
        assert_eq!(msidb::storage_streams(bytes, "2052").map(|v| v.len()), Ok(2), "{tag}");
    }
}
