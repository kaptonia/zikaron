use super::*;


impl Win {
    pub(super) fn peek(&mut self, ask: crate::peekx::Ask, now: f64) -> Option<crate::peekx::Got> {
        if let Some(g) = self.shell.peek_landed(&ask) {
            return Some(g.clone());
        }
        if !self.reads_behind {
            let got = crate::peekx::read(&ask);
            self.shell.peeks.retain(|(a, _)| a.which() != ask.which());
            self.shell.peeks.push((ask, got.clone()));
            return Some(got);
        }
        if !self.shell.tasks.in_flight(crate::task::Kind::Peek) {
            self.auto(Action::Peek { ask }, now);
        }
        None
    }

    pub(super) fn open_entry(&mut self, id: &str) {
        self.opened = None;
        if let Applied::Opened { .. } = apply(&mut self.shell, Action::OpenEntry { id: id.to_string() }) {
            self.read_detail(Some(id));
        }
    }

    pub(super) fn read_detail(&mut self, want: Option<&str>) {
        let got = match (want, self.shell.home.as_ref()) {
            (Some(w), Some(home)) => Some(crate::ledgerx::detail(home, w)),
            _ => None,
        };
        match got {
            Some(Ok(d)) => {
                self.opened = Some(d);
                self.ux.u3.opened_tried = None;
            }
            Some(Err(f)) => {
                self.opened = None;
                self.shell.trouble(f);
            }
            None => {}
        }
    }

    pub(super) fn held_issuer_name(&self, grant: &str) -> String {
        self.seen().held_issuer_name(grant)
    }
}
