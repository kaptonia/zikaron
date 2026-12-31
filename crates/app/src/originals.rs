use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use zikaron::json::{self, Value};
use zikaron_glue::addressed::{HEAD, POINT, SEGMENT, TAG};
use zikaron_glue::landing::{land_stream, Readers, Streamed};
use zikaron_seal::addressed::{self, Recipient, Refused};

use crate::anchorx::{Content, Source};
use crate::fault::{classify, Fault, Known};
use crate::local::Doc;

pub const FILE: &str = "originals.json";

pub const FORM: &str = "zikaron-desk/originals/1";

const FULL: &str = "(os error 28)";

static ROOM: OnceLock<PathBuf> = OnceLock::new();

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub at: String,
    pub content: String,
    pub name: String,
    pub size: u64,
    pub dir: bool,
    pub kept_at: u64,
    pub signed: bool,
}

pub struct Ready {
    room: PathBuf,
    to: [u8; POINT],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unkept {
    Full(String),
    Other(Fault),
}

impl Unkept {
    fn said(what: &str) -> Unkept {
        if what.contains(FULL) { Unkept::Full(what.to_string()) } else { Unkept::Other(Fault::known(Known::Landing, what.to_string())) }
    }

    fn io(e: &std::io::Error, at: &Path) -> Unkept {
        let what = e.to_string();
        if what.contains(FULL) { Unkept::Full(what) } else { Unkept::Other(classify(e, &at.display().to_string())) }
    }
}

struct Book {
    key: addressed::Bytes,
    rows: Vec<Row>,
}

impl Book {
    fn parse(plain: &[u8]) -> Option<Book> {
        let v = json::parse(plain).ok()?;
        let text = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).map(str::to_string);
        let flag = |v: &Value, k: &str| match v.member(k) {
            Some(Value::Bool(x)) => Some(*x),
            _ => None,
        };
        if text(&v, "form")? != FORM {
            return None;
        }
        let key: [u8; 32] = zikaron::hexfmt::decode(&text(&v, "key")?)?.try_into().ok()?;
        let rows = v.member("rows")?.as_arr()?.iter().map(|r| {
            Some(Row { at: text(r, "at")?, content: text(r, "content")?, name: text(r, "name")?, size: r.member("size")?.as_int()?, dir: flag(r, "dir")?, kept_at: r.member("keptAt")?.as_int()?, signed: flag(r, "signed")? })
        });
        Some(Book { key: addressed::Bytes(key), rows: rows.collect::<Option<_>>()? })
    }

    fn render(&self) -> Vec<u8> {
        let s = |x: &str| Value::Str(x.to_string());
        let rows = self.rows.iter().map(|r| {
            Value::Obj(vec![
                ("at".into(), s(&r.at)),
                ("content".into(), s(&r.content)),
                ("dir".into(), Value::Bool(r.dir)),
                ("keptAt".into(), Value::Int(r.kept_at)),
                ("name".into(), s(&r.name)),
                ("signed".into(), Value::Bool(r.signed)),
                ("size".into(), Value::Int(r.size.min(json::MAX_INT))),
            ])
        });
        json::canon_bytes(&Value::Obj(vec![("form".into(), s(FORM)), ("key".into(), Value::Str(zikaron::hexfmt::encode(&self.key.0))), ("rows".into(), Value::Arr(rows.collect()))]))
    }
}

pub fn set_room(dir: PathBuf) -> bool {
    ROOM.get_or_init(|| dir.clone()) == &dir
}

fn room() -> Option<&'static Path> {
    ROOM.get().map(PathBuf::as_path)
}

fn no_room() -> Fault {
    Fault::known(Known::FileMissing, FILE.to_string())
}

pub fn rel() -> String {
    format!("{}/{FILE}", crate::recordsx::DIR)
}

fn index_dir() -> Result<PathBuf, Fault> {
    Ok(crate::home::machine_dir()?.join(crate::recordsx::DIR))
}

fn read() -> Result<Option<Book>, Fault> {
    let at = index_dir()?.join(FILE);
    let Some(mut plain) = crate::local::read(&at, Doc::Records)? else { return Ok(None) };
    let book = Book::parse(&plain);
    zikaron_os::wipe(&mut plain);
    book.map(Some).ok_or_else(|| Fault::known(Known::SettingsShape, at.display().to_string()))
}

fn write(book: &Book) -> Result<(), Fault> {
    let dir = index_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| classify(&e, &dir.display().to_string()))?;
    let mut plain = book.render();
    let put = crate::local::put(&dir, FILE, Doc::Records, &plain);
    zikaron_os::wipe(&mut plain);
    put
}

fn change<T>(edit: impl FnOnce(&mut Vec<Row>) -> Option<T>) -> Result<Option<T>, Fault> {
    let Some(mut book) = read()? else { return Ok(None) };
    let got = edit(&mut book.rows);
    if got.is_some() {
        write(&book)?;
    }
    Ok(got)
}

fn placed(room: &Path, r: &Row) -> String {
    if r.dir { r.at.clone() } else { room.join(&r.at).display().to_string() }
}

fn sealed_len(plain: u64) -> u64 {
    HEAD as u64 + plain + plain.div_ceil(SEGMENT as u64).max(1) * TAG as u64
}

pub fn ready() -> Result<Ready, Fault> {
    let room = room().ok_or_else(no_room)?;
    let book = match read()? {
        Some(b) => b,
        None => {
            let b = Book { key: addressed::Bytes(zikaron_seal::crypto::fresh_secret()?), rows: Vec::new() };
            write(&b)?;
            b
        }
    };
    Ok(Ready { room: room.to_path_buf(), to: book.key.public() })
}

struct Taking<'a> {
    from: std::fs::File,
    digest: crate::cryptx::Sha256Stream,
    done: u64,
    total: u64,
    tick: &'a dyn Fn(u64, u64),
}

impl Read for Taking<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.from.read(buf)?;
        self.digest.update(&buf[..n]);
        self.done += n as u64;
        (self.tick)(self.done, self.total.max(self.done));
        Ok(n)
    }
}

fn fresh_name() -> Result<String, Fault> {
    let mut n = [0u8; 16];
    zikaron_seal::trouble::fill_random(&mut n)?;
    Ok(zikaron::hexfmt::encode(&n).trim_start_matches("0x").to_string())
}

pub fn seal_in(r: &Ready, src: &Path, name: &str, tick: &dyn Fn(u64, u64)) -> Result<Row, Unkept> {
    let from = std::fs::File::open(src).map_err(|e| Unkept::io(&e, src))?;
    let total = from.metadata().map_err(|e| Unkept::io(&e, src))?.len();
    let mut taking = Taking { from, digest: crate::cryptx::Sha256Stream::new(), done: 0, total, tick };
    let at = fresh_name().map_err(Unkept::Other)?;
    land_stream(Readers::Anyone, &r.room.join(&at), |f| {
        let mut w = std::io::BufWriter::new(f);
        addressed::seal(&r.to, &mut taking, &mut w).map(|_| ())
    })
    .map_err(|e| match e {
        Streamed::Fill(Refused::Io(what)) => Unkept::said(&what),
        Streamed::Fill(other) => Unkept::said(other.code()),
        Streamed::Land(t) => Unkept::said(t.said().unwrap_or_else(|| t.subject())),
    })?;
    Ok(Row { at, content: zikaron::hexfmt::encode(&taking.digest.finish()), name: name.to_string(), size: taking.done, dir: false, kept_at: crate::when::wall_secs(), signed: false })
}

pub fn fold_in(src: &Path, name: &str) -> Result<Row, Unkept> {
    let c = crate::anchorx::of_dir(src).map_err(Unkept::Other)?;
    Ok(Row { at: c.subject.clone(), content: c.hex(), name: name.to_string(), size: 0, dir: true, kept_at: crate::when::wall_secs(), signed: false })
}

pub fn add(row: Row) -> Result<(), Fault> {
    change(|rows| {
        rows.retain(|r| r.at != row.at);
        rows.push(row);
        Some(())
    })?
    .ok_or_else(no_room)
}

fn row_at(path: &str) -> Result<Option<Row>, Fault> {
    let Some(room) = room() else { return Ok(None) };
    Ok(read()?.and_then(|b| b.rows.iter().find(|r| placed(room, r) == path).cloned()))
}

pub fn named(path: &str) -> bool {
    matches!(row_at(path), Ok(Some(_)))
}

pub fn path_of(row: &Row) -> String {
    room().map(|room| placed(room, row)).unwrap_or_default()
}

fn is_whole(room: &Path, r: &Row) -> bool {
    std::fs::metadata(room.join(&r.at)).is_ok_and(|m| m.is_file() && m.len() == sealed_len(r.size))
}

pub fn of(path: &str) -> Option<Result<Content, Fault>> {
    let room = room()?;
    Some(row_at(path).and_then(|r| {
        let r = r.filter(|r| r.dir || is_whole(room, r)).ok_or_else(|| Fault::known(Known::FileMissing, crate::shown::width::file_name(path)))?;
        let digest = zikaron::hexfmt::decode(&r.content).and_then(|d| <[u8; 32]>::try_from(d).ok()).ok_or_else(|| Fault::known(Known::SettingsShape, rel()))?;
        Ok(Content { source: if r.dir { Source::Dir } else { Source::File }, digest, subject: path.to_string(), detail: format!("{} bytes", r.size), size: (!r.dir).then_some(r.size) })
    }))
}

pub fn name_at(path: &str) -> Option<String> {
    row_at(path).ok().flatten().map(|r| r.name)
}

pub fn names() -> Vec<(String, String)> {
    if room().is_none() {
        return Vec::new();
    }
    read().ok().flatten().map(|b| b.rows.iter().filter(|r| r.signed).map(|r| (r.content.clone(), r.name.clone())).collect()).unwrap_or_default()
}

pub fn signed(path: &str) -> Result<(), Fault> {
    let Some(room) = room() else { return Ok(()) };
    change(|rows| rows.iter_mut().find(|r| placed(room, r) == path).filter(|r| !r.signed).map(|r| r.signed = true)).map(|_| ())
}

pub fn drop_draft(path: &str) -> Result<bool, Fault> {
    let Some(room) = room() else { return Ok(false) };
    let gone = change(|rows| {
        let i = rows.iter().position(|r| placed(room, r) == path && !r.signed)?;
        Some(rows.remove(i))
    })?;
    if let Some(r) = gone.as_ref().filter(|r| !r.dir) {
        discard(&room.join(&r.at));
    }
    Ok(gone.is_some())
}

pub fn discard_row(row: &Row) {
    if let Some(room) = room().filter(|_| !row.dir) {
        discard(&room.join(&row.at));
    }
}

fn discard(at: &Path) {
    let _ = std::fs::remove_file(at);
}

pub fn all() -> Result<Vec<Row>, Fault> {
    if room().is_none() {
        return Ok(Vec::new());
    }
    Ok(read()?.map(|b| b.rows).unwrap_or_default())
}

pub fn find(content: &str) -> Result<Option<Row>, Fault> {
    let Some(room) = room() else { return Ok(None) };
    Ok(found(all()?, room, content))
}

fn found(rows: Vec<Row>, room: &Path, content: &str) -> Option<Row> {
    rows.into_iter().filter(|r| r.content.eq_ignore_ascii_case(content)).max_by_key(|r| (r.dir || is_whole(room, r), r.signed, r.kept_at))
}

pub fn here(row: &Row) -> bool {
    room().is_some_and(|room| !row.dir && is_whole(room, row))
}

pub fn opener(content: &str) -> Result<Opener, Fault> {
    let missing = || Fault::known(Known::FileMissing, content.to_string());
    let room = room().ok_or_else(missing)?;
    let book = read()?.ok_or_else(missing)?;
    let Book { key, rows } = book;
    let row = found(rows, room, content).filter(|r| !r.dir).ok_or_else(missing)?;
    Ok(Opener { at: room.join(&row.at), key, row })
}

pub struct Opener {
    at: PathBuf,
    key: addressed::Bytes,
    pub row: Row,
}

impl Opener {
    fn pour(&self, out: &mut dyn Write) -> Result<(), Refused> {
        addressed::open_to(&self.at, &self.key, out)
    }

    pub fn bytes(&self) -> Result<Vec<u8>, Unkept> {
        let mut out = Vec::with_capacity(usize::try_from(self.row.size).unwrap_or_default());
        match self.pour(&mut out) {
            Ok(()) => Ok(out),
            Err(r) => {
                zikaron_os::wipe(&mut out);
                Err(refused(&r))
            }
        }
    }

    pub fn into_file(&self, at: &Path) -> Result<(), Unkept> {
        land_stream(Readers::Anyone, at, |f| {
            let mut w = std::io::BufWriter::new(f);
            self.pour(&mut w)
        })
        .map_err(|e| match e {
            Streamed::Fill(r) => refused(&r),
            Streamed::Land(t) => Unkept::said(t.said().unwrap_or_else(|| t.subject())),
        })
    }
}

fn refused(r: &Refused) -> Unkept {
    match r {
        Refused::Io(what) => Unkept::said(what),
        other => Unkept::Other(Fault::known(Known::LocalSeal, format!("{} {}", other.code(), other.tail()))),
    }
}

fn signed_anywhere() -> Result<std::collections::BTreeSet<String>, Fault> {
    let mut out = std::collections::BTreeSet::new();
    for f in crate::local::all_files()?.into_iter().filter(|f| f.doc == Doc::Entry) {
        let bytes = crate::local::read(&f.at, Doc::Entry)?.ok_or_else(|| Fault::known(Known::FileMissing, f.at.display().to_string()))?;
        let e = zikaron_glue::book::check(&bytes).map_err(|t| Fault::known(Known::Ledger, format!("{} \u{b7} {t:?}", f.at.display())))?;
        if e.kind == zikaron_glue::book::Kind::History {
            out.extend(zikaron_glue::recordcheck::work_of(e.kind, &e.body).map(|c| c.to_ascii_lowercase()));
        }
    }
    Ok(out)
}

pub fn settle(live: &[String]) -> Result<(usize, usize), Fault> {
    let Some(room) = room() else { return Ok((0, 0)) };
    let loose = |r: &Row| !r.signed && !live.iter().any(|x| *x == placed(room, r));
    let Some(mut book) = read()?.filter(|b| b.rows.iter().any(loose)) else { return Ok((0, 0)) };
    let mut on_books = signed_anywhere()?;
    for r in book.rows.iter().filter(|r| r.signed && here(r)) {
        on_books.remove(&r.content.to_ascii_lowercase());
    }
    let mut marked = 0;
    for r in book.rows.iter_mut().filter(|r| loose(r) && on_books.contains(&r.content.to_ascii_lowercase())) {
        r.signed = true;
        marked += 1;
    }
    let (gone, kept): (Vec<Row>, Vec<Row>) = std::mem::take(&mut book.rows).into_iter().partition(loose);
    book.rows = kept;
    write(&book)?;
    gone.iter().for_each(discard_row);
    Ok((marked, gone.len()))
}

pub fn sweep() {
    let Some(room) = room() else { return };
    let Ok(listing) = std::fs::read_dir(room) else { return };
    for e in listing.flatten() {
        if zikaron_store::layout::is_tmp_file(&e.file_name().to_string_lossy(), e.file_type().is_ok_and(|t| t.is_file())) {
            discard(&e.path());
        }
    }
}

pub fn any() -> bool {
    ROOM.get().and_then(|r| std::fs::read_dir(r).ok()).is_some_and(|d| d.flatten().next().is_some())
}

pub fn to_carry() -> Option<Vec<u8>> {
    room()?;
    read().ok().flatten().map(|b| b.render())
}
