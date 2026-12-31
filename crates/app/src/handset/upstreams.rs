use std::collections::BTreeSet;
use std::ffi::OsString;

use super::files::upstream_room;
use super::Hand;
use crate::action::Action;
use crate::fault::Fault;
use crate::settings::Settings;

fn rooms_in(s: &Settings) -> impl Iterator<Item = OsString> + '_ {
    s.upstreams.iter().filter_map(|(_, dir)| upstream_room(dir))
}

fn pointed_at() -> Result<BTreeSet<OsString>, Fault> {
    let mut all = BTreeSet::new();
    crate::machine::read()?;
    for (_, home) in crate::local::homes()? {
        all.extend(rooms_in(&Settings::read(&crate::home::Home::bare(home))?));
    }
    Ok(all)
}

impl Hand {
    pub(super) fn pointed_before(&self, a: &Action) -> BTreeSet<OsString> {
        match a {
            Action::SetUpstream { .. } => rooms_in(&self.shell.settings).collect(),
            _ => BTreeSet::new(),
        }
    }

    pub(super) fn let_go_of(&self, rooms: BTreeSet<OsString>) {
        if rooms.is_empty() {
            return;
        }
        let Ok(stays) = pointed_at() else { return };
        for room in rooms.difference(&stays) {
            let _ = self.rooms.drop_upstream(room);
        }
    }

    pub(super) fn tidy_upstreams(&self) {
        self.let_go_of(self.rooms.upstreams());
    }
}
