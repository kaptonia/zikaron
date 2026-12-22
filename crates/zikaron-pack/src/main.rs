#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("zikaron-pack: {e}");
            ExitCode::from(1)
        }
    }
}

fn read(p: &str) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("cannot read {p}: {e}"))
}
fn write(p: &str, b: &[u8]) -> Result<(), String> {
    std::fs::write(p, b).map_err(|e| format!("cannot write {p}: {e}"))
}

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("notices") => {
            let (mut target, mut out, mut roots, mut with) = (None, None, Vec::new(), Vec::new());
            let mut features = zikaron_pack::notices::Features::Default;
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                if a == "--no-default-features" {
                    features = zikaron_pack::notices::Features::NoDefault;
                    continue;
                }
                let v = it.next().ok_or_else(|| format!("{a} wants a value"))?;
                match a.as_str() {
                    "--target" => target = Some(v.clone()),
                    "--out" => out = Some(v.clone()),
                    "--root" => roots.push(v.clone()),
                    "--with" => with.push(PathBuf::from(v)),
                    other => return Err(format!("unknown argument {other}")),
                }
            }
            let target = target.ok_or("--target is required")?;
            let out = out.ok_or("--out is required")?;
            if roots.is_empty() {
                return Err("at least one --root is required".into());
            }
            let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
            let r: Vec<&str> = roots.iter().map(String::as_str).collect();
            let text = match features {
                zikaron_pack::notices::Features::Default => zikaron_pack::notices::make(&cargo, &manifest, &target, &r, &with)?,
                zikaron_pack::notices::Features::NoDefault => zikaron_pack::notices::make_with(&cargo, &manifest, &target, &r, &with, features)?,
            };
            write(&out, text.as_bytes())?;
            Ok(format!("notices: {} crates for {target} written to {out}", text.lines().take_while(|l| !l.trim().is_empty()).count()))
        }
        Some("own-licences") => {
            let (mut into, mut page) = (None, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let v = it.next().ok_or_else(|| format!("{a} wants a value"))?;
                match a.as_str() {
                    "--into" => into = Some(PathBuf::from(v)),
                    "--page" => page = Some(v.clone()),
                    other => return Err(format!("unknown argument {other}")),
                }
            }
            if into.is_none() && page.is_none() {
                return Err("usage: own-licences [--into <folder>] [--page <file>]".into());
            }
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let names = zikaron_pack::own::LICENCES;
            let parts = zikaron_pack::notices::own_licences(&root, names)?;
            if let Some(d) = &into {
                zikaron_pack::notices::lay_own_licences(&root, names, d)?;
            }
            if let Some(p) = &page {
                write(p, zikaron_pack::notices::own_licence_page(&parts).as_bytes())?;
            }
            Ok(format!("own licences: {}", names.join(", ")))
        }
        Some("hfs-owners") => {
            let [_, img, flag, epoch] = args else { return Err("usage: hfs-owners <image> --epoch <seconds>".into()) };
            if flag != "--epoch" {
                return Err("usage: hfs-owners <image> --epoch <seconds>".into());
            }
            let epoch: u64 = epoch.parse().map_err(|_| format!("--epoch {epoch} is not a number of seconds"))?;
            let mut b = read(img)?;
            let r = zikaron_pack::hfs::neutral_owners(&mut b, epoch)?;
            write(img, &b)?;
            Ok(format!("hfs-owners: {} records, {} owners changed, {} attribute records", r.records, r.owners_changed, r.attribute_records))
        }
        Some("dmg-names") => {
            let [_, img] = args else { return Err("usage: dmg-names <image>".into()) };
            let (b, n) = zikaron_pack::udif::neutral_names(&read(img)?)?;
            write(img, &b)?;
            Ok(format!("dmg-names: {n} names rewritten"))
        }
        Some("elf-comment") if args.len() > 1 => {
            let mut said = Vec::new();
            for f in &args[1..] {
                let mut b = read(f)?;
                let n = zikaron_pack::elf::neutral_comment(&mut b).map_err(|e| format!("{f}: {e}"))?;
                write(f, &b)?;
                said.push(format!("{n} bytes"));
            }
            Ok(format!("elf-comment: zeroed {}", said.join(", ")))
        }
        Some("windows") => {
            let (mut target, mut out, mut msi) = (zikaron_pack::windows::TARGET.to_string(), None, true);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--no-msi" => msi = false,
                    "--target" => target = it.next().ok_or_else(|| format!("{a} wants a value"))?.clone(),
                    "--out" => out = Some(PathBuf::from(it.next().ok_or_else(|| format!("{a} wants a value"))?)),
                    other => return Err(format!("unknown argument {other}")),
                }
            }
            let out = out.ok_or("--out is required")?;
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let (at, made) = zikaron_pack::windows::package(&root, &target, &out, &zikaron_pack::own::WINDOWS, msi)?;
            Ok(match made {
                zikaron_pack::windows::Made::Msi(m) => format!("windows: laid out {}, made {}", at.display(), m.display()),
                zikaron_pack::windows::Made::NoMsi => format!("windows: laid out {}", at.display()),
                zikaron_pack::windows::Made::Refused(why) => {
                    eprintln!("zikaron-pack: {why}");
                    format!("windows: laid out {}, no installer", at.display())
                }
            })
        }
        Some("windows-check") => {
            let (mut dist, mut out) = (None, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let v = it.next().ok_or_else(|| format!("{a} wants a value"))?;
                match a.as_str() {
                    "--dist" => dist = Some(PathBuf::from(v)),
                    "--out" => out = Some(PathBuf::from(v)),
                    other => return Err(format!("unknown argument {other}")),
                }
            }
            let (dist, out) = (dist.ok_or("--dist is required")?, out.ok_or("--out is required")?);
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let cells = zikaron_pack::installcheck::run(&root, &dist, &out, &zikaron_pack::own::WINDOWS)?;
            let failed: Vec<String> = cells.iter().filter(|c| !c.ok).map(zikaron_pack::installcheck::failing).collect();
            let at = out.join(zikaron_pack::installcheck::READINGS);
            if failed.is_empty() {
                Ok(format!("windows-check: {} cells hold, readings in {}", cells.len(), at.display()))
            } else {
                Err(format!("windows-check: {} of {} cells fail ({}), readings in {}", failed.len(), cells.len(), failed.join("; "), at.display()))
            }
        }
        Some("appimage-runtime") => {
            let (f, arch) = match &args[1..] {
                [url, flag, a] if url == "--url" && flag == "--arch" => return zikaron_pack::runtime::url_for(a),
                [cut, from, flag, a, to, out] if cut == "--cut" && flag == "--arch" && to == "--out" => {
                    let file = std::fs::File::open(from).map_err(|e| format!("{from}: {e}"))?;
                    let head = zikaron_pack::runtime::cut(a, file).map_err(|e| format!("{from}: {e}"))?;
                    std::fs::write(out, &head).map_err(|e| format!("{out}: {e}"))?;
                    return Ok(format!("appimage-runtime: {out} is the first {} bytes of {from}", head.len()));
                }
                [f] => (f, "x86_64"),
                [f, flag, a] if flag == "--arch" => (f, a.as_str()),
                _ => return Err("usage: appimage-runtime <file> [--arch <arch>] | appimage-runtime --url --arch <arch> | appimage-runtime --cut <AppImage> --arch <arch> --out <file>".into()),
            };
            let digest = zikaron_pack::runtime::check_for(arch, &read(f)?).map_err(|e| format!("{f}: {e}"))?;
            Ok(format!("appimage-runtime: {f} is type2-runtime {} for {arch} (sha256 {digest})", zikaron_pack::runtime::COMMIT))
        }
        Some("version") => zikaron_pack::windows::version(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")),
        Some("rustflags") => {
            let root = zikaron_pack::windows::plain(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
            let target_dir = match &args[1..] {
                [] => std::env::var_os("CARGO_TARGET_DIR").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| root.join("target")),
                [flag, d] if flag == "--target-dir" => PathBuf::from(d),
                _ => return Err("usage: rustflags [--target-dir <dir>]".into()),
            };
            Ok(zikaron_pack::windows::encoded_flags(&root, &target_dir))
        }
        Some("elf-needed") if args.len() > 1 => {
            let mut said = Vec::new();
            let mut over = Vec::new();
            for f in &args[1..] {
                let program = std::path::Path::new(f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let b = read(f)?;
                let all = zikaron_pack::elf::needed(&b).map_err(|e| format!("{f}: {e}"))?;
                let extra = zikaron_pack::elf::beyond(&program, &b).map_err(|e| format!("{f}: {e}"))?;
                said.push(format!("{f}: {}", all.join(" ")));
                over.extend(extra.into_iter().map(|x| format!("{f}: {x}")));
            }
            if over.is_empty() {
                Ok(format!("elf-needed: {}", said.join("; ")))
            } else {
                Err(format!("elf-needed: libraries past the table:\n{}", over.join("\n")))
            }
        }
        Some("fonts-in") => {
            let [_, program] = args else { return Err("usage: fonts-in <program>".into()) };
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let found = zikaron_pack::notices::fonts_in(&root, &read(program)?)?;
            Ok(found.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n"))
        }
        Some("elf-static") if args.len() > 1 => {
            let mut said = Vec::new();
            let mut over = Vec::new();
            for f in &args[1..] {
                let all = zikaron_pack::elf::needed(&read(f)?).map_err(|e| format!("{f}: {e}"))?;
                if all.is_empty() {
                    said.push(f.clone());
                } else {
                    over.push(format!("{f}: {}", all.join(" ")));
                }
            }
            if over.is_empty() {
                Ok(format!("elf-static: {} links no library", said.join(", ")))
            } else {
                Err(format!("elf-static: built to stand alone, yet linked to libraries:\n{}", over.join("\n")))
            }
        }
        Some("no-paths") if args.len() > 1 => {
            let cwd = std::env::current_dir().ok().map(|p| p.display().to_string());
            let needles = zikaron_pack::paths::needles(|k| std::env::var(k).ok(), cwd);
            let mut hits = Vec::new();
            for f in &args[1..] {
                for (path, at, form) in zikaron_pack::paths::found(&read(f)?, &needles) {
                    hits.push(format!("{f}: {form} {path:?} at byte {at}"));
                }
            }
            if hits.is_empty() {
                Ok(format!("no-paths: {} files, none of this machine's {} paths", args.len() - 1, needles.len()))
            } else {
                Err(format!("no-paths: {} places carry this machine's paths:\n{}", hits.len(), hits.join("\n")))
            }
        }
        _ => Err("usage: zikaron-pack notices|hfs-owners|dmg-names|elf-comment|elf-needed|elf-static|fonts-in|windows|windows-check|appimage-runtime|no-paths|version ...".into()),
    }
}
