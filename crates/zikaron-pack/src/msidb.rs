use std::collections::BTreeMap;

pub const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

const END: u32 = 0xFFFF_FFFE;

const STORAGE: u8 = 1;

const STREAM: u8 = 2;

pub const UTF8: u32 = 65001;

const ROOT: u8 = 5;

const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._";

const TABLE_MARK: u16 = 0x4840;

const STRING: u16 = 0x0800;

const KIND: u16 = 0x0C00;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == name)
    }

    pub fn values<'a>(&'a self, row: &'a [String], names: &[&str]) -> Vec<&'a str> {
        names.iter().map(|n| self.column(n).and_then(|i| row.get(i)).map(String::as_str).unwrap_or("")).collect()
    }
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    b.get(i..i.checked_add(2)?).map(|s| u16::from_le_bytes([s[0], s[1]]))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    b.get(i..i.checked_add(4)?).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn words(b: &[u8]) -> Vec<u32> {
    b.chunks_exact(4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).collect()
}

struct Entry {
    name: Vec<u16>,
    kind: u8,
    start: u32,
    size: usize,
    left: u32,
    right: u32,
    child: u32,
}

const NONE: u32 = 0xFFFF_FFFF;

struct File<'a> {
    b: &'a [u8],
    sector: usize,
    mini: usize,
    cutoff: usize,
    fat: Vec<u32>,
    minifat: Vec<u32>,
    ministream: Vec<u8>,
    entries: Vec<Entry>,
}

fn chain(table: &[u32], start: u32) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    let mut at = start;
    while at != END {
        if out.len() > table.len() {
            return Err("a sector chain loops".into());
        }
        out.push(at);
        at = *table.get(usize::try_from(at).map_err(|_| "a sector number is out of range")?).ok_or("a sector chain runs past its table")?;
    }
    Ok(out)
}

impl<'a> File<'a> {
    fn sector_of(&self, id: u32) -> Result<&'a [u8], String> {
        let at = usize::try_from(id).ok().and_then(|i| i.checked_add(1)).and_then(|i| i.checked_mul(self.sector)).ok_or("a sector number is out of range")?;
        self.b.get(at..at + self.sector).ok_or_else(|| format!("sector {id} lies past the end of the file"))
    }

    fn read_chain(&self, start: u32, size: Option<usize>) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        for id in chain(&self.fat, start)? {
            out.extend_from_slice(self.sector_of(id)?);
        }
        if let Some(n) = size {
            if out.len() < n {
                return Err("a stream is shorter than its directory says".into());
            }
            out.truncate(n);
        }
        Ok(out)
    }

    fn open(b: &'a [u8]) -> Result<File<'a>, String> {
        if b.get(..8) != Some(&SIGNATURE[..]) {
            return Err("not a compound file".into());
        }
        let shift = u16_at(b, 0x1E).ok_or("short header")?;
        let mini_shift = u16_at(b, 0x20).ok_or("short header")?;
        if !(shift == 9 || shift == 12) || mini_shift != 6 {
            return Err("unknown sector sizes".into());
        }
        let sector = 1usize << shift;
        let n_fat = u32_at(b, 0x2C).ok_or("short header")? as usize;
        let dir_start = u32_at(b, 0x30).ok_or("short header")?;
        let cutoff = u32_at(b, 0x38).ok_or("short header")? as usize;
        let minifat_start = u32_at(b, 0x3C).ok_or("short header")?;
        let mut difat_at = u32_at(b, 0x44).ok_or("short header")?;
        let mut fat_sectors: Vec<u32> = words(b.get(0x4C..0x200).ok_or("short header")?).into_iter().take(n_fat).collect();
        let mut file = File { b, sector, mini: 1 << mini_shift, cutoff, fat: Vec::new(), minifat: Vec::new(), ministream: Vec::new(), entries: Vec::new() };
        let mut guard = 0usize;
        while fat_sectors.len() < n_fat && difat_at != END {
            guard += 1;
            if guard > b.len() / sector {
                return Err("the sector index loops".into());
            }
            let s = words(file.sector_of(difat_at)?);
            let (ids, next) = s.split_at(s.len() - 1);
            fat_sectors.extend(ids.iter().copied().take(n_fat - fat_sectors.len()));
            difat_at = next[0];
        }
        if fat_sectors.len() < n_fat {
            return Err("the sector index is short".into());
        }
        for id in fat_sectors {
            let s = words(file.sector_of(id)?);
            file.fat.extend(s);
        }
        let dir = file.read_chain(dir_start, None)?;
        for e in dir.chunks_exact(128) {
            let len = usize::from(u16_at(e, 0x40).unwrap_or(0));
            let units = len.saturating_sub(2) / 2;
            let name: Vec<u16> = e[..64].chunks_exact(2).take(units.min(32)).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
            let size = if shift == 9 { u32_at(e, 0x78).unwrap_or(0) as usize } else { usize::try_from(u64::from(u32_at(e, 0x78).unwrap_or(0)) | (u64::from(u32_at(e, 0x7C).unwrap_or(0)) << 32)).map_err(|_| "a stream is too large")? };
            let link = |at: usize| u32_at(e, at).unwrap_or(NONE);
            file.entries.push(Entry { name, kind: e[0x42], start: u32_at(e, 0x74).unwrap_or(END), size, left: link(0x44), right: link(0x48), child: link(0x4C) });
        }
        let root = file.entries.first().filter(|e| e.kind == ROOT).ok_or("no root entry")?;
        let (root_start, root_size) = (root.start, root.size);
        file.ministream = if root_size == 0 { Vec::new() } else { file.read_chain(root_start, Some(root_size))? };
        file.minifat = if minifat_start == END { Vec::new() } else { words(&file.read_chain(minifat_start, None)?) };
        Ok(file)
    }

    fn stream(&self, name: &[u16]) -> Option<Result<Vec<u8>, String>> {
        let top = match self.within(0) {
            Ok(top) => top,
            Err(why) => return Some(Err(why)),
        };
        let e = top.into_iter().map(|i| &self.entries[i]).find(|e| e.kind == STREAM && e.name == name)?;
        Some(self.read_entry(e))
    }

    fn within(&self, of: usize) -> Result<Vec<usize>, String> {
        let mut out = Vec::new();
        let mut todo = vec![self.entries.get(of).map(|e| e.child).unwrap_or(NONE)];
        while let Some(id) = todo.pop() {
            if id == NONE {
                continue;
            }
            let i = usize::try_from(id).map_err(|_| "a directory link is out of range")?;
            let e = self.entries.get(i).ok_or("a directory link points past the directory")?;
            if out.contains(&i) || out.len() > self.entries.len() {
                return Err("the directory tree loops".into());
            }
            out.push(i);
            todo.push(e.left);
            todo.push(e.right);
        }
        Ok(out)
    }

    fn streams_within(&self, of: usize) -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut out = Vec::new();
        for i in self.within(of)? {
            let e = &self.entries[i];
            if e.kind == STREAM {
                out.push((String::from_utf16_lossy(&e.name), self.read_entry(e)?));
            }
        }
        out.sort();
        Ok(out)
    }

    fn read_entry(&self, e: &Entry) -> Result<Vec<u8>, String> {
        if e.size >= self.cutoff {
            return self.read_chain(e.start, Some(e.size));
        }
        let read = || -> Result<Vec<u8>, String> {
            let mut out = Vec::new();
            for id in chain(&self.minifat, e.start)? {
                let at = usize::try_from(id).ok().and_then(|i| i.checked_mul(self.mini)).ok_or("a mini sector is out of range")?;
                out.extend_from_slice(self.ministream.get(at..at + self.mini).ok_or("a mini sector lies past the mini stream")?);
            }
            if out.len() < e.size {
                return Err("a stream is shorter than its directory says".into());
            }
            out.truncate(e.size);
            Ok(out)
        };
        read()
    }
}

pub fn stream_name(name: &str) -> Vec<u16> {
    let mut out = vec![TABLE_MARK];
    out.extend(packed(name));
    out
}

pub fn packed(name: &str) -> Vec<u16> {
    let index = |c: u8| ALPHABET.iter().position(|&a| a == c).map(|i| i as u16);
    let mut out = Vec::new();
    let bytes = name.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match index(bytes[i]) {
            Some(first) => match bytes.get(i + 1).and_then(|&n| index(n)) {
                Some(second) => {
                    out.push(0x3800 + first + (second << 6));
                    i += 2;
                }
                None => {
                    out.push(0x4800 + first);
                    i += 1;
                }
            },
            None => {
                out.push(u16::from(bytes[i]));
                i += 1;
            }
        }
    }
    out
}

struct Strings {
    all: Vec<Option<String>>,
    width: usize,
}

pub fn text(bytes: &[u8], codepage: u32) -> String {
    if codepage == UTF8 {
        if let Ok(s) = std::str::from_utf8(bytes) {
            return s.to_string();
        }
    }
    let mut out = String::new();
    for &b in bytes {
        if b.is_ascii() {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("\\x{b:02X}"));
        }
    }
    out
}

pub fn pool_codepage(pool: &[u8]) -> u32 {
    let w = |i: usize| u32::from(u16_at(pool, i).unwrap_or(0));
    w(0) | ((w(2) & 0x7FFF) << 16)
}

fn strings(pool: &[u8], data: &[u8]) -> Result<Strings, String> {
    let units: Vec<u16> = pool.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
    if units.len() < 2 {
        return Ok(Strings { all: vec![None], width: 2 });
    }
    let codepage = pool_codepage(pool);
    let width = if units[1] & 0x8000 != 0 { 3 } else { 2 };
    let mut all = vec![None];
    let mut offset = 0usize;
    let mut i = 1usize;
    let pairs = units.len() / 2;
    while i < pairs {
        let (len, refs) = (units[i * 2], units[i * 2 + 1]);
        if len == 0 && refs == 0 {
            all.push(None);
            i += 1;
            continue;
        }
        let n = if len == 0 {
            let low = *units.get(i * 2 + 2).ok_or("the string pool ends inside a long entry")?;
            let high = *units.get(i * 2 + 3).ok_or("the string pool ends inside a long entry")?;
            i += 2;
            (usize::from(high) << 16) | usize::from(low)
        } else {
            i += 1;
            usize::from(len)
        };
        let s = data.get(offset..offset + n).ok_or("a string runs past the string data")?;
        all.push(Some(text(s, codepage)));
        offset += n;
    }
    Ok(Strings { all, width })
}

impl Strings {
    fn get(&self, id: usize) -> Result<String, String> {
        if id == 0 {
            return Ok(String::new());
        }
        self.all.get(id).map(|s| s.clone().unwrap_or_default()).ok_or_else(|| format!("string {id} is not in the pool"))
    }
}

fn cell(b: &[u8], at: usize, width: usize) -> Result<usize, String> {
    let s = b.get(at..at + width).ok_or("a table ends early")?;
    Ok(s.iter().rev().fold(0usize, |n, &x| (n << 8) | usize::from(x)))
}

fn columns_of(raw: &[u8], s: &Strings) -> Result<BTreeMap<String, Vec<(String, u16)>>, String> {
    let w = s.width;
    let size = 2 * w + 4;
    if raw.len() % size != 0 {
        return Err("the column table has a broken length".into());
    }
    let n = raw.len() / size;
    let mut found: BTreeMap<String, Vec<(i64, String, u16)>> = BTreeMap::new();
    for r in 0..n {
        let table = s.get(cell(raw, r * w, w)?)?;
        let number = i64::try_from(cell(raw, n * w + r * 2, 2)?).unwrap_or(0) - 0x8000;
        let name = s.get(cell(raw, n * (w + 2) + r * w, w)?)?;
        let kind = u16::try_from(cell(raw, n * (2 * w + 2) + r * 2, 2)?).unwrap_or(0) ^ 0x8000;
        found.entry(table).or_default().push((number, name, kind));
    }
    Ok(found
        .into_iter()
        .map(|(t, mut cols)| {
            cols.sort_by_key(|c| c.0);
            (t, cols.into_iter().map(|(_, name, kind)| (name, kind)).collect())
        })
        .collect())
}

fn width_of(kind: u16, strings: usize) -> Result<usize, String> {
    if kind & KIND == STRING {
        return Ok(2);
    }
    if kind & STRING != 0 {
        return Ok(strings);
    }
    match kind & 0xFF {
        0..=2 => Ok(2),
        4 => Ok(4),
        n => Err(format!("a column of {n} bytes")),
    }
}

fn table_of(raw: &[u8], cols: &[(String, u16)], s: &Strings) -> Result<Table, String> {
    let widths: Vec<usize> = cols.iter().map(|(_, k)| width_of(*k, s.width)).collect::<Result<_, _>>()?;
    let row = widths.iter().sum::<usize>();
    if row == 0 || raw.len() % row != 0 {
        return Err("a table has a broken length".into());
    }
    let n = raw.len() / row;
    let mut rows = vec![Vec::with_capacity(cols.len()); n];
    let mut base = 0usize;
    for ((_, kind), w) in cols.iter().zip(&widths) {
        for (r, out) in rows.iter_mut().enumerate() {
            let v = cell(raw, base + r * w, *w)?;
            out.push(if kind & KIND == STRING {
                String::new()
            } else if kind & STRING != 0 {
                s.get(v)?
            } else if v == 0 {
                String::new()
            } else if *w == 2 {
                (i64::try_from(v).unwrap_or(0) - 0x8000).to_string()
            } else {
                (i64::try_from(v).unwrap_or(0) - 0x8000_0000).to_string()
            });
        }
        base += n * w;
    }
    Ok(Table { columns: cols.iter().map(|(c, _)| c.clone()).collect(), rows })
}

pub fn read(bytes: &[u8], names: &[&str]) -> Result<BTreeMap<String, Table>, String> {
    let file = File::open(bytes)?;
    let get = |name: &str| file.stream(&stream_name(name)).unwrap_or_else(|| Ok(Vec::new()));
    let s = strings(&get("_StringPool")?, &get("_StringData")?)?;
    let columns = columns_of(&get("_Columns")?, &s)?;
    let mut out = BTreeMap::new();
    for &name in names {
        let cols = columns.get(name).ok_or_else(|| format!("no table {name}"))?;
        out.insert(name.to_string(), table_of(&get(name)?, cols, &s)?);
    }
    Ok(out)
}

pub fn stream(bytes: &[u8], name: &str) -> Result<Vec<u8>, String> {
    File::open(bytes)?.stream(&packed(name)).ok_or_else(|| format!("no stream {name}"))?
}

pub fn codepage(bytes: &[u8]) -> Result<u32, String> {
    let file = File::open(bytes)?;
    let pool = file.stream(&stream_name("_StringPool")).ok_or("no string pool")??;
    Ok(pool_codepage(&pool))
}

pub fn storages(bytes: &[u8]) -> Result<Vec<String>, String> {
    let file = File::open(bytes)?;
    Ok(file.entries.iter().filter(|e| e.kind == STORAGE).map(|e| String::from_utf16_lossy(&e.name)).collect())
}

pub fn top_streams(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    File::open(bytes)?.streams_within(0)
}

pub fn storage_streams(bytes: &[u8], storage: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let file = File::open(bytes)?;
    let name: Vec<u16> = storage.encode_utf16().collect();
    let at = file.within(0)?.into_iter().find(|&i| file.entries[i].kind == STORAGE && file.entries[i].name == name).ok_or_else(|| format!("no storage {storage}"))?;
    file.streams_within(at)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub codepage: Option<i64>,
    pub template: Option<String>,
}

pub const SUMMARY: &str = "\u{5}SummaryInformation";

pub fn summary(bytes: &[u8]) -> Result<Summary, String> {
    let file = File::open(bytes)?;
    let name: Vec<u16> = SUMMARY.encode_utf16().collect();
    let b = file.stream(&name).ok_or("no summary information")??;
    let section = u32_at(&b, 44).ok_or("short summary information")? as usize;
    let count = u32_at(&b, section + 4).ok_or("short summary information")? as usize;
    let mut out = Summary::default();
    for k in 0..count.min(256) {
        let pid = u32_at(&b, section + 8 + k * 8).ok_or("short summary information")?;
        let at = section + u32_at(&b, section + 12 + k * 8).ok_or("short summary information")? as usize;
        let kind = u32_at(&b, at).ok_or("a summary property past the end")?;
        match (pid, kind) {
            (1, 2) => out.codepage = u16_at(&b, at + 4).map(|v| i64::from(v as i16)),
            (7, 30) => {
                let n = u32_at(&b, at + 4).ok_or("a summary property past the end")? as usize;
                let raw = b.get(at + 8..at + 8 + n).ok_or("a summary property past the end")?;
                out.template = Some(String::from_utf8_lossy(raw.split(|&c| c == 0).next().unwrap_or(&[])).into_owned());
            }
            _ => {}
        }
    }
    Ok(out)
}
