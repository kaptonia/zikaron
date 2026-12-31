use super::Hand;
use crate::action::{Action, Applied, ImportForm};
use crate::fault::Fault;
use crate::identity::NO_BACKUP_AT;
use crate::lang::{fill1, Key};
use crate::machine::Backed;
use crate::shown::said::{Line, Voice};
use crate::task::{Done, Kind, Keystore};

pub(super) struct Backup {
    before: Option<Backed>,
    failed: Option<u64>,
    made: Option<String>,
    held: Option<Backed>,
    stored: bool,
}

pub(super) struct KeyFile {
    id: Option<String>,
    rows: Vec<(String, (bool, String))>,
    made: Option<String>,
    stored: bool,
}

pub(super) fn waits_for_the_host(d: &Done) -> bool {
    matches!(d, Done::BackupMade { .. } | Done::Keystore(Keystore::BackedUp { .. }))
}

fn said_of(f: &Fault) -> String {
    format!("{} \u{b7} {}", f.said(), f.tail())
}

fn exported(key: Key, path: &str) -> Line {
    Line::plain(fill1(key, &crate::shown::width::file_name(path)), Voice::Note)
}

impl Hand {
    pub(super) fn backup_before(&self, a: &Action) -> Option<Backup> {
        let sh = &self.shell;
        matches!(a, Action::ExportBackup { .. }).then(|| Backup { before: sh.machine.backup.clone(), failed: sh.machine.backup_failed, made: None, held: None, stored: false })
    }

    pub(super) fn key_before(&self, a: &Action) -> Option<KeyFile> {
        let id = match a {
            Action::BackupKey { .. } => Some(self.shell.identities.as_ref().and_then(crate::identity::now_row).map(|(r, _)| r.id)?),
            Action::ImportIdentity { form: ImportForm::PrivateKey { keyfile: Some(_), .. }, .. } => None,
            _ => return None,
        };
        let rows = self.shell.identities.iter().flat_map(|r| r.rows.iter()).map(|r| (r.id.clone(), (r.backed_file, r.backup_at.clone()))).collect();
        Some(KeyFile { id, rows, made: None, stored: false })
    }

    pub(super) fn key_named(&mut self, a: &Applied) {
        let Some(k) = self.key.as_mut().filter(|k| k.id.is_none()) else { return };
        match a {
            Applied::IdentityMade { id, .. } => k.id = Some(id.clone()),
            Applied::Trouble(_) => self.key = None,
            _ => {}
        }
    }

    pub(super) fn settle_stored(&mut self) {
        self.backup_landed();
        self.key_landed();
        if self.backup.as_ref().is_some_and(|x| x.stored) {
            let _ = self.write_backup();
        }
        if self.key.as_ref().is_some_and(|x| x.stored) {
            let _ = self.write_key();
        }
    }

    fn flying(&self, any: &[Kind]) -> bool {
        any.iter().any(|k| self.shell.tasks.in_flight(*k))
    }

    fn backup_landed(&mut self) {
        if self.backup.as_ref().is_none_or(|x| x.made.is_some()) || !self.shell.unlocked() || self.flying(&[Kind::Backup, Kind::Vault, Kind::Keep]) {
            return;
        }
        let Some(mut stash) = self.backup.take() else { return };
        let Some(made) = self.shell.backup_made.as_ref().map(|(p, _)| p.clone()) else { return };
        let mut held = None;
        match crate::machine::update(|m| {
            if m.backup.as_ref().is_some_and(|x| x.path == made) {
                held = m.backup.take();
                m.backup = stash.before.clone();
                m.backup_failed = stash.failed;
            }
        }) {
            Ok(m) => {
                self.shell.machine = m;
                stash.made = Some(made);
                stash.held = held;
                self.backup = Some(stash);
            }
            Err(f) => self.shell.faults.push(f),
        }
    }

    fn key_landed(&mut self) {
        if self.key.as_ref().is_none_or(|x| x.made.is_some()) || !self.shell.unlocked() || self.flying(&[Kind::Vault, Kind::Keystore, Kind::Keep, Kind::Seat]) {
            return;
        }
        let Some(mut stash) = self.key.take() else { return };
        let Some(id) = stash.id.clone() else { return };
        let before = stash.rows.iter().find(|(x, _)| *x == id).map(|(_, was)| was.clone()).unwrap_or((false, NO_BACKUP_AT.to_string()));
        let mut made = None;
        match crate::register::change(|reg| {
            if let Some(r) = reg.rows.iter_mut().find(|r| r.id == id).filter(|r| r.backup_at != before.1 && r.backup_at != NO_BACKUP_AT) {
                made = Some(std::mem::replace(&mut r.backup_at, before.1.clone()));
                r.backed_file = before.0;
            }
            Ok(())
        }) {
            Ok(()) if made.is_some() => {
                self.reseat();
                stash.made = made;
                self.key = Some(stash);
            }
            Ok(()) => {}
            Err(f) => self.shell.faults.push(f),
        }
    }

    fn reseat(&mut self) {
        match crate::register::view() {
            Ok(v) => self.shell.seat_identities(Some(v)),
            Err(f) => self.shell.faults.push(f),
        }
    }

    fn write_backup(&mut self) -> Result<(), String> {
        if !self.shell.unlocked() {
            return Ok(());
        }
        let Some(stash) = self.backup.take() else { return Ok(()) };
        let Some(held) = stash.held else { return Ok(()) };
        let name = crate::shown::width::file_name(&held.path);
        self.shell.machine = crate::machine::update(|m| {
            m.backup = Some(Backed { path: name.clone(), ..held });
            m.backup_failed = None;
        })
        .map_err(|f| said_of(&f))?;
        self.lines.push((None, exported(Key::SaidBackupMade, &name)));
        Ok(())
    }

    fn write_key(&mut self) -> Result<(), String> {
        if !self.shell.unlocked() {
            return Ok(());
        }
        let Some(stash) = self.key.take() else { return Ok(()) };
        let (Some(id), Some(made)) = (stash.id, stash.made) else { return Ok(()) };
        crate::register::change(|reg| crate::identity::mark(reg, &id, false, true, Some(NO_BACKUP_AT))).map_err(|f| said_of(&f))?;
        self.reseat();
        self.lines.push((None, exported(Key::SaidKeyBackedUp, &made)));
        Ok(())
    }

    pub fn backup_waiting(&self) -> Option<&str> {
        self.backup.as_ref().filter(|x| !x.stored).and_then(|x| x.made.as_deref())
    }

    pub fn backup_stored(&mut self, stored: bool) -> Result<(), String> {
        let Some(stash) = self.backup.as_mut().filter(|x| !x.stored) else { return Err("no backup is waiting to be stored".to_string()) };
        let Some(made) = stash.made.clone() else { return Err("the backup has not landed yet".to_string()) };
        if stored {
            stash.stored = true;
            return self.write_backup();
        }
        self.backup = None;
        self.shell.backup_made = None;
        let _ = std::fs::remove_file(&made);
        self.say_not_stored();
        Ok(())
    }

    pub fn key_waiting(&self) -> Option<&str> {
        self.key.as_ref().filter(|x| !x.stored).and_then(|x| x.made.as_deref())
    }

    pub fn key_stored(&mut self, stored: bool) -> Result<(), String> {
        let Some(stash) = self.key.as_mut().filter(|x| !x.stored) else { return Err("no key file is waiting to be stored".to_string()) };
        let Some(made) = stash.made.clone() else { return Err("the key file has not landed yet".to_string()) };
        let _ = std::fs::remove_file(&made);
        if stored {
            stash.stored = true;
            return self.write_key();
        }
        self.key = None;
        self.say_not_stored();
        Ok(())
    }

    pub(super) fn tidy_records(&mut self) {
        let staged = self.shell.machine.backup.as_ref().filter(|x| self.backup.is_none() && self.rooms.holds(&x.path)).map(|x| x.path.clone());
        if let Some(path) = staged {
            let never_stored = self.rooms.goes_out(&path);
            let name = crate::shown::width::file_name(&path);
            match crate::machine::update(|m| {
                if never_stored {
                    m.backup = None;
                } else if let Some(x) = m.backup.as_mut() {
                    x.path = name.clone();
                }
            }) {
                Ok(m) => self.shell.machine = m,
                Err(f) => self.shell.faults.push(f),
            }
        }
        let staged: Vec<String> = self.shell.identities.iter().flat_map(|r| r.rows.iter()).filter(|r| self.rooms.goes_out(&r.backup_at)).map(|r| r.id.clone()).collect();
        if staged.is_empty() || self.key.is_some() {
            return;
        }
        match crate::register::change(|reg| {
            for r in reg.rows.iter_mut().filter(|r| staged.contains(&r.id)) {
                r.backed_file = false;
                r.backup_at = NO_BACKUP_AT.to_string();
            }
            Ok(())
        }) {
            Ok(()) => self.reseat(),
            Err(f) => self.shell.faults.push(f),
        }
    }
}
