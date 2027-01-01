pub fn neutral_comment(b: &mut [u8]) -> Result<usize, String> {
    if b.len() < 64 || &b[0..4] != b"\x7fELF" {
        return Err("not an ELF file".into());
    }
    if b[4] != 2 || b[5] != 1 {
        return Err("only 64-bit little-endian ELF is handled".into());
    }
    let comments = comment_ranges(b)?;
    let mut zeroed = 0;
    for (off, end) in comments {
        b[off..end].fill(0);
        zeroed += end - off;
    }
    Ok(zeroed)
}

fn within(at: usize, len: usize, limit: usize) -> Option<usize> {
    at.checked_add(len).filter(|end| *end <= limit)
}

fn comment_ranges(b: &[u8]) -> Result<Vec<(usize, usize)>, String> {
    let n = b.len();
    let field = |o: usize, w: usize| -> Result<u64, String> {
        let end = within(o, w, n).ok_or_else(|| format!("a {w}-byte field at {o} runs past the end"))?;
        let mut x = [0u8; 8];
        x[..w].copy_from_slice(&b[o..end]);
        Ok(u64::from_le_bytes(x))
    };
    let size = |v: u64, what: &str| usize::try_from(v).map_err(|_| format!("{what} {v} does not fit this machine"));
    let shoff = size(field(0x28, 8)?, "the section header offset")?;
    let shentsize = size(field(0x3A, 2)?, "the section header entry size")?;
    let shnum = size(field(0x3C, 2)?, "the section count")?;
    let shstrndx = size(field(0x3E, 2)?, "the name table index")?;
    if shoff == 0 {
        return Ok(Vec::new());
    }
    if shnum == 0 || shstrndx == 0xffff {
        return Err("extended section numbering (more sections than the header counts) is not handled".into());
    }
    if shentsize < 64 {
        return Err(format!("section header entries of {shentsize} bytes (64 wanted)"));
    }
    let table = shnum.checked_mul(shentsize).ok_or("the section header table's size does not fit")?;
    within(shoff, table, n).ok_or_else(|| format!("the section header table ({shnum} × {shentsize} at {shoff}) runs past the end"))?;
    if shstrndx >= shnum {
        return Err(format!("the name table index {shstrndx} is not one of the {shnum} sections"));
    }
    let sh = |i: usize| shoff + i * shentsize;
    let names_off = size(field(sh(shstrndx) + 0x18, 8)?, "the name table offset")?;
    let names_size = size(field(sh(shstrndx) + 0x20, 8)?, "the name table size")?;
    let names_end = within(names_off, names_size, n).ok_or("the name table runs past the end")?;
    const SHT_NOBITS: u64 = 8;
    let mut out = Vec::new();
    for i in 0..shnum {
        let name = size(field(sh(i), 4)?, "a section's name offset")?;
        let at = names_off.checked_add(name).filter(|a| *a < names_end).ok_or_else(|| format!("section {i}'s name lies outside the name table"))?;
        let len = b[at..names_end].iter().position(|c| *c == 0).ok_or_else(|| format!("section {i}'s name has no end"))?;
        if &b[at..at + len] != b".comment" || field(sh(i) + 4, 4)? == SHT_NOBITS {
            continue;
        }
        let off = size(field(sh(i) + 0x18, 8)?, "the .comment offset")?;
        let body = size(field(sh(i) + 0x20, 8)?, "the .comment size")?;
        let end = within(off, body, n).ok_or("the .comment section runs past the end")?;
        out.push((off, end));
    }
    Ok(out)
}

pub const NEEDED: [(&str, &[&str]); 3] = [
    ("zikaron", &["ld-linux-aarch64.so.1", "ld-linux-x86-64.so.2", "libc.so.6", "libdl.so.2", "libgcc_s.so.1", "libm.so.6", "libpthread.so.0"]),
    ("app", &["ld-linux-aarch64.so.1", "ld-linux-x86-64.so.2", "libc.so.6", "libdl.so.2", "libgcc_s.so.1", "libm.so.6", "libpthread.so.0"]),
    ("libzikaron_mobile.so", &["libc.so", "libdl.so", "libm.so"]),
];

pub fn allowed(program: &str) -> Option<&'static [&'static str]> {
    NEEDED.iter().find(|(p, _)| *p == program).map(|(_, n)| *n)
}

pub fn beyond(program: &str, b: &[u8]) -> Result<Vec<String>, String> {
    let table = allowed(program).ok_or_else(|| format!("no table of libraries for a program named {program}"))?;
    Ok(needed(b)?.into_iter().filter(|n| !table.contains(&n.as_str())).collect())
}

pub fn needed(b: &[u8]) -> Result<Vec<String>, String> {
    if b.len() < 64 || &b[0..4] != b"\x7fELF" {
        return Err("not an ELF file".into());
    }
    if b[4] != 2 || b[5] != 1 {
        return Err("only 64-bit little-endian ELF is handled".into());
    }
    let n = b.len();
    let field = |o: usize, w: usize| -> Result<u64, String> {
        let end = within(o, w, n).ok_or_else(|| format!("a {w}-byte field at {o} runs past the end"))?;
        let mut x = [0u8; 8];
        x[..w].copy_from_slice(&b[o..end]);
        Ok(u64::from_le_bytes(x))
    };
    let size = |v: u64, what: &str| usize::try_from(v).map_err(|_| format!("{what} {v} does not fit this machine"));
    let shoff = size(field(0x28, 8)?, "the section header offset")?;
    let shentsize = size(field(0x3A, 2)?, "the section header entry size")?;
    let shnum = size(field(0x3C, 2)?, "the section count")?;
    if shoff == 0 {
        return Err("no section headers: the dynamic section cannot be found".into());
    }
    if shnum == 0 {
        return Err("extended section numbering (more sections than the header counts) is not handled".into());
    }
    if shentsize < 64 {
        return Err(format!("section header entries of {shentsize} bytes (64 wanted)"));
    }
    let table = shnum.checked_mul(shentsize).ok_or("the section header table's size does not fit")?;
    within(shoff, table, n).ok_or_else(|| format!("the section header table ({shnum} × {shentsize} at {shoff}) runs past the end"))?;
    let sh = |i: usize| shoff + i * shentsize;
    const SHT_DYNAMIC: u64 = 6;
    const DT_NULL: u64 = 0;
    const DT_NEEDED: u64 = 1;
    let mut out = Vec::new();
    for i in 0..shnum {
        if field(sh(i) + 4, 4)? != SHT_DYNAMIC {
            continue;
        }
        let off = size(field(sh(i) + 0x18, 8)?, "the dynamic section's offset")?;
        let len = size(field(sh(i) + 0x20, 8)?, "the dynamic section's size")?;
        within(off, len, n).ok_or("the dynamic section runs past the end")?;
        let link = size(field(sh(i) + 0x28, 4)?, "the dynamic section's string table")?;
        if link >= shnum {
            return Err(format!("the dynamic section's string table {link} is not one of the {shnum} sections"));
        }
        let str_off = size(field(sh(link) + 0x18, 8)?, "the string table offset")?;
        let str_len = size(field(sh(link) + 0x20, 8)?, "the string table size")?;
        let str_end = within(str_off, str_len, n).ok_or("the string table runs past the end")?;
        for e in 0..len / 16 {
            let tag = field(off + e * 16, 8)?;
            if tag == DT_NULL {
                break;
            }
            if tag != DT_NEEDED {
                continue;
            }
            let at = str_off.checked_add(size(field(off + e * 16 + 8, 8)?, "a needed library's name")?).filter(|a| *a < str_end).ok_or("a needed library's name lies outside the string table")?;
            let end = b[at..str_end].iter().position(|c| *c == 0).ok_or("a needed library's name has no end")?;
            out.push(String::from_utf8_lossy(&b[at..at + end]).into_owned());
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(b"\x7fELF");
        b[4] = 2;
        b[5] = 1;
        let comment = b"rustc version 1.97.1\0";
        let names = b"\0.shstrtab\0.comment\0";
        let comment_off = b.len();
        b.extend_from_slice(comment);
        let names_off = b.len();
        b.extend_from_slice(names);
        let shoff = b.len();
        let header = |name: u32, kind: u32, off: usize, size: usize| {
            let mut h = vec![0u8; 64];
            h[0..4].copy_from_slice(&name.to_le_bytes());
            h[4..8].copy_from_slice(&kind.to_le_bytes());
            h[0x18..0x20].copy_from_slice(&(off as u64).to_le_bytes());
            h[0x20..0x28].copy_from_slice(&(size as u64).to_le_bytes());
            h
        };
        b.extend(header(0, 0, 0, 0));
        b.extend(header(1, 3, names_off, names.len()));
        b.extend(header(11, 1, comment_off, comment.len()));
        b[0x28..0x30].copy_from_slice(&(shoff as u64).to_le_bytes());
        b[0x3A..0x3C].copy_from_slice(&64u16.to_le_bytes());
        b[0x3C..0x3E].copy_from_slice(&3u16.to_le_bytes());
        b[0x3E..0x40].copy_from_slice(&1u16.to_le_bytes());
        b
    }

    fn linked(libs: &[&str]) -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(b"\x7fELF");
        b[4] = 2;
        b[5] = 1;
        let mut strs = vec![0u8];
        let mut at = Vec::new();
        for l in libs {
            at.push(strs.len() as u64);
            strs.extend_from_slice(l.as_bytes());
            strs.push(0);
        }
        let str_off = b.len();
        b.extend_from_slice(&strs);
        let dyn_off = b.len();
        for a in &at {
            b.extend_from_slice(&1u64.to_le_bytes());
            b.extend_from_slice(&a.to_le_bytes());
        }
        b.extend_from_slice(&5u64.to_le_bytes());
        b.extend_from_slice(&(str_off as u64).to_le_bytes());
        b.extend_from_slice(&[0u8; 16]);
        let dyn_len = b.len() - dyn_off;
        let shoff = b.len();
        let header = |kind: u32, off: usize, size: usize, link: u32| {
            let mut h = vec![0u8; 64];
            h[4..8].copy_from_slice(&kind.to_le_bytes());
            h[0x18..0x20].copy_from_slice(&(off as u64).to_le_bytes());
            h[0x20..0x28].copy_from_slice(&(size as u64).to_le_bytes());
            h[0x28..0x2C].copy_from_slice(&link.to_le_bytes());
            h
        };
        b.extend(header(0, 0, 0, 0));
        b.extend(header(3, str_off, strs.len(), 0));
        b.extend(header(6, dyn_off, dyn_len, 1));
        b[0x28..0x30].copy_from_slice(&(shoff as u64).to_le_bytes());
        b[0x3A..0x3C].copy_from_slice(&64u16.to_le_bytes());
        b[0x3C..0x3E].copy_from_slice(&3u16.to_le_bytes());
        b[0x3E..0x40].copy_from_slice(&1u16.to_le_bytes());
        b
    }

    #[test]
    fn the_libraries_a_program_needs_are_read_and_any_past_its_table_named() {
        let four = ["libm.so.6", "libc.so.6", "libpthread.so.0", "libdl.so.2"];
        assert_eq!(needed(&linked(&four)), Ok(vec!["libc.so.6".to_string(), "libdl.so.2".into(), "libm.so.6".into(), "libpthread.so.0".into()]));
        assert_eq!(beyond("zikaron", &linked(&four)), Ok(Vec::new()), "the four the release carries");
        let native = ["libgcc_s.so.1", "libpthread.so.0", "libm.so.6", "libdl.so.2", "libc.so.6"];
        assert_eq!(beyond("zikaron", &linked(&native)), Ok(Vec::new()), "built on Linux itself with its own linker, the unwinder's library too");
        assert_eq!(beyond("app", &linked(&[&native[..], &["ld-linux-x86-64.so.2"]].concat())), Ok(Vec::new()), "the desktop program built the same way");
        let with_loader = ["libc.so.6", "ld-linux-x86-64.so.2"];
        assert_eq!(beyond("zikaron", &linked(&with_loader)), Ok(Vec::new()), "the system's loader, which a thread's own variables are found through");
        assert_eq!(beyond("app", &linked(&with_loader)), Ok(Vec::new()), "the desktop program likewise");
        let windowed = ["libc.so.6", "libwayland-client.so.0", "libX11.so.6"];
        assert_eq!(beyond("zikaron", &linked(&windowed)), Ok(vec!["libX11.so.6".to_string(), "libwayland-client.so.0".into()]), "a window library is one too many");
        assert_eq!(beyond("app", &linked(&windowed)), Ok(vec!["libX11.so.6".to_string(), "libwayland-client.so.0".into()]));
        let phone = ["libdl.so", "libm.so", "libc.so"];
        assert_eq!(beyond("libzikaron_mobile.so", &linked(&phone)), Ok(Vec::new()), "the phone library needs the three of the system");
        assert_eq!(beyond("libzikaron_mobile.so", &linked(&[&phone[..], &["liblog.so"]].concat())), Ok(vec!["liblog.so".to_string()]), "one more is one too many");
        assert_eq!(needed(&linked(&[])), Ok(Vec::new()));
        assert!(beyond("zikaron-desk", &linked(&four)).is_err_and(|e| e.contains("no table")), "a program the table does not name");
        assert!(needed(&image()).is_ok_and(|n| n.is_empty()), "no dynamic section: nothing needed");
        assert!(needed(&image()[..63]).is_err_and(|e| e.contains("not an ELF")));
        let mut bad = linked(&four);
        let sh = shoff(&bad);
        set(&mut bad, sh + 2 * 64 + 0x28, &9u32.to_le_bytes());
        assert!(needed(&bad).is_err_and(|e| e.contains("not one of the 3 sections")));
        let mut far = linked(&four);
        set(&mut far, sh + 2 * 64 + 0x18, &u64::MAX.to_le_bytes());
        assert!(needed(&far).is_err_and(|e| e.contains("runs past the end")));
    }

    fn set(b: &mut [u8], at: usize, bytes: &[u8]) {
        b[at..at + bytes.len()].copy_from_slice(bytes);
    }

    fn shoff(b: &[u8]) -> usize {
        u64::from_le_bytes(b[0x28..0x30].try_into().expect("8")) as usize
    }

    #[test]
    fn the_comment_is_zeroed_in_place() {
        let mut b = image();
        let len = b.len();
        assert_eq!(neutral_comment(&mut b), Ok(21));
        assert_eq!(b.len(), len, "the size kept");
        assert!(!b.windows(5).any(|w| w == b"rustc"), "the toolchain words gone");
        let mut none = image();
        set(&mut none, 0x28, &0u64.to_le_bytes());
        assert_eq!(neutral_comment(&mut none), Ok(0));
        let mut nobits = image();
        let at = shoff(&nobits) + 2 * 64 + 4;
        set(&mut nobits, at, &8u32.to_le_bytes());
        assert_eq!(neutral_comment(&mut nobits), Ok(0));
    }

    #[test]
    fn every_offset_past_the_end_or_out_of_range_is_refused_and_nothing_is_touched() {
        let base = image();
        let sh = shoff(&base);
        let names_off = sh - 20;
        let cases: Vec<(&str, Vec<u8>, &str)> = vec![
            ("short", base[..63].to_vec(), "not an ELF"),
            ("not ELF", { let mut b = base.clone(); b[0] = 0; b }, "not an ELF"),
            ("32-bit", { let mut b = base.clone(); b[4] = 1; b }, "64-bit little-endian"),
            ("big-endian", { let mut b = base.clone(); b[5] = 2; b }, "64-bit little-endian"),
            ("the table offset at the top of the address space", { let mut b = base.clone(); set(&mut b, 0x28, &u64::MAX.to_le_bytes()); b }, "runs past the end"),
            ("the table past the end", { let mut b = base.clone(); set(&mut b, 0x3C, &4u16.to_le_bytes()); b }, "runs past the end"),
            ("small entries", { let mut b = base.clone(); set(&mut b, 0x3A, &40u16.to_le_bytes()); b }, "64 wanted"),
            ("extended numbering", { let mut b = base.clone(); set(&mut b, 0x3C, &0u16.to_le_bytes()); b }, "extended section numbering"),
            ("the name index at its escape", { let mut b = base.clone(); set(&mut b, 0x3E, &0xffffu16.to_le_bytes()); b }, "extended section numbering"),
            ("the name index not a section", { let mut b = base.clone(); set(&mut b, 0x3E, &3u16.to_le_bytes()); b }, "not one of the 3 sections"),
            ("the name table at the top", { let mut b = base.clone(); set(&mut b, sh + 64 + 0x18, &u64::MAX.to_le_bytes()); b }, "name table runs past the end"),
            ("the name table too long", { let mut b = base.clone(); set(&mut b, sh + 64 + 0x20, &4096u64.to_le_bytes()); b }, "name table runs past the end"),
            ("a name outside the table", { let mut b = base.clone(); set(&mut b, sh + 2 * 64, &u32::MAX.to_le_bytes()); b }, "outside the name table"),
            ("a name with no end", { let mut b = base.clone(); b[names_off + 19] = b'x'; b }, "no end"),
            ("the comment at the top", { let mut b = base.clone(); set(&mut b, sh + 2 * 64 + 0x18, &u64::MAX.to_le_bytes()); b }, ".comment section runs past the end"),
            ("the comment too long", { let mut b = base.clone(); set(&mut b, sh + 2 * 64 + 0x20, &(u64::MAX - 1).to_le_bytes()); b }, ".comment section runs past the end"),
        ];
        for (form, mut b, said) in cases {
            let before = b.clone();
            let got = neutral_comment(&mut b);
            assert!(got.as_ref().err().map(|e| e.contains(said)).unwrap_or(false), "{form}: {got:?}");
            assert_eq!(b, before, "{form}: the file left as it was");
        }
    }
}
