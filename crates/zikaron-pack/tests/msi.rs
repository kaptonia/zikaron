use std::path::{Path, PathBuf};
use zikaron_pack::installcheck as check;
use zikaron_pack::own::WINDOWS;
use zikaron_pack::windows::{self as w, Made};

fn root() -> PathBuf {
    w::plain(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zikaron-pack-msi-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("scratch");
    d
}

#[test]
fn an_installer_takes_three_numbers_within_the_installers_bounds() {
    assert_eq!(w::msi_version("0.2.2"), Ok((0, 2, 2)));
    assert_eq!(w::msi_version("255.255.65535"), Ok((255, 255, 65535)));
    assert_eq!(w::msi_version("0.0.0"), Ok((0, 0, 0)));
    for (bad, form) in [
        ("0.2", "two parts"),
        ("0.1.2-android.2", "a suffix"),
        ("0.2.2+b", "build metadata"),
        ("256.0.0", "first past 255"),
        ("0.256.0", "second past 255"),
        ("0.0.65536", "third past 65535"),
        ("0.0.4294967296", "third past what 32 bits hold"),
        ("+1.2.3", "a sign"),
        ("1..3", "an empty part"),
        ("", "nothing"),
    ] {
        let e = w::msi_version(bad).expect_err(form);
        assert!(e.contains(&format!("{bad:?}")) && e.contains("makes no installer"), "{form}: {e}");
    }
}

#[test]
fn a_small_version_is_written_into_the_installer_as_its_first_three_numbers() {
    for (said, three) in [("0.2.4", (0, 2, 4)), ("0.2.4.1", (0, 2, 4)), ("0.2.4.10", (0, 2, 4)), ("0.2.5.1", (0, 2, 5)), ("255.255.65535.65535", (255, 255, 65535))] {
        assert_eq!(w::msi_version(said), Ok(three), "{said}");
    }
    for (bad, form) in [("0.2.4.1.1", "five parts"), ("0.2.4.", "an empty fourth"), ("0.2.4.x", "a fourth not a number"), ("0.2.4.65536", "fourth past 65535"), ("0.2.4.1-rc", "a suffix"), ("256.0.0.1", "first past 255")] {
        let e = w::msi_version(bad).expect_err(form);
        assert!(e.contains(&format!("{bad:?}")) && e.contains("makes no installer"), "{form}: {e}");
    }
}

#[test]
fn a_small_versions_program_keeps_the_releases_file_number_so_either_installs_over_the_other() {
    let of = |v: &str| w::program_numbers(v).map(|n| (n.file, n.product));
    assert_eq!(of("0.2.4"), Ok(([0, 2, 4, 0], [0, 2, 4, 0])));
    assert_eq!(of("0.2.4.1"), Ok(([0, 2, 4, 0], [0, 2, 4, 1])));
    assert_eq!(of("0.2.4.65535"), Ok(([0, 2, 4, 0], [0, 2, 4, 65535])));
    assert!(of("0.2.4.65536").is_err() && of("0.2").is_err());
}

#[test]
fn a_small_versions_installer_is_named_by_all_four_numbers_and_holds_three() {
    let at = laid("small");
    let out = at.parent().expect("out").to_path_buf();
    let mut versions: Vec<String> = Vec::new();
    let made = w::finish(&root(), &at, &out, "0.2.4.1", &WINDOWS, w::TARGET, true, &mut |s| match s {
        w::Step::Wix(a) => {
            versions.extend(a.iter().filter_map(|x| x.strip_prefix("Version=")).map(str::to_string));
            let o = a.iter().position(|x| x == "-o").map(|i| a[i + 1].clone()).expect("-o");
            std::fs::write(&o, b"made").map_err(|e| e.to_string())
        }
        w::Step::AddLanguage { .. } => Ok(()),
    });
    assert_eq!(made, Ok(Made::Msi(out.join("ZIKARON-0.2.4.1-windows-x86_64.msi"))), "the name the installation check and the update look for");
    assert_eq!(versions, ["0.2.4", "0.2.4"], "both languages");
}

#[test]
fn the_icon_holds_each_png_of_at_most_256_pixels_byte_for_byte() {
    let dir = root().join(w::ICONS);
    let ico = w::icon(&dir).expect("an icon");
    let mut want: Vec<(u32, Vec<u8>)> = std::fs::read_dir(&dir)
        .expect("icons")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".png"))
        .map(|e| std::fs::read(e.path()).expect("png"))
        .filter_map(|b| w::png_side(&b).map(|(s, _)| (s, b)))
        .filter(|(s, _)| *s <= w::ICON_SIDE_MOST)
        .collect();
    want.sort();
    assert!(want.len() >= 2 && want.iter().any(|(s, _)| *s == 256), "the folder holds small icons and a 256");
    assert_eq!(&ico[0..4], &[0, 0, 1, 0], "an icon container");
    assert_eq!(u16::from_le_bytes([ico[4], ico[5]]) as usize, want.len(), "one entry per PNG, the 512 left out");
    for (i, (side, png)) in want.iter().enumerate() {
        let e = &ico[6 + 16 * i..6 + 16 * (i + 1)];
        let edge = if *side == 256 { 0 } else { *side as u8 };
        assert_eq!((e[0], e[1]), (edge, edge), "entry {i}: side {side}");
        assert_eq!(u16::from_le_bytes([e[6], e[7]]), 32);
        let len = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let at = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        assert_eq!(&ico[at..at + len], png.as_slice(), "entry {i}: the PNG as it is, not decoded");
    }
    let odd = scratch("odd");
    std::fs::write(odd.join("a.png"), b"not a png").expect("odd");
    assert!(w::icon(&odd).expect_err("not a PNG").contains("not a PNG"));
    let empty = scratch("empty");
    assert!(w::icon(&empty).expect_err("none").contains("no square PNG"));
    let mut wide = std::fs::read(dir.join("16.png")).expect("16");
    wide[16..20].copy_from_slice(&32u32.to_be_bytes());
    let bent = scratch("wide");
    std::fs::write(bent.join("w.png"), wide).expect("wide");
    assert!(w::icon(&bent).expect_err("not square").contains("not square"));
}

#[test]
fn the_licence_becomes_rtf_with_its_special_and_wide_characters_escaped() {
    let r = w::rtf("MIT {a\\b}\r\nnext\tline\né 中 😀");
    assert!(r.starts_with("{\\rtf1\\ansi") && r.ends_with('}'), "{r}");
    assert!(r.contains("MIT \\{a\\\\b\\}\\par\nnext\\tab line\\par\n"), "{r}");
    assert!(r.contains("\\u233? \\u20013? \\u-10179?\\u-8704?"), "{r}");
    assert_eq!(r.matches('{').count() - r.matches("\\{").count(), r.matches('}').count() - r.matches("\\}").count(), "braces balance");
    let licence = std::fs::read_to_string(root().join("LICENSE")).expect("LICENSE");
    let whole = w::rtf(&licence);
    assert!(whole.is_ascii(), "the converted licence is plain ASCII");
    assert_eq!(whole.matches("\\par\n").count(), licence.replace("\r\n", "\n").matches('\n').count());
}

fn laid(tag: &str) -> PathBuf {
    let d = scratch(tag).join(w::folder_name(&WINDOWS, "0.2.2"));
    std::fs::create_dir_all(&d).expect("laid");
    d
}

#[test]
fn the_installer_build_is_handed_each_of_this_products_values_and_the_one_definition() {
    let at = laid("args");
    let out = at.parent().expect("out").to_path_buf();
    let mut seen: Vec<Vec<String>> = Vec::new();
    let mut added: Vec<(PathBuf, String, PathBuf, String)> = Vec::new();
    let mut pictures: Vec<Vec<u8>> = Vec::new();
    let mut fragments: Vec<String> = Vec::new();
    let made = w::finish(&root(), &at, &out, "0.2.2", &WINDOWS, w::TARGET, true, &mut |s| match s {
        w::Step::Wix(a) => {
            seen.push(a.to_vec());
            if a[0] == "build" {
                fragments.push(std::fs::read_to_string(&a[2]).map_err(|e| e.to_string())?);
                for k in ["DialogBmp=", "BannerBmp="] {
                    let p = a.iter().find_map(|x| x.strip_prefix(k)).ok_or_else(|| k.to_string())?;
                    pictures.push(std::fs::read(p).map_err(|e| e.to_string())?);
                }
            }
            let o = a.iter().position(|x| x == "-o").map(|i| a[i + 1].clone()).expect("-o");
            std::fs::write(&o, b"made").map_err(|e| e.to_string())
        }
        w::Step::AddLanguage { package, storage, transform, template } => {
            added.push((package.to_path_buf(), storage.to_string(), transform.to_path_buf(), template.to_string()));
            Ok(())
        }
    })
    .expect("made");
    let msi = out.join(w::msi_name(&WINDOWS, "0.2.2"));
    assert_eq!(made, Made::Msi(msi.clone()));
    assert_eq!(std::fs::read(&msi).ok(), Some(b"made".to_vec()), "the package made is in the output folder under its name");
    assert_eq!(seen.len(), 3, "the English build, the Chinese build and the transform between them");
    let after = |a: &[String], flag: &str| a.iter().position(|x| x == flag).map(|i| a[i + 1].clone());
    let base = PathBuf::from(after(&seen[0], "-o").expect("-o"));
    assert_eq!(base.file_name(), msi.file_name(), "the English base carries the package's name");
    assert_ne!(base, msi, "the English base is built aside, not in the output folder");
    assert!(!base.exists(), "the base is moved into the output folder once whole");
    let chinese = PathBuf::from(after(&seen[1], "-o").expect("-o"));
    assert_ne!(chinese, msi);
    assert!(!chinese.exists(), "the Chinese build is made for the transform and gone after it");
    let transform = PathBuf::from(after(&seen[2], "-o").expect("-o"));
    assert_eq!(seen[2], ["msi", "transform", "-t", "language", "-o", &transform.display().to_string(), &base.display().to_string(), &chinese.display().to_string()]);
    assert_eq!(added, vec![(base.clone(), w::CHINESE.id.to_string(), transform.clone(), "x64;1033,2052".to_string())]);
    assert!(!transform.exists());
    let defined_of = |a: &[String]| -> Vec<(String, String)> { a.windows(2).filter(|p| p[0] == "-d").filter_map(|p| p[1].split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect() };
    assert_eq!(defined_of(&seen[0]), defined_of(&seen[1]), "both languages are built of the same values, the product code among them");
    for (i, l) in [w::BASE, w::CHINESE].iter().enumerate() {
        let a = &seen[i];
        assert_eq!(a[0], "build");
        assert_eq!(Path::new(&a[1]), root().join(w::DEFINITION));
        assert_eq!((after(a, "-culture").as_deref(), after(a, "-loc").map(PathBuf::from)), (Some(l.culture), Some(root().join(l.localization))));
        assert_eq!((after(a, "-arch").as_deref(), after(a, "-pdbtype").as_deref(), after(a, "-ext").as_deref()), (Some("x64"), Some("none"), Some(w::UI_EXTENSION)));
    }
    let a = &seen[0];
    assert!(root().join(w::DEFINITION).is_file());
    assert_eq!(after(a, "-o").map(PathBuf::from), Some(base.clone()));
    let defined: Vec<(String, String)> = a.windows(2).filter(|p| p[0] == "-d").filter_map(|p| p[1].split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect();
    let value = |k: &str| defined.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
    for (k, v) in [
        ("Product", WINDOWS.product),
        ("Publisher", WINDOWS.publisher),
        ("Folder", WINDOWS.folder),
        ("Menu", WINDOWS.menu),
        ("Registry", WINDOWS.registry),
        ("UpgradeCode", WINDOWS.upgrade),
        ("MenuId", WINDOWS.menu_id),
        ("DesktopId", WINDOWS.desktop_id),
        ("MachinePathId", WINDOWS.machine_path_id),
        ("UserPathId", WINDOWS.user_path_id),
        ("Url", WINDOWS.url),
        ("WindowExe", WINDOWS.window_exe),
        ("CliExe", WINDOWS.cli_exe),
        ("NoticesFile", w::NOTICES),
        ("RecordValue", w::RECORD_VALUE),
        ("PathProperty", w::PATH_PROPERTY),
        ("DesktopProperty", w::DESKTOP_PROPERTY),
        ("PathRecord", w::PATH_RECORD),
        ("DesktopRecord", w::DESKTOP_RECORD),
        ("Version", "0.2.2"),
    ] {
        assert_eq!(value(k), Some(v), "{k}");
    }
    assert_eq!(value("Laid").map(PathBuf::from), Some(at.clone()), "the installer is made of the one laid folder");
    assert!(value("Icon").is_some_and(|p| p.ends_with("icon.ico")) && value("LicenceRtf").is_some_and(|p| p.ends_with("licence.rtf")));
    assert!(!Path::new(value("Icon").unwrap_or("")).exists(), "the icon and the RTF are made for the build and gone after it");
    let (dialog, banner) = zikaron_pack::art::wizard(&root().join(w::ICONS)).expect("pictures");
    assert_eq!(pictures, vec![dialog.clone(), banner.clone(), dialog, banner], "the wizard's two pictures in each language are the ones made from this product's icons");
    let code = value("ProductCode").unwrap_or("");
    assert!(code.len() == 38 && code.starts_with('{') && code.ends_with('}') && code[1..37].chars().all(|c| c == '-' || c.is_ascii_hexdigit()), "{code}");
    assert!(value("DialogBmp").is_some_and(|p| !Path::new(p).exists()) && value("BannerBmp").is_some_and(|p| !Path::new(p).exists()));
    assert_eq!(fragments, vec![w::licence_fragment(&WINDOWS); 2], "both languages install the same licence files");
    for n in WINDOWS.licences {
        assert!(fragments[0].contains(&format!("$(var.Laid)\\{n}.txt")), "{n}");
    }
    assert!(!Path::new(&seen[0][2]).exists(), "the licence fragment is made for the build and gone after it");
    assert!(std::fs::read_to_string(root().join(w::DEFINITION)).expect("definition").contains(&format!("<ComponentGroupRef Id=\"{}\" />", w::LICENCE_GROUP)), "the definition installs the licence group");
    let definition = std::fs::read_to_string(root().join(w::DEFINITION)).expect("definition");
    let mut used: Vec<String> = definition.split("$(var.").skip(1).filter_map(|r| r.split(')').next()).map(str::to_string).collect();
    used.sort();
    used.dedup();
    let mut given: Vec<String> = defined.iter().map(|(k, _)| k.clone()).collect();
    given.sort();
    assert_eq!(used, given, "the definition reads every value handed in and no other");
}

#[test]
fn without_an_installer_wix_is_never_called() {
    let at = laid("none");
    let out = at.parent().expect("out").to_path_buf();
    let mut called = false;
    let made = w::finish(&root(), &at, &out, "0.2.2", &WINDOWS, w::TARGET, false, &mut |_| {
        called = true;
        Ok(())
    });
    assert_eq!(made, Ok(Made::NoMsi));
    assert!(!called);
    let made = w::finish(&root(), &at, &out, "0.2.2-rc.1", &WINDOWS, w::TARGET, true, &mut |_| {
        called = true;
        Ok(())
    });
    assert!(matches!(&made, Ok(Made::Refused(why)) if why.contains("\"0.2.2-rc.1\"")), "{made:?}");
    assert!(!called, "a version the installer cannot take is refused by name before WiX");
    let made = w::finish(&root(), &at, &out, "0.2.2", &WINDOWS, "i686-pc-windows-msvc", true, &mut |_| {
        called = true;
        Ok(())
    });
    assert!(matches!(&made, Ok(Made::Refused(why)) if why.contains("i686-pc-windows-msvc")), "{made:?}");
    assert!(!called, "a target the installer is not for is refused by name before WiX");
    let made = w::finish(&root(), &at, &out, "0.2.2", &WINDOWS, w::TARGET, true, &mut |_| Ok(()));
    assert!(matches!(&made, Err(e) if e.contains("was not made")), "{made:?}");
}

#[test]
fn the_installers_architecture_is_the_targets_and_a_machine_install_goes_to_the_64_bit_programs_folder() {
    assert_eq!(w::wix_arch(w::TARGET), Ok("x64"));
    assert_eq!(w::wix_arch("x86_64-pc-windows-gnu"), Ok("x64"));
    assert_eq!(w::wix_arch("aarch64-pc-windows-msvc"), Ok("arm64"));
    for t in ["i686-pc-windows-msvc", "thumbv7a-pc-windows-msvc", ""] {
        assert!(w::wix_arch(t).is_err(), "{t}");
    }
    let definition = std::fs::read_to_string(root().join(w::DEFINITION)).expect("definition");
    assert!(definition.contains(r#"<StandardDirectory Id="ProgramFiles64Folder">"#));
    let set = definition.lines().find(|l| l.contains(r#"<CustomAction Id="SetMachineFolderDefault""#)).expect("the per-machine folder is set by the definition");
    assert!(set.contains(r#"Value="[ProgramFiles64Folder][ApplicationFolderName]""#), "{set}");
    for step in [r#"<Custom Action="SetMachineFolderDefault" After="SetUserFolderDefault" />"#, r#"<Custom Action="SetMachineFolder" After="SetUserFolder""#] {
        assert_eq!(definition.matches(step).count(), 2, "{step} in both sequences");
    }
    assert!(!definition.contains("[ProgramFilesFolder]"));
}

#[test]
fn the_check_builds_one_version_above_and_one_below() {
    assert_eq!(check::around((0, 2, 2)), Ok(((0, 2, 3), (0, 2, 1))));
    assert_eq!(check::around((0, 3, 0)), Ok(((0, 3, 1), (0, 2, 0))));
    assert_eq!(check::around((1, 0, 0)), Ok(((1, 0, 1), (0, 0, 0))));
    assert_eq!(check::around((0, 2, 65535)), Ok(((0, 3, 0), (0, 2, 65534))));
    assert!(check::around((0, 0, 0)).is_err());
    assert!(check::around((255, 255, 65535)).is_err());
}

#[test]
fn the_systems_answers_are_read_as_they_are_written() {
    let said = "\r\nHKEY_LOCAL_MACHINE\\Software\\Kaptonia\\Zikaron\r\n    InstallDir    REG_SZ    C:\\Program Files\\Zikaron\\\r\n    OnPath    REG_DWORD    0x1\r\n\r\n";
    assert_eq!(check::reg_value(said, "InstallDir").as_deref(), Some("C:\\Program Files\\Zikaron\\"));
    assert_eq!(check::reg_value(said, "OnPath").as_deref(), Some("0x1"));
    assert_eq!(check::reg_value(said, "Missing"), None);
    let arp = "HKEY_LOCAL_MACHINE\\X\\Uninstall\\{A}\n    DisplayName    REG_SZ    Zikaron\n    DisplayVersion    REG_SZ    0.2.3\n\nHKEY_LOCAL_MACHINE\\X\\Uninstall\\{B}\n    DisplayName    REG_SZ    Other App\n";
    let rows = check::arp_rows(arp);
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].1.as_str(), rows[0].2.as_str()), ("Zikaron", "0.2.3"));
    assert_eq!((rows[1].1.as_str(), rows[1].2.as_str()), ("Other App", ""));
    let var = |k: &str| (k == "SystemRoot").then(|| "C:\\Windows".to_string());
    assert_eq!(check::expand("%SystemRoot%\\system32;%NOPE%;50%", &var), "C:\\Windows\\system32;%NOPE%;50%");
    assert!(check::on_path("C:\\a;C:\\Program Files\\Zikaron\\;", "c:\\program files\\zikaron"));
    assert!(!check::on_path("C:\\a;C:\\Program Files\\Zikaron2", "C:\\Program Files\\Zikaron"));
    assert!(!check::same_dir("", ""), "an empty record names no folder");
    let mut c = check::Cell::new("one");
    c.text("path", "C:\\x \"y\"");
    c.list("files", vec!["a".into()]);
    c.check("holds", false);
    assert_eq!(check::json(&[c]), "{\"cells\":[{\"name\":\"one\",\"ok\":false,\"facts\":{\"path\":\"C:\\\\x \\\"y\\\"\",\"files\":[\"a\"],\"holds\":false}}],\"ok\":false}\n");
}

fn link(ids: Option<&[u8]>, info: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; 0x4C];
    b[0..4].copy_from_slice(&0x4Cu32.to_le_bytes());
    b[0x14..0x18].copy_from_slice(&(u32::from(ids.is_some()) | 2).to_le_bytes());
    if let Some(ids) = ids {
        b.extend_from_slice(&u16::try_from(ids.len()).expect("short").to_le_bytes());
        b.extend_from_slice(ids);
    }
    b.extend_from_slice(info);
    b
}

fn info(header: u32, narrow: &str, wide: Option<&str>) -> Vec<u8> {
    let mut tail: Vec<u8> = Vec::new();
    let base = header;
    tail.extend_from_slice(narrow.as_bytes());
    tail.push(0);
    let suffix = header + u32::try_from(tail.len()).expect("short");
    tail.push(0);
    let (mut wide_base, mut wide_suffix) = (0, 0);
    if let Some(w) = wide {
        wide_base = header + u32::try_from(tail.len()).expect("short");
        tail.extend(w.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        wide_suffix = header + u32::try_from(tail.len()).expect("short");
        tail.extend_from_slice(&[0, 0]);
    }
    let mut fields = vec![0, header, 1, 0, base, 0, suffix];
    if header >= 0x24 {
        fields.extend([wide_base, wide_suffix]);
    }
    fields[0] = header + u32::try_from(tail.len()).expect("short");
    let mut b: Vec<u8> = fields.iter().flat_map(|f| f.to_le_bytes()).collect();
    b.extend_from_slice(&tail);
    b
}

#[test]
fn a_shortcut_is_read_to_the_program_it_opens() {
    let wide = "C:\\Users\\李\\AppData\\Local\\Programs\\Zikaron\\zikaron-desk.exe";
    let unicode = link(Some(&[7, 0, 1, 2, 3]), &info(0x24, "C:\\Users\\?\\zikaron-desk.exe", Some(wide)));
    assert_eq!(check::lnk_target(&unicode).as_deref(), Some(wide), "the wide path is read where the link carries one");
    let narrow = "C:\\Program Files\\Zikaron\\zikaron-desk.exe";
    assert_eq!(check::lnk_target(&link(None, &info(0x1C, narrow, None))).as_deref(), Some(narrow));
    let mut no_info = link(None, &info(0x1C, narrow, None));
    no_info[0x14..0x18].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(check::lnk_target(&no_info), None, "a link without its target's path names none");
    for cut in [0, 0x20, 0x4C, unicode.len() - 3] {
        assert_eq!(check::lnk_target(&unicode[..cut]), None, "cut at {cut}");
    }
    let mut other = unicode.clone();
    other[0] = 0x4D;
    assert_eq!(check::lnk_target(&other), None, "not a shortcut");
}

#[test]
fn the_check_installs_nothing_off_windows() {
    if cfg!(windows) {
        return;
    }
    let out = scratch("off");
    let e = check::run(&root(), &out, &out, &WINDOWS).expect_err("not here");
    assert!(e.contains("Windows only"), "{e}");
}

#[test]
fn the_data_folder_kept_through_removal_is_the_one_the_platform_keeps_data_in() {
    let platform = std::fs::read_to_string(root().join("crates/zikaron-os/src/windows.rs")).expect("platform");
    let named = platform.lines().find_map(|l| l.trim().strip_prefix("const APP_FOLDER: &str = \"").and_then(|r| r.strip_suffix("\";"))).expect("the platform's data folder");
    assert_eq!(named, WINDOWS.data);
}

const STOCK_STRINGS: &[&str] = &[
    "AdvancedWelcomeEulaDlgAdvanced",
    "AdvancedWelcomeEulaDlgBannerBitmap",
    "AdvancedWelcomeEulaDlgInstall",
    "AdvancedWelcomeEulaDlgTitle",
    "AdvancedWelcomeEulaDlg_Title",
    "Advanced_Font_Bigger_Size",
    "Advanced_Font_Emphasized_Size",
    "Advanced_Font_FaceName",
    "Advanced_Font_Normal_Size",
    "Advanced_Font_Title_Size",
    "InstallScopeDlgBannerBitmap",
    "InstallScopeDlg_Title",
    "WelcomeEulaDlgLicenseAcceptedCheckBox",
    "WixUIBack",
    "WixUICancel",
    "WixUINext",
    "WixUIPrint",
];

#[test]
fn the_wizard_is_written_in_english_and_in_chinese_and_every_sentence_of_the_definition_comes_from_the_strings() {
    use zikaron_pack::installcheck::{localization, OWN_TEXT, DOWNGRADE_TEXT};
    let english = localization(&std::fs::read_to_string(root().join(w::BASE.localization)).expect("english"));
    let ids_of = |l: &w::Language| {
        let wxl = std::fs::read_to_string(root().join(l.localization)).expect("localization");
        assert!(wxl.contains(&format!("Culture=\"{}\"", l.culture)) && wxl.contains(&format!("Codepage=\"{}\"", l.codepage)), "{}", l.culture);
        let mut ids: Vec<String> = localization(&wxl).into_iter().map(|(k, _)| k).collect();
        ids.sort();
        ids
    };
    assert_eq!(ids_of(&w::BASE), ids_of(&w::CHINESE), "both languages write the same sentences");
    for (id, v) in &english {
        assert!(v.is_ascii() && !v.is_empty(), "{id} is English: {v}");
    }
    let own = localization(&std::fs::read_to_string(root().join(w::CHINESE.localization)).expect("chinese"));
    let definition = std::fs::read_to_string(root().join(w::DEFINITION)).expect("definition");
    let mut used: Vec<String> = definition.split("!(loc.").skip(1).filter_map(|r| r.split(')').next()).map(str::to_string).collect();
    used.sort();
    used.dedup();
    for id in &used {
        let ours = own.iter().any(|(k, _)| k == id);
        assert!(ours || STOCK_STRINGS.contains(&id.as_str()), "{id} is neither ours nor the interface's");
    }
    for (_, _, id) in OWN_TEXT.iter() {
        assert!(used.iter().any(|u| u == id), "{id} is shown");
    }
    assert!(used.iter().any(|u| u == DOWNGRADE_TEXT));
    let ids: Vec<&str> = own.iter().map(|(k, _)| k.as_str()).collect();
    for id in &ids {
        assert!(used.iter().any(|u| u == id), "{id} is written and not used");
    }
    for (id, v) in &own {
        assert!(v.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)), "{id} is Chinese: {v}");
        assert!(english.iter().any(|(k, e)| k == id && e != v), "{id} has its own English");
    }
    for attr in ["Text=\"", "Title=\"", "Description=\"", "DowngradeErrorMessage=\""] {
        for v in definition.split(attr).skip(1).filter_map(|r| r.split('"').next()) {
            assert!(v.starts_with("!(loc.") || v.starts_with("$(var.") || v.starts_with("[") || v.is_empty(), "{attr}{v} is written in the definition, not taken from the strings");
        }
    }
}

const WIXUI: &[(&str, &str, &str)] = &[
    ("AdvancedWelcomeEulaDlg.wxs", "Dialog", "AdvancedWelcomeEulaDlg"),
    ("BrowseDlg.wxs", "Dialog", "BrowseDlg"),
    ("CancelDlg.wxs", "Dialog", "CancelDlg"),
    ("Common.wxs", "Binary", "WixUI_Bmp_Banner"),
    ("Common.wxs", "Binary", "WixUI_Bmp_Dialog"),
    ("Common.wxs", "Binary", "WixUI_Bmp_New"),
    ("Common.wxs", "Binary", "WixUI_Bmp_Up"),
    ("Common.wxs", "Binary", "WixUI_Ico_Exclam"),
    ("Common.wxs", "Binary", "WixUI_Ico_Info"),
    ("Common.wxs", "UI", "WixUI_Common"),
    ("Common.wxs", "UI", "WixUI_Common_A64"),
    ("Common.wxs", "UI", "WixUI_Common_X64"),
    ("Common.wxs", "UI", "WixUI_Common_X86"),
    ("Common.wxs", "WixVariable", "WixUICostingPopupOptOut"),
    ("Common_Platform.wxi", "Binary", "WixUiCa_A32"),
    ("Common_Platform.wxi", "Binary", "WixUiCa_A64"),
    ("Common_Platform.wxi", "Binary", "WixUiCa_X64"),
    ("Common_Platform.wxi", "Binary", "WixUiCa_X86"),
    ("Common_Platform.wxi", "CustomAction", "WixUIPrintEula_A32"),
    ("Common_Platform.wxi", "CustomAction", "WixUIPrintEula_A64"),
    ("Common_Platform.wxi", "CustomAction", "WixUIPrintEula_X64"),
    ("Common_Platform.wxi", "CustomAction", "WixUIPrintEula_X86"),
    ("Common_Platform.wxi", "CustomAction", "WixUIValidatePath_A32"),
    ("Common_Platform.wxi", "CustomAction", "WixUIValidatePath_A64"),
    ("Common_Platform.wxi", "CustomAction", "WixUIValidatePath_X64"),
    ("Common_Platform.wxi", "CustomAction", "WixUIValidatePath_X86"),
    ("CustomizeDlg.wxs", "Dialog", "CustomizeDlg"),
    ("DiskCostDlg.wxs", "Dialog", "DiskCostDlg"),
    ("ErrorDlg.wxs", "Dialog", "ErrorDlg"),
    ("ErrorDlg.wxs", "Property", "ErrorDialog"),
    ("ErrorProgressText.wxs", "UI", "WixUI_ErrorProgressText"),
    ("ExitDialog.wxs", "Dialog", "ExitDialog"),
    ("FatalError.wxs", "Dialog", "FatalError"),
    ("FeaturesDlg.wxs", "Dialog", "FeaturesDlg"),
    ("FilesInUse.wxs", "Dialog", "FilesInUse"),
    ("InstallDirDlg.wxs", "Dialog", "InstallDirDlg"),
    ("InstallScopeDlg.wxs", "Dialog", "InstallScopeDlg"),
    ("InvalidDirDlg.wxs", "Dialog", "InvalidDirDlg"),
    ("LicenseAgreementDlg.wxs", "Dialog", "LicenseAgreementDlg"),
    ("MaintenanceTypeDlg.wxs", "Dialog", "MaintenanceTypeDlg"),
    ("MaintenanceTypeDlg.wxs", "Property", "BURNMSIMODIFY"),
    ("MaintenanceTypeDlg.wxs", "Property", "BURNMSIREPAIR"),
    ("MaintenanceTypeDlg.wxs", "Property", "BURNMSIUNINSTALL"),
    ("MaintenanceWelcomeDlg.wxs", "Dialog", "MaintenanceWelcomeDlg"),
    ("MsiRMFilesInUse.wxs", "Dialog", "MsiRMFilesInUse"),
    ("MsiRMFilesInUse.wxs", "Property", "WixUIRMOption"),
    ("OutOfDiskDlg.wxs", "Dialog", "OutOfDiskDlg"),
    ("OutOfRbDiskDlg.wxs", "Dialog", "OutOfRbDiskDlg"),
    ("PrepareDlg.wxs", "Dialog", "PrepareDlg"),
    ("ProgressDlg.wxs", "Dialog", "ProgressDlg"),
    ("ResumeDlg.wxs", "Dialog", "ResumeDlg"),
    ("SetupTypeDlg.wxs", "Dialog", "SetupTypeDlg"),
    ("UserExit.wxs", "Dialog", "UserExit"),
    ("VerifyReadyDlg.wxs", "Dialog", "VerifyReadyDlg"),
    ("WaitForCostingDlg.wxs", "Dialog", "WaitForCostingDlg"),
    ("WelcomeDlg.wxs", "Dialog", "WelcomeDlg"),
    ("WelcomeEulaDlg.wxs", "Dialog", "WelcomeEulaDlg"),
    ("WixUI_Advanced.wxs", "CustomAction", "WixSetDefaultPerMachineFolder"),
    ("WixUI_Advanced.wxs", "CustomAction", "WixSetDefaultPerUserFolder"),
    ("WixUI_Advanced.wxs", "CustomAction", "WixSetPerMachineFolder"),
    ("WixUI_Advanced.wxs", "CustomAction", "WixSetPerUserFolder"),
    ("WixUI_Advanced.wxs", "Property", "DefaultUIFont"),
    ("WixUI_Advanced.wxs", "Property", "WIXUI_INSTALLDIR"),
    ("WixUI_Advanced.wxs", "TextStyle", "WixUI_Font_Bigger"),
    ("WixUI_Advanced.wxs", "TextStyle", "WixUI_Font_Emphasized"),
    ("WixUI_Advanced.wxs", "TextStyle", "WixUI_Font_Normal"),
    ("WixUI_Advanced.wxs", "TextStyle", "WixUI_Font_Title"),
    ("WixUI_Advanced.wxs", "UI", "WixUI_Advanced"),
    ("WixUI_Advanced.wxs", "UI", "WixUI_Advanced_A64"),
    ("WixUI_Advanced.wxs", "UI", "WixUI_Advanced_X64"),
    ("WixUI_Advanced.wxs", "UI", "WixUI_Advanced_X86"),
    ("WixUI_Advanced.wxs", "WixVariable", "WixUISupportPerMachine"),
    ("WixUI_Advanced.wxs", "WixVariable", "WixUISupportPerUser"),
    ("WixUI_FeatureTree.wxs", "Property", "DefaultUIFont"),
    ("WixUI_FeatureTree.wxs", "TextStyle", "WixUI_Font_Bigger"),
    ("WixUI_FeatureTree.wxs", "TextStyle", "WixUI_Font_Normal"),
    ("WixUI_FeatureTree.wxs", "TextStyle", "WixUI_Font_Title"),
    ("WixUI_FeatureTree.wxs", "UI", "WixUI_FeatureTree"),
    ("WixUI_FeatureTree.wxs", "UI", "WixUI_FeatureTree_A64"),
    ("WixUI_FeatureTree.wxs", "UI", "WixUI_FeatureTree_X64"),
    ("WixUI_FeatureTree.wxs", "UI", "WixUI_FeatureTree_X86"),
    ("WixUI_InstallDir.wxs", "Property", "ARPNOMODIFY"),
    ("WixUI_InstallDir.wxs", "Property", "DefaultUIFont"),
    ("WixUI_InstallDir.wxs", "TextStyle", "WixUI_Font_Bigger"),
    ("WixUI_InstallDir.wxs", "TextStyle", "WixUI_Font_Normal"),
    ("WixUI_InstallDir.wxs", "TextStyle", "WixUI_Font_Title"),
    ("WixUI_InstallDir.wxs", "UI", "WixUI_InstallDir"),
    ("WixUI_InstallDir.wxs", "UI", "WixUI_InstallDir_A64"),
    ("WixUI_InstallDir.wxs", "UI", "WixUI_InstallDir_X64"),
    ("WixUI_InstallDir.wxs", "UI", "WixUI_InstallDir_X86"),
    ("WixUI_Minimal.wxs", "Property", "ARPNOMODIFY"),
    ("WixUI_Minimal.wxs", "Property", "DefaultUIFont"),
    ("WixUI_Minimal.wxs", "TextStyle", "WixUI_Font_Bigger"),
    ("WixUI_Minimal.wxs", "TextStyle", "WixUI_Font_Normal"),
    ("WixUI_Minimal.wxs", "TextStyle", "WixUI_Font_Title"),
    ("WixUI_Minimal.wxs", "UI", "WixUI_Minimal"),
    ("WixUI_Minimal.wxs", "UI", "WixUI_Minimal_A64"),
    ("WixUI_Minimal.wxs", "UI", "WixUI_Minimal_X64"),
    ("WixUI_Minimal.wxs", "UI", "WixUI_Minimal_X86"),
    ("WixUI_Mondo.wxs", "Property", "DefaultUIFont"),
    ("WixUI_Mondo.wxs", "TextStyle", "WixUI_Font_Bigger"),
    ("WixUI_Mondo.wxs", "TextStyle", "WixUI_Font_Normal"),
    ("WixUI_Mondo.wxs", "TextStyle", "WixUI_Font_Title"),
    ("WixUI_Mondo.wxs", "UI", "WixUI_Mondo"),
    ("WixUI_Mondo.wxs", "UI", "WixUI_Mondo_A64"),
    ("WixUI_Mondo.wxs", "UI", "WixUI_Mondo_X64"),
    ("WixUI_Mondo.wxs", "UI", "WixUI_Mondo_X86"),
];

const READ_BY_THE_STOCK_PAGES: &[(&str, &str)] = &[
    ("Property", "DefaultUIFont"),
    ("Property", "WIXUI_INSTALLDIR"),
    ("TextStyle", "WixUI_Font_Bigger"),
    ("TextStyle", "WixUI_Font_Emphasized"),
    ("TextStyle", "WixUI_Font_Normal"),
    ("TextStyle", "WixUI_Font_Title"),
    ("WixVariable", "WixUISupportPerMachine"),
    ("WixVariable", "WixUISupportPerUser"),
];

fn heads(xml: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out = Vec::new();
    for chunk in xml.split('<').skip(1) {
        let Some(end) = chunk.find('>') else { continue };
        let head = chunk[..end].trim_end_matches('/');
        let mut parts = head.splitn(2, char::is_whitespace);
        let tag = parts.next().unwrap_or("").to_string();
        if tag.starts_with(['/', '!', '?']) {
            continue;
        }
        let mut attrs = Vec::new();
        let mut rest = parts.next().unwrap_or("");
        while let Some(eq) = rest.find('=') {
            let name = rest[..eq].trim().to_string();
            let after = &rest[eq + 1..];
            let Some(q) = after.chars().next() else { break };
            let Some(close) = after[1..].find(q) else { break };
            attrs.push((name, after[1..1 + close].to_string()));
            rest = &after[close + 2..];
        }
        out.push((tag, attrs));
    }
    out
}

fn defined_and_referenced(definition: &str) -> (Vec<(String, String)>, Vec<String>) {
    let resolved = definition.replace("$(var.PathProperty)", w::PATH_PROPERTY).replace("$(var.DesktopProperty)", w::DESKTOP_PROPERTY).replace("$(sys.BUILDARCHSHORT)", "X64");
    let mut defined = Vec::new();
    let mut referenced = Vec::new();
    for (tag, attrs) in heads(&resolved) {
        let a = |k: &str| attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        match tag.as_str() {
            "Property" | "CustomAction" | "TextStyle" | "WixVariable" | "Dialog" | "UI" | "Binary" | "Icon" => {
                if let Some(id) = a("Id") {
                    defined.push((tag.clone(), id));
                }
            }
            "SetProperty" => defined.extend(a("Action").map(|id| ("CustomAction".to_string(), id))),
            "DialogRef" | "UIRef" | "PropertyRef" | "CustomActionRef" | "BinaryRef" => referenced.extend(a("Id")),
            "Custom" => referenced.extend(a("Action")),
            "Show" => referenced.extend(a("Dialog")),
            "Publish" => {
                referenced.extend(a("Dialog"));
                if matches!(a("Event").as_deref(), Some("DoAction" | "NewDialog" | "SpawnDialog" | "SpawnWaitDialog")) {
                    referenced.extend(a("Value"));
                }
            }
            "RadioButtonGroup" => referenced.extend(a("Property")),
            _ => {}
        }
        if tag == "Control" {
            referenced.extend(a("CheckBoxPropertyRef"));
        }
        if matches!(tag.as_str(), "Custom" | "Show" | "SetProperty") {
            referenced.extend(a("Before"));
            referenced.extend(a("After"));
        }
    }
    (defined, referenced)
}

#[test]
fn the_definition_takes_no_name_a_stock_wizard_defines_and_reaches_into_none_of_them() {
    let definition = std::fs::read_to_string(root().join(w::DEFINITION)).expect("definition");
    let (defined, referenced) = defined_and_referenced(&definition);
    let mut shared: Vec<(&str, &str)> = defined.iter().filter(|(t, id)| WIXUI.iter().any(|(_, k, x)| k == t && x == id)).map(|(t, id)| (t.as_str(), id.as_str())).collect();
    shared.sort();
    shared.dedup();
    assert_eq!(shared, READ_BY_THE_STOCK_PAGES, "a name the definition shares with the interface library");
    let in_a_wizard = |id: &str| WIXUI.iter().any(|(f, _, x)| f.starts_with("WixUI_") && *x == id);
    let reaching: Vec<&String> = referenced.iter().filter(|r| in_a_wizard(r)).collect();
    assert!(reaching.is_empty(), "the definition refers to what a stock wizard defines, which links that wizard in: {reaching:?}");
    let to_shared: Vec<&String> = referenced.iter().filter(|r| READ_BY_THE_STOCK_PAGES.iter().any(|(_, x)| x == r)).collect();
    assert!(to_shared.is_empty(), "a shared name is referred to, which links every section defining it: {to_shared:?}");
    assert!(defined.iter().any(|(t, id)| t == "CustomAction" && id == "SetMachineFolderDefault"));
    assert!(referenced.iter().any(|r| r == "WixUIPrintEula_X64") && referenced.iter().any(|r| r == "InstallScopeDlg"));
    for (file, _, id) in WIXUI {
        if !file.starts_with("WixUI_") {
            assert!(!in_a_wizard(id) || READ_BY_THE_STOCK_PAGES.iter().any(|(_, x)| x == id), "{id}");
        }
    }
}

#[test]
fn the_name_check_reads_what_it_should() {
    let (defined, referenced) = defined_and_referenced(r#"<UI Id="Wizard"><CustomAction Id="WixSetPerUserFolder" Property="A" Value="[B]" /><Custom Action="WixSetPerUserFolder" After="AppSearch" /><Publish Dialog="InstallDirDlg" Control="Next" Event="DoAction" Value="WixUIValidatePath_$(sys.BUILDARCHSHORT)" /><Publish Event="NewDialog" Value="OptionsDlg" /><Publish Property="X" Value="WixUI_Font_Normal" /><Property Id="$(var.PathProperty)" Secure="yes" /><Control Id="C" Type="CheckBox" CheckBoxPropertyRef="DefaultUIFont" /><SetProperty Action="P" Id="Q" Value="1" After="CostFinalize" Sequence="both" /></UI>"#);
    assert_eq!(defined, vec![("UI".to_string(), "Wizard".to_string()), ("CustomAction".into(), "WixSetPerUserFolder".into()), ("Property".into(), w::PATH_PROPERTY.into()), ("CustomAction".into(), "P".into())]);
    assert_eq!(referenced, vec!["WixSetPerUserFolder", "AppSearch", "InstallDirDlg", "WixUIValidatePath_X64", "OptionsDlg", "DefaultUIFont", "CostFinalize"]);
}

#[test]
fn an_installer_build_that_fails_after_the_base_leaves_no_package_under_the_products_name() {
    for (tag, fails) in [("transform", true), ("embed", false)] {
        for older in [false, true] {
            let at = laid(&format!("fails-{tag}-{older}"));
            let out = at.parent().expect("out").to_path_buf();
            let msi = out.join(w::msi_name(&WINDOWS, "0.2.2"));
            if older {
                std::fs::write(&msi, b"an older build").expect("an older package");
            }
            let got = w::finish(&root(), &at, &out, "0.2.2", &WINDOWS, w::TARGET, true, &mut |s| match s {
                w::Step::Wix(a) if fails && a[0] == "msi" => Err("the transform failed".to_string()),
                w::Step::Wix(a) => {
                    let o = a.iter().position(|x| x == "-o").map(|i| a[i + 1].clone()).expect("-o");
                    std::fs::write(&o, b"made").map_err(|e| e.to_string())
                }
                w::Step::AddLanguage { .. } if !fails => Err("the language was not added".to_string()),
                w::Step::AddLanguage { .. } => Ok(()),
            });
            assert!(got.is_err(), "{tag} {older}: {got:?}");
            assert!(!msi.exists(), "{tag}, an older one there {older}: guards no package left under the product's name when a later step fails; victim: one who ships the half-made package");
            let left: Vec<String> = std::fs::read_dir(&out).expect("out").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".msi")).collect();
            assert!(left.is_empty(), "{tag} {older}: {left:?}");
        }
    }
    let at = laid("over-older");
    let out = at.parent().expect("out").to_path_buf();
    let msi = out.join(w::msi_name(&WINDOWS, "0.2.2"));
    std::fs::write(&msi, b"an older build").expect("an older package");
    let made = w::finish(&root(), &at, &out, "0.2.2", &WINDOWS, w::TARGET, true, &mut |s| match s {
        w::Step::Wix(a) => {
            let o = a.iter().position(|x| x == "-o").map(|i| a[i + 1].clone()).expect("-o");
            std::fs::write(&o, b"made").map_err(|e| e.to_string())
        }
        w::Step::AddLanguage { .. } => Ok(()),
    });
    assert_eq!(made, Ok(Made::Msi(msi.clone())));
    assert_eq!(std::fs::read(&msi).ok(), Some(b"made".to_vec()), "an older package of the same name is replaced once the new one is whole");
}

fn licence_root(tag: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let d = scratch(tag);
    for (n, b) in files {
        std::fs::write(d.join(n), b).expect("licence file");
    }
    d
}

#[test]
fn one_licence_file_makes_the_page_and_the_package_file_of_before() {
    let licence = std::fs::read_to_string(root().join("LICENSE")).expect("LICENSE");
    let parts = zikaron_pack::notices::own_licences(&root(), &["LICENSE"]).expect("read");
    let page = zikaron_pack::notices::own_licence_page(&parts);
    assert_eq!(page, licence, "one file is the page as it is");
    assert_eq!(w::rtf(&page), w::rtf(&licence), "the installer's licence page is the one made from LICENSE alone");
    let into = scratch("one-licence");
    let laid = zikaron_pack::notices::lay_own_licences(&root(), &["LICENSE"], &into).expect("laid");
    assert_eq!(laid, vec![into.join("LICENSE.txt")], "the one file the package held before, under its name of before");
    assert_eq!(std::fs::read(&laid[0]).ok(), std::fs::read(root().join("LICENSE")).ok());
}

#[test]
fn the_products_licence_files_are_carried_whole_in_its_order() {
    let names = zikaron_pack::own::LICENCES;
    assert_eq!(names, &["LICENSE-NOTICE", "LICENSE", "LICENSE-CC0"]);
    assert_eq!(WINDOWS.licences, names, "the installer reads the product's one list");
    let parts = zikaron_pack::notices::own_licences(&root(), names).expect("every named file is there");
    let page = zikaron_pack::notices::own_licence_page(&parts);
    let mut from = 0;
    for n in names {
        let text = std::fs::read_to_string(root().join(n)).expect("file");
        let at = page[from..].find(&text).map(|i| i + from).unwrap_or_else(|| panic!("{n} is on the page after the one before it"));
        from = at + text.len();
    }
    assert_eq!(page.matches(zikaron_pack::notices::OWN_SEPARATOR).count(), names.len() - 1, "one line between each two");
    let r = w::rtf(&page);
    assert!(r.is_ascii(), "the Chinese of the notice goes into the page escaped");
    assert!(r.contains("\\u20961?"), "凡 is carried");
    let into = scratch("three-licences");
    let laid = zikaron_pack::notices::lay_own_licences(&root(), names, &into).expect("laid");
    assert_eq!(laid.len(), names.len());
    for (n, at) in names.iter().zip(&laid) {
        assert_eq!(at.file_name().and_then(|x| x.to_str()), Some(format!("{n}.txt").as_str()));
        assert_eq!(std::fs::read(at).ok(), std::fs::read(root().join(n)).ok(), "{n} byte for byte");
    }
}

#[test]
fn a_named_licence_file_missing_stops_the_package_and_is_named() {
    let d = licence_root("licence-missing", &[("LICENSE", b"MIT\n")]);
    let said = zikaron_pack::notices::own_licences(&d, &["LICENSE-NOTICE", "LICENSE", "LICENSE-CC0"]).expect_err("refused");
    assert!(said.contains("LICENSE-NOTICE") && said.contains("LICENSE-CC0"), "{said}");
    let into = d.join("laid");
    assert!(zikaron_pack::notices::lay_own_licences(&d, &["LICENSE", "LICENSE-CC0"], &into).is_err());
    assert!(!into.join("LICENSE.txt").exists(), "nothing is laid when one is missing");
    assert!(zikaron_pack::notices::own_licences(&d, &[]).is_err(), "an empty list is refused");
    let own = w::Own { licences: &["LICENSE", "LICENSE-CC0"], ..WINDOWS };
    let at = laid("licence-missing-msi");
    let out = at.parent().expect("out").to_path_buf();
    let mut called = false;
    let made = w::finish(&d, &at, &out, "0.2.2", &own, w::TARGET, true, &mut |_| {
        called = true;
        Ok(())
    });
    assert!(made.as_ref().is_err_and(|e| e.contains("LICENSE-CC0")), "{made:?}");
    assert!(!called, "no installer is built without every licence file");
}

#[test]
fn a_licence_file_without_a_last_line_end_is_still_set_apart() {
    let d = licence_root("licence-no-end", &[("A", b"first"), ("B", "第二\n".as_bytes())]);
    let page = zikaron_pack::notices::own_licence_page(&zikaron_pack::notices::own_licences(&d, &["A", "B"]).expect("read"));
    assert_eq!(page, format!("first\n\n{}\n\n第二\n", zikaron_pack::notices::OWN_SEPARATOR));
    let page = zikaron_pack::notices::own_licence_page(&zikaron_pack::notices::own_licences(&d, &["B", "A"]).expect("read"));
    assert_eq!(page, format!("第二\n\n{}\n\nfirst", zikaron_pack::notices::OWN_SEPARATOR), "the last file is kept as it ends");
}
