use crate::deploy;
use crate::keep::{self, Logs};
use crate::plan::{self, Plan};
use crate::shelf::Shelf;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use zikaron::json::Value;
use zikaron::{cryptox, hexfmt};
use zikaron_ledger::book::{self, Law};
use zikaron_ledger::facegate;
use zikaron_vault::backup::{self, FileOf, KeyOf, Package, Whose};
use zikaron_vault::envelope::{self as env, Doc, Expect, Ident, Label, Owner};
use zikaron_vault::family::{self, ENTROPY_BYTES};
use zikaron_vault::identities::{Book, Kind, Line, Office, NO_BACKUP_AT, NO_LABEL};
use zikaron_vault::keybox::{self, LocalKey, Plain, PrimaryKind, RecoverySeal, Vault};
use zikaron_vault::names::{Logical, NameKey};
use zikaron_vault::places::{self, ACCOUNT};
use zikaron_vault::queue::{self, Queue};
use zikaron_vault::roles::Role;
use zikaron_vault::{ground, rooms, unfetched, words, Code, Trouble};

const MACHINE_ROOMS: [(&str, &str, Doc); 2] = [(rooms::RECORDS_DIR, rooms::RECORDS_FILE, Doc::Records), (env::KITS_DIR, rooms::LINKS_FILE, Doc::KitLinks)];

pub fn vault(shelf: &Arc<Shelf>) -> Vault {
    Vault::new(std::path::PathBuf::new(), places::keybox_file_for(ACCOUNT), places::keybox_lock_file_for(ACCOUNT), shelf.clone())
}

pub fn index_key() -> String {
    format!("{}/{}", rooms::INDEX_DIR, rooms::INDEX_FILE)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub role: Role,
    pub dir: String,
    pub number: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paper {
    pub doc: Doc,
    pub logical: String,
    pub bytes: Vec<u8>,
}

struct Sealer<'a> {
    shelf: &'a Shelf,
    local: LocalKey,
    names: NameKey,
}

impl<'a> Sealer<'a> {
    fn new(shelf: &'a Shelf) -> Result<Sealer<'a>, Trouble> {
        Ok(Sealer { shelf, local: keybox::local_key()?, names: keybox::name_key()? })
    }

    fn put(&self, key: &str, id: &Ident, plain: &[u8]) -> Result<(), Trouble> {
        let mut nonce = [0u8; env::NONCE];
        self.shelf.fill(&mut nonce)?;
        self.shelf.set(key, env::envelope(self.local.bytes(), id, &nonce, plain)?);
        Ok(())
    }

    fn machine(&self, key: &str, doc: Doc, plain: &[u8]) -> Result<(), Trouble> {
        self.put(key, &Ident { owner: Owner::Machine, doc, logical: key.to_string() }, plain)
    }

    fn machine_read(&self, key: &str, doc: Doc) -> Result<Option<Vec<u8>>, Trouble> {
        let Some(b) = self.shelf.get(key) else { return Ok(None) };
        let ex = Expect { owner: Some(Owner::Machine), doc, rel: Some(key.to_string()) };
        env::open_with(&self.local, &ex, &b, key, Some(&self.names)).map(Some)
    }

    fn paper(&self, room: &Room, doc: Doc, rel: &str, plain: &[u8]) -> Result<(), Trouble> {
        if doc == Doc::HomeLabel {
            return self.put(&format!("{}/{}", room.dir, env::label_rel()), &env::label_ident(), plain);
        }
        let logical = env::logical_rel(doc, rel, plain)?;
        let at = env::disk_rel(doc, &logical, &self.names)?;
        self.put(&format!("{}/{at}", room.dir), &Ident { owner: Owner::Home(room.number.clone()), doc, logical }, plain)
    }

    fn papers(&self, room: &Room) -> Result<Vec<Paper>, Trouble> {
        let head = format!("{}/", room.dir);
        let mut out = Vec::new();
        for key in self.shelf.keys() {
            let Some(rel) = key.strip_prefix(&head) else { continue };
            let Some(doc) = rooms::home_doc(rel) else { continue };
            let raw = self.shelf.get(&key).unwrap_or_default();
            let owner = if doc == Doc::HomeLabel { Owner::Label } else { Owner::Home(room.number.clone()) };
            let bytes = env::open_with(&self.local, &Expect { owner: Some(owner), doc, rel: Some(rel.to_string()) }, &raw, &key, Some(&self.names))?;
            let logical = if doc == Doc::HomeLabel { env::label_rel() } else { env::logical_rel(doc, rel, &bytes)? };
            out.push(Paper { doc, logical, bytes });
        }
        Ok(out)
    }

    fn room(&self, id: &str, role: Role) -> Result<Option<Room>, Trouble> {
        let dir = self.dir(id, role);
        let at = format!("{dir}/{}", env::label_rel());
        let Some(raw) = self.shelf.get(&at) else { return Ok(None) };
        let ex = Expect { owner: Some(Owner::Label), doc: Doc::HomeLabel, rel: Some(env::label_rel()) };
        let plain = env::open_with(&self.local, &ex, &raw, &at, None)?;
        let label = Label::parse(&plain).ok_or_else(|| Trouble::new(Code::SettingsShape, at))?;
        Ok(Some(Room { role, dir, number: label.number }))
    }

    fn dir(&self, id: &str, role: Role) -> String {
        format!("{}/{}", self.names.name(Logical::Home(id)), role.as_str())
    }

    fn open_room(&self, id: &str, role: Role, label: Option<Label>) -> Result<Room, Trouble> {
        let label = match label {
            Some(l) => l,
            None => {
                let mut n = [0u8; 16];
                self.shelf.fill(&mut n)?;
                Label::numbered(n, Some((id.to_string(), role.as_str().to_string())))
            }
        };
        let room = Room { role, dir: self.dir(id, role), number: label.number.clone() };
        self.paper(&room, Doc::HomeLabel, &env::label_rel(), &label.to_bytes())?;
        Ok(room)
    }

    fn registry(&self, book: &Book) -> Result<(), Trouble> {
        self.machine(&places::registry_file_for(ACCOUNT), Doc::Registry, &book.to_bytes())
    }
}

pub struct Key([u8; 32]);

impl Drop for Key {
    fn drop(&mut self) {
        zikaron_vault::wipe::wipe(&mut self.0);
    }
}

impl Key {
    pub fn sign_tx(&self, tx: &zikaron_webread::send::Unsigned) -> Option<(Vec<u8>, [u8; 32])> {
        crate::pay::signed(tx, &self.0)
    }

    pub fn address(&self) -> Option<[u8; 20]> {
        cryptox::address_of_privkey(&self.0)
    }

    pub fn sign_entry(&self, preimage: &[u8], domain: &str) -> Result<String, Trouble> {
        let (_, digest) = zikaron::entry::presig_and_digest(preimage, domain);
        let (r, s, v) = cryptox::sign_digest(&self.0, &digest).ok_or_else(|| Trouble::new(Code::KeyMalformed, domain.to_string()))?;
        Ok(hexfmt::encode(&[&r[..], &s[..], &[v]].concat()))
    }
}

pub struct Words(pub [u8; ENTROPY_BYTES]);

impl Drop for Words {
    fn drop(&mut self) {
        zikaron_vault::wipe::wipe(&mut self.0);
    }
}

impl Words {
    pub fn fresh(shelf: &Shelf) -> Result<Words, Trouble> {
        let mut e = [0u8; ENTROPY_BYTES];
        shelf.fill(&mut e)?;
        Ok(Words(e))
    }

    pub fn list(&self) -> Vec<String> {
        words::phrase_of(&self.0).split(' ').map(str::to_string).collect()
    }

    fn key(&self, role: Role) -> Result<Key, Trouble> {
        words::derive(&self.0, &family::path(role)).filter(cryptox::in_range).map(Key).ok_or_else(|| Trouble::new(Code::KeyMalformed, role.as_str().to_string()))
    }

    pub fn address(&self) -> Result<[u8; 20], Trouble> {
        self.key(Role::Author)?.address().ok_or_else(|| Trouble::new(Code::KeyMalformed, String::new()))
    }
}

fn key_slot(address: &[u8; 20]) -> String {
    places::key_slot_for(ACCOUNT, &hexfmt::encode(address))
}

fn missing(slot: &str) -> Trouble {
    Trouble::new(Code::KeyboxSlot, slot.to_string())
}

pub struct Sealing {
    kind: PrimaryKind,
    secrets: Vec<Plain>,
    seals: Vec<RecoverySeal>,
}

impl Sealing {
    pub fn of_words(w: &Words) -> Result<Sealing, Trouble> {
        let secrets = vec![Plain::new(w.0.to_vec()), Plain::new(w.key(Role::Author)?.0.to_vec()), Plain::new(w.key(Role::Grantee)?.0.to_vec())];
        Ok(Sealing { kind: PrimaryKind::Words, secrets, seals: Vec::new() })
    }

    pub fn one_more(&mut self, shelf: &Arc<Shelf>) -> Result<bool, Trouble> {
        if let Some(secret) = self.secrets.get(self.seals.len()) {
            self.seals.push(keybox::recovery_seal(&vault(shelf), self.kind, self.seals.len(), secret)?);
        }
        Ok(self.seals.len() == self.secrets.len())
    }

    fn keep(self, shelf: &Arc<Shelf>, id: &str) -> Result<(), Trouble> {
        keybox::keep_recovery(&vault(shelf), id, self.kind, self.seals)
    }
}

pub fn add_words(shelf: &Arc<Shelf>, w: &Words, sealing: Sealing, chain: Option<deploy::Row>, unchecked: bool, now: u64) -> Result<(), Trouble> {
    let v = vault(shelf);
    let (author, grantee) = (w.key(Role::Author)?, w.key(Role::Grantee)?);
    let malformed = || Trouble::new(Code::KeyMalformed, String::new());
    let (a, g) = (author.address().ok_or_else(malformed)?, grantee.address().ok_or_else(malformed)?);
    let id = hexfmt::encode(&a);
    let seed = places::seed_slot_for(ACCOUNT, &id);
    keybox::put(&v, &seed, &w.0)?;
    sealing.keep(shelf, &id)?;
    for (address, key) in [(&a, &author), (&g, &grantee)] {
        let slot = key_slot(address);
        keybox::put(&v, &slot, &key.0)?;
        if keybox::get(&v, &slot)?.as_deref() != Some(&key.0[..]) {
            return Err(missing(&slot));
        }
    }
    let s = Sealer::new(shelf)?;
    let line = Line {
        author: Some(a),
        grantee: Some(g),
        author_office: None,
        grantee_office: None,
        author_home: s.dir(&id, Role::Author),
        grantee_home: s.dir(&id, Role::Grantee),
        backed_words: true,
        backed_file: false,
        backup_at: NO_BACKUP_AT.into(),
        label: NO_LABEL.into(),
        created: zikaron_vault::days::utc(now),
        network: chain.map(|c| Value::Obj(vec![("name".into(), Value::Str(c.name.into()))])),
        reroot_of: None,
        last_seat: None,
        id: id.clone(),
    };
    for role in Role::ALL {
        let room = s.open_room(&id, role, None)?;
        if unchecked {
            s.paper(&room, Doc::Unfetched, &unfetched::rel(), &unfetched::render(&unfetched::State::Unfetched))?;
        }
    }
    s.registry(&Book { current: Some((id, Role::Author.as_str())), lines: vec![line], left: Vec::new(), upgraded: false })
}

pub struct Bundle {
    package: Package,
    pub created: u64,
    book: Book,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Content {
    pub entries: usize,
    pub records: usize,
}

impl Bundle {
    pub fn open(bytes: &[u8], password: &str) -> Result<Bundle, backup::Fault> {
        let (created, plain) = backup::open(bytes, password)?;
        let machine = |rel: &str| MACHINE_ROOMS.iter().find(|(d, f, _)| rel == format!("{d}/{f}")).map(|(_, _, doc)| *doc);
        let package = backup::package_of(&plain, machine)?;
        let shape = |w: String| backup::Fault::known(backup::Known::BackupShape, w);
        let book = Book::parse(&package.registry).map_err(shape)?;
        Ok(Bundle { package, created, book })
    }

    pub fn identities(&self) -> usize {
        self.book.lines.len()
    }

    pub fn writers(&self) -> Vec<String> {
        self.book.lines.iter().filter(|l| l.author.is_some()).map(|l| l.id.clone()).collect()
    }

    fn files<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a FileOf> {
        self.package.files.iter().filter(move |f| matches!(&f.whose, Whose::Seat { id: i, .. } if i.eq_ignore_ascii_case(id)))
    }

    pub fn content(&self, id: &str) -> Content {
        let entries: Vec<&FileOf> = self.files(id).filter(|f| f.doc == Doc::Entry).collect();
        Content { entries: entries.len(), records: entries.iter().filter(|f| book::check(&f.bytes).is_ok_and(|e| e.kind == book::Kind::History)).count() }
    }

    pub fn holds_all(&self, id: &str, items: &[Vec<u8>]) -> bool {
        let held: BTreeSet<&Vec<u8>> = self.files(id).filter(|f| f.doc == Doc::Entry).map(|f| &f.bytes).collect();
        items.iter().all(|i| held.contains(i))
    }

    fn line(&self, id: &str) -> Result<&Line, Trouble> {
        self.book.lines.iter().find(|l| l.id == id).ok_or_else(|| Trouble::new(Code::IdentitiesShape, id.to_string()))
    }

    fn keys<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a KeyOf> {
        self.package.keys.iter().filter(move |k| k.id == id)
    }

    fn office_slot(&self, id: &str) -> Result<String, Trouble> {
        let office = self.line(id)?.office(Role::Author.as_str()).ok_or_else(|| Trouble::new(Code::IdentitiesShape, "author"))?;
        Ok(key_slot(&office.current))
    }

    pub fn sealing(&self, id: &str) -> Result<Sealing, Trouble> {
        if let Some(k) = self.keys(id).next().filter(|k| k.kind == "words") {
            return Sealing::of_words(&Words(<[u8; ENTROPY_BYTES]>::try_from(k.bytes.as_slice()).map_err(|_| Trouble::new(Code::IdentitiesShape, "key"))?));
        }
        let slot = self.office_slot(id)?;
        let held = self.keys(id).find(|k| k.account == slot).ok_or_else(|| missing(&slot))?;
        Ok(Sealing { kind: PrimaryKind::KeyFile, secrets: vec![Plain::new(held.bytes.clone())], seals: Vec::new() })
    }

    pub fn land(&self, shelf: &Arc<Shelf>, id: &str, sealing: Sealing) -> Result<(), Trouble> {
        let bad = |w: &str| Trouble::new(Code::IdentitiesShape, w.to_string());
        let line = self.line(id)?;
        let v = vault(shelf);
        for k in self.keys(id) {
            if k.kind == "words" {
                let w = Words(<[u8; ENTROPY_BYTES]>::try_from(k.bytes.as_slice()).map_err(|_| bad("key"))?);
                keybox::put(&v, &places::seed_slot_for(ACCOUNT, &line.id), &w.0)?;
                for role in Role::ALL {
                    let key = w.key(role)?;
                    keybox::put(&v, &key_slot(&key.address().ok_or_else(|| bad("key"))?), &key.0)?;
                }
            } else {
                keybox::put(&v, &k.account, &k.bytes)?;
            }
        }
        let slot = self.office_slot(id)?;
        keybox::get(&v, &slot)?.ok_or_else(|| missing(&slot))?;
        sealing.keep(shelf, &line.id)?;
        let s = Sealer::new(shelf)?;
        let mut line = line.clone();
        for role in Role::ALL {
            if line.address(role.as_str()).is_none() {
                continue;
            }
            match role {
                Role::Author => line.author_home = s.dir(&line.id, role),
                Role::Grantee => line.grantee_home = s.dir(&line.id, role),
            }
            let mine: Vec<&FileOf> = self.files(id).filter(|f| matches!(f.whose, Whose::Seat { seat, .. } if seat == role)).collect();
            let label = match mine.iter().find(|f| f.doc == Doc::HomeLabel) {
                Some(f) => Some(Label::parse(&f.bytes).ok_or_else(|| bad(env::LABEL_FILE))?),
                None if mine.is_empty() => None,
                None => return Err(bad(env::LABEL_FILE)),
            };
            let room = s.open_room(&line.id, role, label)?;
            for f in mine.iter().filter(|f| !matches!(f.doc, Doc::HomeLabel | Doc::Unfetched)) {
                s.paper(&room, f.doc, &f.rel, &f.bytes)?;
            }
            s.paper(&room, Doc::Unfetched, &unfetched::rel(), &unfetched::render(&unfetched::State::Unfetched))?;
        }
        for (dir, file, doc) in MACHINE_ROOMS {
            let rel = format!("{dir}/{file}");
            if let Some(f) = self.package.files.iter().find(|f| f.whose == Whose::Machine && f.rel == rel) {
                s.machine(&rel, doc, &f.bytes)?;
            }
        }
        if !self.package.machine.is_empty() {
            s.machine(&places::machine_file_for(ACCOUNT), Doc::MachineSealed, &self.package.machine)?;
        }
        if let Some(b) = &self.package.read_nets {
            shelf.set(zikaron_vault::readnets::FILE, b.clone());
        }
        let held: Vec<(Doc, String)> = self.files(id).map(|f| (f.doc, f.rel.clone())).collect();
        s.machine(&index_key(), Doc::BackupIndex, &backup::index_bytes(self.created, &held))?;
        s.registry(&Book { current: Some((line.id.clone(), Role::Author.as_str())), lines: vec![line], left: Vec::new(), upgraded: false })
    }
}

pub struct Exported {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub held: Vec<(Doc, String)>,
}

pub struct Unproved {
    made: Exported,
    plain: backup::Wiped,
}

fn not_made(f: backup::Fault) -> Trouble {
    Trouble::new(Code::ContentShape, format!("{:?} {}", f.what, f.tail))
}

impl Unproved {
    pub fn proved(self, password: &str) -> Result<Exported, Trouble> {
        let (_, again) = backup::open(&self.made.bytes, password).map_err(not_made)?;
        if again.0 != self.plain.0 {
            return Err(Trouble::new(Code::ContentShape, "backup"));
        }
        Ok(self.made)
    }
}

pub struct Who {
    pub id: String,
    pub root: [u8; 20],
    pub office: Office,
    pub line: Line,
    pub rooms: Vec<Room>,
    pub items: Vec<Vec<u8>>,
    pub queue: Queue,
    pub mark: Option<unfetched::State>,
    pub plan: Plan,
    pub words: bool,
    pub chains: BTreeSet<u64>,
    pub other_registry: bool,
    pub logs: Rc<Logs>,
    kept: BTreeSet<(&'static str, String)>,
    backed: Option<(u64, BTreeSet<(&'static str, String)>)>,
}

impl Who {
    pub fn read(shelf: &Arc<Shelf>, chain: u64) -> Result<Option<Who>, Trouble> {
        let s = Sealer::new(shelf)?;
        let registry = places::registry_file_for(ACCOUNT);
        let Some(b) = s.machine_read(&registry, Doc::Registry)? else { return Ok(None) };
        let book = Book::parse(&b).map_err(|w| Trouble::new(Code::IdentitiesShape, w))?;
        let Some(line) = book.lines.into_iter().next() else { return Ok(None) };
        let root = line.author.ok_or_else(|| Trouble::new(Code::IdentitiesShape, "author"))?;
        let office = line.office(Role::Author.as_str()).unwrap_or(Office::root(root));
        let mut who = Who {
            id: line.id.clone(),
            root,
            office,
            rooms: Vec::new(),
            items: Vec::new(),
            queue: Queue { chain, ..Queue::default() },
            mark: None,
            plan: Plan::default(),
            words: keybox::present(&vault(shelf), &places::seed_slot_for(ACCOUNT, &line.id))?,
            chains: BTreeSet::new(),
            other_registry: false,
            logs: Rc::default(),
            kept: BTreeSet::new(),
            backed: None,
            line,
        };
        for role in Role::ALL {
            let Some(room) = s.room(&who.id, role)? else { continue };
            for p in s.papers(&room)? {
                if matches!(p.doc, Doc::Entry | Doc::Held) {
                    who.kept.insert((p.doc.tag(), p.logical.clone()));
                }
                if role != Role::Author {
                    continue;
                }
                match p.doc {
                    Doc::Entry => who.items.push(p.bytes),
                    Doc::Queue => who.queue = Queue::parse(&p.bytes, chain).map_err(|e| Trouble::new(Code::QueueShape, format!("{e:?}")))?,
                    Doc::Unfetched if p.logical == unfetched::rel() => who.mark = Some(unfetched::of_plain(&p.bytes, &p.logical)?),
                    Doc::Settings => {
                        let ground = zikaron::json::parse(&p.bytes).map(|v| ground::of_settings(&v)).unwrap_or_default();
                        who.chains.extend(ground.chains());
                        let ours = deploy::row(chain).map(|r| r.registry_at());
                        who.other_registry |= ground.window_of(chain).is_some_and(|(at, _)| Some(at) != ours);
                    }
                    _ => {}
                }
            }
            who.rooms.push(room);
        }
        let q = &who.queue;
        who.chains.extend(q.items.iter().map(|i| i.chain).chain(q.anchored.iter().map(|(_, c)| *c)).chain(q.blocks.iter().map(|b| b.chain)).filter(|c| *c != 0));
        if let Some(b) = s.machine_read(plan::KEY, Doc::Plan)? {
            who.plan = Plan::parse(&b).ok_or_else(|| Trouble::new(Code::SettingsShape, plan::KEY))?;
        }
        who.logs = Rc::new(s.machine_read(keep::KEY, Doc::LastAudit).ok().flatten().and_then(|b| Logs::parse(&b)).unwrap_or_default());
        if let Some(b) = s.machine_read(&index_key(), Doc::BackupIndex)? {
            who.backed = index_of(&b);
        }
        Ok(Some(who))
    }

    pub fn author_room(&self) -> Result<&Room, Trouble> {
        self.rooms.iter().find(|r| r.role == Role::Author).ok_or_else(|| Trouble::new(Code::FileMissing, Role::Author.as_str()))
    }

    pub fn checked(&self) -> bool {
        self.mark.is_none()
    }

    pub fn unserved(&self, served: u64) -> Vec<u64> {
        self.chains.iter().copied().filter(|c| *c != served || self.other_registry).collect()
    }

    pub fn home_elsewhere(&self, chain: u64) -> Option<u64> {
        facegate::last_home(&self.items).filter(|c| *c != chain)
    }

    pub fn mark_as(&mut self, shelf: &Arc<Shelf>, mark: Option<unfetched::State>) -> Result<(), Trouble> {
        let s = Sealer::new(shelf)?;
        let room = self.author_room()?;
        match &mark {
            Some(m) => s.paper(room, Doc::Unfetched, &unfetched::rel(), &unfetched::render(m))?,
            None => shelf.drop_key(&format!("{}/{}", room.dir, env::disk_rel(Doc::Unfetched, &unfetched::rel(), &s.names)?)),
        }
        self.mark = mark;
        Ok(())
    }

    pub fn put_queue(&self, shelf: &Arc<Shelf>) -> Result<(), Trouble> {
        Sealer::new(shelf)?.paper(self.author_room()?, Doc::Queue, &format!("{}/{}", env::SETTINGS_DIR, queue::FILE), &self.queue.to_bytes())
    }

    pub fn put_logs(&self, shelf: &Arc<Shelf>) -> Result<(), Trouble> {
        Sealer::new(shelf)?.machine(keep::KEY, Doc::LastAudit, &self.logs.to_bytes())
    }

    pub fn backed_at(&self) -> Option<u64> {
        self.backed.as_ref().map(|(at, _)| *at)
    }

    pub fn since_backup(&self) -> usize {
        match &self.backed {
            Some((_, held)) => self.kept.difference(held).count(),
            None => self.kept.len(),
        }
    }

    pub fn entries(&self) -> usize {
        self.kept.iter().filter(|(t, _)| *t == Doc::Entry.tag()).count()
    }

    pub fn records(&self) -> usize {
        self.items.iter().filter(|b| book::check(b).is_ok_and(|e| e.kind == book::Kind::History)).count()
    }

    pub fn rooted(&self) -> bool {
        !self.items.is_empty()
    }

    pub fn key(&self, shelf: &Arc<Shelf>) -> Result<Key, Trouble> {
        let slot = key_slot(&self.office.current);
        let mut raw = keybox::get(&vault(shelf), &slot)?.ok_or_else(|| missing(&slot))?;
        let key = <[u8; 32]>::try_from(raw.as_slice()).ok().filter(cryptox::in_range).map(Key);
        zikaron_vault::wipe::wipe(&mut raw);
        key.filter(|k| k.address() == Some(self.office.current)).ok_or_else(|| Trouble::new(Code::KeyMalformed, slot))
    }

    pub fn write(&mut self, shelf: &Arc<Shelf>, entry_type: &str, body: Value, now: u64) -> Result<String, Trouble> {
        let refused = |w: String| Trouble::new(Code::Ledger, w);
        let (seq, prev) = match book::root_of(&self.items) {
            Err(book::NoRoot::Empty) if entry_type == book::Kind::Genesis.as_str() && self.items.is_empty() => (0, None),
            Err(e) => return Err(refused(format!("{e:?}"))),
            Ok(root) => {
                let (seq, prev) = book::tip(&root, &self.items).map_err(|e| refused(format!("{e:?}")))?;
                (seq, Some(prev))
            }
        };
        let key = self.key(shelf)?;
        let author = hexfmt::encode(&self.office.current);
        let entry = match book::seal(Law::Two, &author, entry_type, seq, prev.as_deref(), body, |pre, domain| key.sign_entry(pre, domain)) {
            book::Sealed::Done(e) => e,
            book::Sealed::Signer(t) => return Err(t),
            book::Sealed::Refused(t) => return Err(refused(t.as_str().to_string())),
        };
        match book::new_findings(&self.items, &entry.bytes, None) {
            Ok(names) if names.is_empty() => {}
            other => return Err(refused(format!("{other:?}"))),
        }
        let s = Sealer::new(shelf)?;
        let room = self.author_room()?.clone();
        s.paper(&room, Doc::Entry, "", &entry.bytes)?;
        self.items.push(entry.bytes.clone());
        self.kept.insert((Doc::Entry.tag(), env::logical_rel(Doc::Entry, "", &entry.bytes)?));
        let id = entry.id_hex();
        let place = queue::places_of(&self.items).get(&id.to_ascii_lowercase()).copied();
        self.queue.push_placed(&id, place.is_some_and(|p| p.alone), place.and_then(|p| p.carried_on), &[], now);
        self.put_queue(shelf)?;
        Ok(id)
    }

    pub fn plan_for(&mut self, shelf: &Arc<Shelf>, plan: Plan) -> Result<(), Trouble> {
        Sealer::new(shelf)?.machine(plan::KEY, Doc::Plan, &plan.to_bytes())?;
        self.plan = plan;
        Ok(())
    }

    pub fn words_of(&self, shelf: &Arc<Shelf>) -> Result<Option<Words>, Trouble> {
        let slot = places::seed_slot_for(ACCOUNT, &self.id);
        let Some(b) = keybox::get(&vault(shelf), &slot)? else { return Ok(None) };
        <[u8; ENTROPY_BYTES]>::try_from(b.as_slice()).map(|e| Some(Words(e))).map_err(|_| Trouble::new(Code::KeyMalformed, slot))
    }

    fn package(&self, shelf: &Arc<Shelf>) -> Result<Package, Trouble> {
        let v = vault(shelf);
        let s = Sealer::new(shelf)?;
        let mut keys: Vec<KeyOf> = Vec::new();
        let mut have: BTreeSet<String> = BTreeSet::new();
        if let Some(w) = self.words_of(shelf)? {
            for role in Role::ALL {
                have.extend(w.key(role)?.address().map(|a| key_slot(&a)));
            }
            keys.push(KeyOf { id: self.id.clone(), kind: "words".into(), account: places::seed_slot_for(ACCOUNT, &self.id), bytes: w.0.to_vec() });
        } else if self.line.kind() == Kind::Words {
            return Err(missing(&places::seed_slot_for(ACCOUNT, &self.id)));
        }
        for role in Role::ALL {
            let Some(o) = self.line.office(role.as_str()) else { continue };
            for (needed, a) in std::iter::once((true, &o.current)).chain(o.former.iter().chain(o.next.iter()).map(|a| (false, a))) {
                let slot = key_slot(a);
                if !have.insert(slot.clone()) {
                    continue;
                }
                match keybox::get(&v, &slot)? {
                    Some(b) => keys.push(KeyOf { id: self.id.clone(), kind: "key".into(), account: slot, bytes: b }),
                    None if needed => return Err(missing(&slot)),
                    None => {}
                }
            }
        }
        let mut files = Vec::new();
        for room in &self.rooms {
            files.extend(s.papers(room)?.into_iter().map(|p| FileOf { whose: Whose::Seat { id: self.id.clone(), seat: room.role }, rel: p.logical, doc: p.doc, bytes: p.bytes }));
        }
        for (dir, file, doc) in MACHINE_ROOMS {
            let rel = format!("{dir}/{file}");
            files.extend(s.machine_read(&rel, doc)?.map(|bytes| FileOf { whose: Whose::Machine, rel, doc, bytes }));
        }
        let book = Book { current: Some((self.id.clone(), Role::Author.as_str())), lines: vec![self.line.clone()], left: Vec::new(), upgraded: false };
        Ok(Package {
            registry: book.to_bytes(),
            primary: keybox::primary(&v)?,
            keys,
            machine: s.machine_read(&places::machine_file_for(ACCOUNT), Doc::MachineSealed)?.unwrap_or_default(),
            files,
            read_nets: shelf.get(zikaron_vault::readnets::FILE),
        })
    }

    pub fn export(&self, shelf: &Arc<Shelf>, password: &str, now: u64) -> Result<Exported, Trouble> {
        self.sealed(shelf, password, now)?.proved(password)
    }

    pub fn sealed(&self, shelf: &Arc<Shelf>, password: &str, now: u64) -> Result<Unproved, Trouble> {
        let package = self.package(shelf)?;
        let plain = backup::Wiped(backup::package_bytes(&package));
        let (mut nonce, mut salt) = ([0u8; backup::NONCE], [0u8; backup::SALT]);
        shelf.fill(&mut nonce)?;
        shelf.fill(&mut salt)?;
        let bytes = backup::seal(&plain, password, now, keybox::params(), &nonce, &salt).map_err(not_made)?;
        Ok(Unproved { made: Exported { bytes, at: now, held: package.files.iter().map(|f| (f.doc, f.rel.clone())).collect() }, plain })
    }

    pub fn backed_up(&mut self, shelf: &Arc<Shelf>, e: &Exported) -> Result<(), Trouble> {
        let b = backup::index_bytes(e.at, &e.held);
        Sealer::new(shelf)?.machine(&index_key(), Doc::BackupIndex, &b)?;
        self.backed = index_of(&b);
        Ok(())
    }
}

fn index_of(b: &[u8]) -> Option<(u64, BTreeSet<(&'static str, String)>)> {
    let v = zikaron::json::parse(b).ok()?;
    if v.member("form")?.as_str()? != backup::INDEX_FORM {
        return None;
    }
    let held = v.member("items")?.as_arr()?.iter().map(|x| x.as_str()?.split_once(':').and_then(|(d, l)| Some((Doc::from_tag(d)?.tag(), l.to_string())))).collect::<Option<BTreeSet<_>>>()?;
    Some((v.member("at")?.as_int()?, held))
}
