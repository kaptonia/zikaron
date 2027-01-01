pub use zikaron_ledger::recording::*;

pub fn dir_rows(root: &std::path::Path) -> Result<(Vec<DirRow>, usize), (std::io::Error, std::path::PathBuf)> {
    dir_rows_with(root, &mut |p| std::fs::read(p).map(|b| content_of(&b)))
}

pub type FileDigest<'a> = dyn FnMut(&std::path::Path) -> std::io::Result<[u8; 32]> + 'a;

pub fn dir_rows_with(root: &std::path::Path, file: &mut FileDigest<'_>) -> Result<(Vec<DirRow>, usize), (std::io::Error, std::path::PathBuf)> {
    let mut rows = Vec::new();
    let mut skipped = 0usize;
    walk(root, &mut Vec::new(), &mut rows, &mut skipped, file)?;
    Ok((rows, skipped))
}

fn walk(at: &std::path::Path, names: &mut Vec<String>, out: &mut Vec<DirRow>, skipped: &mut usize, file: &mut FileDigest<'_>) -> Result<(), (std::io::Error, std::path::PathBuf)> {
    let mut items: Vec<std::path::PathBuf> = std::fs::read_dir(at)
        .map_err(|e| (e, at.to_path_buf()))?
        .map(|e| e.map(|e| e.path()).map_err(|e| (e, at.to_path_buf())))
        .collect::<Result<_, _>>()?;
    items.sort();
    for p in items {
        let md = std::fs::symlink_metadata(&p).map_err(|e| (e, p.clone()))?;
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if md.is_dir() {
            names.push(name);
            let walked = walk(&p, names, out, skipped, file);
            names.pop();
            walked?;
        } else if md.is_file() {
            let digest = file(&p).map_err(|e| (e, p.clone()))?;
            let mut path: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
            path.push(&name);
            out.push((dir_path(&path), zikaron::hexfmt::encode(&digest)));
        } else {
            *skipped += 1;
        }
    }
    Ok(())
}
