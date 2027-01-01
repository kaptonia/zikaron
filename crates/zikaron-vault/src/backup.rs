use crate::days::civil;
use crate::envelope::Doc;
use crate::kdf::Params;
use crate::roles::Role;
use zikaron::json::{self, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    BackupShape,
    BackupNotOurs,
    BackupTooNew,
    BackupPassword,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fault {
    pub what: Known,
    pub tail: String,
}

impl Fault {
    pub fn known(what: Known, tail: String) -> Fault {
        Fault { what, tail }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whose {
    Machine,
    Seat { id: String, seat: Role },
    Loose,
    Kept { n: usize },
    Left { id: String, seat: Role },
}

pub const MAGIC: &[u8] = b"zikaron-backup/1\n";
pub const APP: &str = "zikaron-desk";
pub const FORMAT: u64 = 1;
pub const EXT: &str = "zikaron";
pub const PASSWORD_MIN: usize = 8;

pub const NONCE: usize = 24;
pub const SALT: usize = 32;

pub fn file_stem(now: u64) -> String {
    let (y, m, d, _, _, _) = civil(now);
    format!("zikaron-backup-{y:04}-{m:02}-{d:02}")
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub created: u64,
    pub identities: usize,
    pub entries: usize,
    pub records: usize,
    pub held: usize,
}

#[derive(Clone)]
pub struct KeyOf {
    pub id: String,
    pub kind: String,
    pub account: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone)]
pub struct FileOf {
    pub whose: Whose,
    pub rel: String,
    pub doc: Doc,
    pub bytes: Vec<u8>,
}

pub struct Package {
    pub registry: Vec<u8>,
    pub primary: Option<(String, crate::keybox::PrimaryKind)>,
    pub keys: Vec<KeyOf>,
    pub machine: Vec<u8>,
    pub files: Vec<FileOf>,
    pub read_nets: Option<Vec<u8>>,
}

impl Drop for Package {
    fn drop(&mut self) {
        for k in self.keys.iter_mut() {
            crate::wipe::wipe(&mut k.bytes);
        }
    }
}

pub struct Wiped(pub Vec<u8>);

impl Drop for Wiped {
    fn drop(&mut self) {
        crate::wipe::wipe(&mut self.0);
    }
}

impl std::ops::Deref for Wiped {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

pub fn hex(b: &[u8]) -> String {
    zikaron::hexfmt::encode(b)
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    zikaron::hexfmt::decode(s)
}

pub fn s(v: &str) -> Value {
    Value::Str(v.to_string())
}

pub fn obj(m: Vec<(&str, Value)>) -> Value {
    let mut m: Vec<(String, Value)> = m.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    m.sort_by(|a, b| a.0.cmp(&b.0));
    Value::Obj(m)
}

pub fn text(v: &Value, k: &str) -> Option<String> {
    match v.member(k) {
        Some(Value::Str(x)) => Some(x.clone()),
        _ => None,
    }
}

pub fn whose_value(w: &Whose) -> Vec<(&'static str, Value)> {
    match w {
        Whose::Machine => vec![("whose", s("machine"))],
        Whose::Loose => vec![("whose", s("loose"))],
        Whose::Kept { n } => vec![("whose", s("kept")), ("n", Value::Int(*n as u64))],
        Whose::Seat { id, seat } => vec![("whose", s("seat")), ("id", s(id)), ("seat", s(seat.as_str()))],
        Whose::Left { id, seat } => vec![("whose", s("left")), ("id", s(id)), ("seat", s(seat.as_str()))],
    }
}

pub fn transcribe(b: &[u8]) -> String {
    zikaron::hexfmt::encode(b)
}

pub fn package_bytes(p: &Package) -> Vec<u8> {
    let keys: Vec<Value> = p.keys.iter().map(|k| obj(vec![("account", s(&k.account)), ("hex", s(&transcribe(&k.bytes))), ("id", s(&k.id)), ("kind", s(&k.kind))])).collect();
    let files: Vec<Value> = p
        .files
        .iter()
        .map(|f| {
            let mut m = whose_value(&f.whose);
            m.push(("rel", s(&f.rel)));
            m.push(("doc", s(f.doc.tag())));
            m.push(("hex", s(&transcribe(&f.bytes))));
            obj(m)
        })
        .collect();
    let primary = match &p.primary {
        Some((id, k)) => obj(vec![("id", s(id)), ("kind", s(k.as_str()))]),
        None => Value::Null,
    };
    let mut members = vec![
        ("app", s(APP)),
        ("files", Value::Arr(files)),
        ("format", Value::Int(FORMAT)),
        ("keys", Value::Arr(keys)),
        ("machine", s(&transcribe(&p.machine))),
        ("primary", primary),
    ];
    if let Some(b) = &p.read_nets {
        members.push(("readNetworks", s(&transcribe(b))));
    }
    members.push(("registry", s(&transcribe(&p.registry))));
    json::canon_bytes(&obj(members))
}

pub fn package_of(bytes: &[u8], machine_doc: impl Fn(&str) -> Option<Doc>) -> Result<Package, Fault> {
    let bad = |w: &str| Fault::known(Known::BackupShape, w.to_string());
    let v = json::parse(bytes).map_err(|_| bad("package"))?;
    if text(&v, "app").as_deref() != Some(APP) {
        return Err(Fault::known(Known::BackupNotOurs, String::new()));
    }
    let registry = text(&v, "registry").and_then(|x| unhex(&x)).ok_or_else(|| bad("registry"))?;
    let machine = text(&v, "machine").and_then(|x| unhex(&x)).ok_or_else(|| bad("machine"))?;
    let primary = match v.member("primary") {
        Some(Value::Null) | None => None,
        Some(p) => {
            let id = text(p, "id").ok_or_else(|| bad("primary"))?;
            let k = match text(p, "kind").as_deref() {
                Some("words") => crate::keybox::PrimaryKind::Words,
                Some("key-file") => crate::keybox::PrimaryKind::KeyFile,
                _ => return Err(bad("primary")),
            };
            Some((id, k))
        }
    };
    let mut keys = Vec::new();
    if let Some(Value::Arr(a)) = v.member("keys") {
        for k in a {
            keys.push(KeyOf {
                id: text(k, "id").ok_or_else(|| bad("key"))?,
                kind: text(k, "kind").ok_or_else(|| bad("key"))?,
                account: text(k, "account").ok_or_else(|| bad("key"))?,
                bytes: text(k, "hex").and_then(|x| unhex(&x)).ok_or_else(|| bad("key"))?,
            });
        }
    }
    let mut files = Vec::new();
    if let Some(Value::Arr(a)) = v.member("files") {
        for f in a {
            let whose = match text(f, "whose").as_deref() {
                Some("machine") => Whose::Machine,
                Some("loose") => Whose::Loose,
                Some("kept") => match f.member("n") {
                    Some(Value::Int(n)) if *n < 1_000_000 => Whose::Kept { n: *n as usize },
                    _ => return Err(bad("file")),
                },
                Some("seat") => {
                    let id = text(f, "id").ok_or_else(|| bad("file"))?;
                    let seat = match text(f, "seat").as_deref() {
                        Some(x) if x == Role::Author.as_str() => Role::Author,
                        Some(x) if x == Role::Grantee.as_str() => Role::Grantee,
                        _ => return Err(bad("file")),
                    };
                    Whose::Seat { id, seat }
                }
                _ => return Err(bad("file")),
            };
            let rel = text(f, "rel").ok_or_else(|| bad("file"))?;
            if !plain_member(&rel) {
                return Err(bad("file"));
            }
            let doc = text(f, "doc").and_then(|t| Doc::from_tag(&t)).filter(|d| !matches!(d, Doc::Registry | Doc::BackupIndex)).ok_or_else(|| bad("file"))?;
            let fits = match whose {
                Whose::Machine => machine_doc(&rel) == Some(doc),
                _ => crate::rooms::home_doc(&rel) == Some(doc),
            };
            if !fits {
                return Err(bad("file"));
            }
            let bytes = text(f, "hex").and_then(|x| unhex(&x)).ok_or_else(|| bad("file"))?;
            files.push(FileOf { whose, rel, doc, bytes });
        }
    }
    let read_nets = match v.member("readNetworks") {
        None => None,
        Some(x) => {
            let b = match x {
                Value::Str(t) => unhex(t).ok_or_else(|| bad("readNetworks"))?,
                _ => return Err(bad("readNetworks")),
            };
            crate::readnets::parse(&b).map_err(|_| bad("readNetworks"))?;
            Some(b)
        }
    };
    Ok(Package { registry, primary, keys, machine, files, read_nets })
}

pub fn plain_member(rel: &str) -> bool {
    rel.split('/').all(|x| !x.is_empty() && !x.ends_with(['.', ' ']) && !x.contains(['\\', ':', '\0']))
}

pub fn key_of(password: &str, salt: &[u8], k: Params) -> Result<[u8; 32], Fault> {
    let mut out = [0u8; 32];
    if !crate::crypto::scrypt(password.as_bytes(), salt, k.n, k.r, k.p, &mut out) {
        return Err(Fault::known(Known::BackupShape, format!("kdf n={} r={} p={}", k.n, k.r, k.p)));
    }
    Ok(out)
}

pub fn seal(package: &[u8], password: &str, created: u64, k: Params, n: &[u8; NONCE], salt: &[u8; SALT]) -> Result<Vec<u8>, Fault> {
    let header = json::canon_bytes(&obj(vec![
        ("app", s(APP)),
        ("created", Value::Int(created)),
        ("format", Value::Int(FORMAT)),
        ("kdf", obj(vec![("n", Value::Int(k.n as u64)), ("p", Value::Int(k.p as u64)), ("r", Value::Int(k.r as u64)), ("salt", s(&hex(salt)))])),
        ("nonce", s(&hex(n))),
    ]));
    let mut aad = MAGIC.to_vec();
    aad.extend_from_slice(&header);
    aad.push(b'\n');
    let mut key = key_of(password, salt, k)?;
    let ct = crate::crypto::xchacha_seal(&key, n, &aad, package);
    crate::wipe::wipe(&mut key);
    let ct = ct.ok_or_else(|| Fault::known(Known::BackupShape, "seal".to_string()))?;
    let mut out = aad;
    out.extend_from_slice(&ct);
    Ok(out)
}

pub fn open(bytes: &[u8], password: &str) -> Result<(u64, Wiped), Fault> {
    let not_ours = || Fault::known(Known::BackupNotOurs, String::new());
    if !bytes.starts_with(MAGIC) {
        return Err(not_ours());
    }
    let rest = &bytes[MAGIC.len()..];
    let nl = rest.iter().position(|b| *b == b'\n').ok_or_else(not_ours)?;
    let header = &rest[..nl];
    let h = json::parse(header).map_err(|_| not_ours())?;
    if text(&h, "app").as_deref() != Some(APP) {
        return Err(not_ours());
    }
    match h.member("format") {
        Some(Value::Int(f)) if *f == FORMAT => {}
        Some(Value::Int(f)) if *f > FORMAT => return Err(Fault::known(Known::BackupTooNew, f.to_string())),
        _ => return Err(Fault::known(Known::BackupShape, "format".to_string())),
    }
    let created = match h.member("created") {
        Some(Value::Int(t)) => *t,
        _ => return Err(Fault::known(Known::BackupShape, "created".to_string())),
    };
    let kdf = h.member("kdf").ok_or_else(|| Fault::known(Known::BackupShape, "kdf".to_string()))?;
    let num = |k: &str| match kdf.member(k) {
        Some(Value::Int(n)) => usize::try_from(*n).ok(),
        _ => None,
    };
    let (Some(n), Some(r), Some(p)) = (num("n"), num("r"), num("p")) else {
        return Err(Fault::known(Known::BackupShape, "kdf".to_string()));
    };
    if !crate::kdf::in_range(n, r, p) {
        return Err(Fault::known(Known::BackupShape, format!("kdf n={n} r={r} p={p}")));
    }
    let salt = text(kdf, "salt").and_then(|x| unhex(&x)).ok_or_else(|| Fault::known(Known::BackupShape, "salt".to_string()))?;
    let nonce = text(&h, "nonce").and_then(|x| unhex(&x)).filter(|x| x.len() == NONCE).ok_or_else(|| Fault::known(Known::BackupShape, "nonce".to_string()))?;
    let aad = &bytes[..MAGIC.len() + nl + 1];
    let body = &bytes[MAGIC.len() + nl + 1..];
    let mut key = key_of(password, &salt, Params { n, r, p })?;
    let mut nn = [0u8; NONCE];
    nn.copy_from_slice(&nonce);
    let plain = crate::crypto::xchacha_open(&key, &nn, aad, body);
    crate::wipe::wipe(&mut key);
    let plain = plain.ok_or_else(|| Fault::known(Known::BackupPassword, String::new()))?;
    Ok((created, Wiped(plain)))
}

pub fn summary_of(p: &Package, created: u64) -> Summary {
    let identities = crate::identities::Book::parse(&p.registry).map(|b| b.lines.len()).unwrap_or(0);
    let mut out = Summary { created, identities, ..Summary::default() };
    for f in &p.files {
        match f.doc {
            Doc::Entry => {
                out.entries += 1;
                if zikaron_ledger::book::check(&f.bytes).map(|e| e.kind == zikaron_ledger::book::Kind::History).unwrap_or(false) {
                    out.records += 1;
                }
            }
            Doc::Held => out.held += 1,
            _ => {}
        }
    }
    out
}

pub const INDEX_FORM: &str = "zikaron-desk/backup-index/1";

pub fn index_bytes(at: u64, held: &[(Doc, String)]) -> Vec<u8> {
    let mut items: Vec<String> = held.iter().filter(|(d, _)| matches!(d, Doc::Entry | Doc::Held)).map(|(d, l)| format!("{}:{l}", d.tag())).collect();
    items.sort();
    items.dedup();
    json::canon_bytes(&obj(vec![("at", Value::Int(at)), ("form", s(INDEX_FORM)), ("items", Value::Arr(items.into_iter().map(Value::Str).collect()))]))
}
