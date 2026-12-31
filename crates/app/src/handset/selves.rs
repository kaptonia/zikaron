use zikaron::json::Value;

use super::facts::{body_of, explorer};
use super::Hand;
use crate::facex::State;
use crate::identity::Row;
use crate::key::Address;
use crate::lang::{fill1, fill2, t, Key};
use crate::roles::Role;
use crate::shell::Shell;
use crate::shown::persona::{chain_name, hex20, pending};
use crate::shown::words::{id_name, id_seat_key, id_seat_row_key};
use crate::shown::{self, b, len, list, n, obj, opt, s, text};
use crate::task::Kind;

fn at_out(at: &zikaron_glue::face::At) -> Value {
    obj(vec![("when", s(crate::when::when(at.time))), ("chain", n(at.chain)), ("tx", s(&at.tx)), ("url", text(explorer(at.chain, &at.tx)))])
}

fn note_of(sh: &Shell, entry: &str) -> Option<String> {
    body_of(sh, entry)?.member(crate::entryx::NOTE_MD).and_then(Value::as_str).filter(|x| !x.trim().is_empty()).map(str::to_string)
}

fn face_out(sh: &Shell, r: &zikaron_glue::face::Row, open: &str) -> Vec<Value> {
    use zikaron_glue::face::Named;
    let span = |x: &zikaron_glue::face::Span| obj(vec![("entry", s(&x.entry)), ("since", at_out(&x.since)), ("until", opt(x.until.as_ref(), at_out)), ("release", text(x.release.as_ref()))]);
    let row = |name: String, kind: &str, a: &str, other: &str, spans: &[zikaron_glue::face::Span]| {
        let note = (name == open).then(|| spans.last().and_then(|x| note_of(sh, &x.entry))).flatten();
        obj(vec![("name", s(&name)), ("kind", s(kind)), ("a", s(a)), ("b", s(other)), ("bound", b(r.bound)), ("note", text(note)), ("spans", list(spans.iter().rev(), span))])
    };
    match &r.named {
        Named::Account { platform, handle } => vec![row(format!("account:{platform}:{handle}"), "account", platform, handle, &r.spans)],
        Named::Key { address, role } => vec![row(format!("key:{address}:{role}"), "key", address, role, &r.spans)],
        Named::Persona(name) => r.spans.iter().map(|x| row(format!("name:{}", x.entry), "name", &crate::shown::persona::name_laid(name), "", std::slice::from_ref(x))).collect(),
    }
}

pub fn facts(sh: &Shell, open: &str) -> Value {
    let State::Read(built) = &sh.persona else {
        return obj(vec![("reading", b(reads(sh)))]);
    };
    let tb = &built.table;
    let bound = |key: bool| {
        tb.faces.iter().filter(|r| r.bound && if key { matches!(r.named, zikaron_glue::face::Named::Key { .. }) } else { matches!(r.named, zikaron_glue::face::Named::Account { .. }) }).count()
    };
    let turning = sh.tasks.in_flight(Kind::Rotate);
    let books = sh.face_books.iter().flat_map(|x| x.chains.iter()).map(|(chain, book)| {
        use crate::rotatex::Enrol;
        let (held, ok, why) = match book {
            crate::facex::Book::Read { under, plan } => (under.map(|k| hex20(&k)), matches!(plan, Ok(Enrol::Held)), None),
            crate::facex::Book::Unread(f) => (None, false, Some(f.line())),
            _ => (None, false, None),
        };
        obj(vec![("chain", n(*chain)), ("name", s(chain_name(sh, *chain))), ("held", text(held)), ("ok", b(ok)), ("why", text(why)), ("entering", b(turning && sh.rot_sending == Some(*chain)))])
    });
    obj(vec![
        ("reading", b(reads(sh))),
        ("root", s(&tb.root)),
        ("office", s(&tb.office)),
        ("home", opt(tb.home, n)),
        ("named", b(tb.persona.is_some())),
        ("marker", s(&tb.marker)),
        ("counts", obj(vec![("accounts", len(bound(false))), ("keys", len(bound(true))), ("pending", len(pending(sh, Some(tb)).len())), ("unseated", len(tb.misread.len()))])),
        ("books", list(books, |x| x)),
        ("faces", list(tb.faces.iter().flat_map(|r| face_out(sh, r, open)), |x| x)),
    ])
}

fn reads(sh: &Shell) -> bool {
    sh.tasks.in_flight(Kind::Persona) || sh.tasks.in_flight(Kind::FaceBooks)
}

fn holder(sh: &Shell, address: &Address) -> Option<String> {
    let rows = &sh.identities.as_ref()?.rows;
    rows.iter().find(|r| r.seats().into_iter().any(|x| r.current(x) == Some(*address))).map(id_name)
}

impl Hand {
    pub fn address_cell(&self, typed: &str) -> Value {
        let typed = typed.trim();
        let bad = |why: String| obj(vec![("kind", s("bad")), ("why", s(why))]);
        if typed.starts_with(zikaron_glue::face::CONSENT_PREFIX) {
            return match crate::action::consent_read(&self.shell, typed) {
                Ok((address, role)) => obj(vec![("kind", s("consent")), ("address", s(address)), ("role", s(role)), ("whole", s(typed))]),
                Err(f) => bad(f.human().to_string()),
            };
        }
        match Address::parse(typed) {
            Some(a) => obj(vec![("kind", s("address")), ("address", s(a.hex())), ("mine", text(holder(&self.shell, &a)))]),
            None if typed.is_empty() => obj(vec![("kind", s("empty"))]),
            None => bad(t(Key::KitToWhyAddress).to_string()),
        }
    }

    pub fn deleting_out(&self, id: &str) -> Result<Value, String> {
        let row = self.shell.identities.as_ref().and_then(|r| r.find(id)).ok_or("no such identity here")?;
        let (seats, _) = crate::action::seats_with_entries(row);
        let role = self.shell.settings.role;
        let address = row.address(role).or_else(|| row.address(row.first_seat())).map(|a| a.hex());
        let effect = match role {
            Role::Author => Key::IdDeleteAuthorEffect,
            Role::Grantee => Key::IdDeleteGranteeEffect,
        };
        let names: Vec<&str> = seats.iter().map(|x| t(id_seat_row_key(*x))).collect();
        let backed = crate::identity::backup_seen(row);
        Ok(obj(vec![
            ("id", s(&row.id)),
            ("name", s(id_name(row))),
            ("address", text(address)),
            ("effect", s(t(effect))),
            ("ledgers", text((!names.is_empty()).then(|| fill1(Key::IdDeleteLedgerSome, &names.join(" \u{b7} "))))),
            ("only", b(self.shell.identities.as_ref().is_some_and(|r| r.rows.len() == 1))),
            ("primary", b(is_primary(&self.shell, row))),
            ("backed", b(row.backed_words || has_file(&backed))),
        ]))
    }
}

fn has_file(seen: &crate::identity::BackupSeen) -> bool {
    use crate::shown::settings::{file_backup, FileBackup};
    matches!(file_backup(seen), FileBackup::There | FileBackup::NoPlace)
}

fn is_primary(sh: &Shell, row: &Row) -> bool {
    sh.primary.as_ref().is_some_and(|(p, _)| p.eq_ignore_ascii_case(&row.id))
}

pub fn keys_more(sh: &Shell) -> Value {
    let row = sh.seated().map(|(r, _)| r);
    let seen = shown::seen(sh);
    let seat = sh.settings.role;
    let own = seen.own_details(row.is_some() && !sh.seat_unseated(), seat);
    let k = seen.keys(None, seen.own_key_rows(row, seat), own, String::new());
    let needs = |r: &Row| r.kind() != crate::identity::Kind::Words && !r.backed_file;
    obj(vec![
        ("seat", s(t(id_seat_key(seat)))),
        ("writes", text(sh.settings.chain_id().map(|c| chain_name(sh, c)))),
        ("needFile", list(sh.identities.iter().flat_map(|r| r.rows.iter()).filter(|r| needs(r)), |r| s(&r.id))),
        ("gone", b(k.backup_at.0 == shown::Mark::Bad)),
        ("lost", b(k.addr.is_none() && !k.unseated && k.current)),
        ("details", shown::details(&k.details.into_iter().filter(|(title, _)| *title != t(Key::IdRegistry)).collect::<Vec<_>>())),
    ])
}

pub fn unhomed(sh: &Shell) -> Option<Role> {
    let (row, _) = sh.seated()?;
    row.seats().into_iter().find(|x| *x != sh.settings.role && crate::action::seat_ledger(row, *x) == crate::action::SeatLedger::None)
}

pub fn reroot_more(sh: &Shell) -> Value {
    use crate::shown::reroot::{flow, Go};
    let Some(f) = flow(sh) else { return Value::Null };
    let seen = shown::seen(sh);
    let busy = [Kind::Anchor, Kind::Gate, Kind::RerootFee, Kind::Persona, Kind::FaceBooks, Kind::Seat].into_iter().find(|k| sh.tasks.in_flight(*k));
    let shape = ["", "reroot", "", "", "home", "origin"].get(f.now).copied().unwrap_or_default();
    let written = match &sh.persona {
        State::Read(x) if !shape.is_empty() => crate::shown::reroot::waiting(sh, &x.table, shape),
        _ => None,
    };
    let out = written.is_some_and(|(_, q)| q == Some(true));
    let sub = match &f.go {
        Go::Send if f.entry.as_ref().is_some_and(|e| seen.goes_later(e, usize::MAX)) => t(Key::PsWrittenAfter).to_string(),
        Go::Send => t(Key::PsWrittenWaits).to_string(),
        _ if out => t(Key::LampSubmitted).to_string(),
        Go::Reread if matches!(f.now, 2 | 6) || written.is_some() => match &sh.persona {
            State::Read(x) => fill1(Key::PsStepReadTo, &crate::when::when(x.moment)),
            _ => String::new(),
        },
        _ => String::new(),
    };
    let fee = sh.reroot_fee.as_ref().filter(|x| Some(x.to.hex()) == f.new);
    let home = match &sh.persona {
        State::Read(x) => x.table.home,
        _ => None,
    };
    obj(vec![
        ("sub", s(sub)),
        ("busy", text(busy.map(|k| k.as_str()))),
        ("waiting", b(out)),
        ("home", text(home.map(|c| chain_name(sh, c)))),
        ("chain", text(f.chain.map(|c| crate::readnets::chain_name(c, None)))),
        (
            "fee",
            opt(fee, |x| {
                obj(vec![
                    ("chain", s(crate::readnets::chain_name(x.chain, None))),
                    ("give", s(seen.fee_words(Some(x.chain), x.give))),
                    ("cost", s(seen.fee_words(Some(x.chain), x.cost))),
                    ("can", b(x.can_send())),
                    ("to", s(x.to.hex())),
                    ("next", s(fill2(Key::PsFundNew, &crate::readnets::chain_name(x.chain, None), &seen.fee_words(Some(x.chain), x.give)))),
                ])
            }),
        ),
    ])
}

pub fn carries(sh: &Shell) -> Value {
    use crate::action::Action;
    use crate::shown::persona::{model, Does};
    let m = model(sh, crate::nav::tab::PERSONA_OVERVIEW);
    let lines = m.blocks.iter().filter(|x| x.name == "carry").flat_map(|x| x.lines.iter());
    let act = |does: &Does| match does {
        Does::Act(_, Action::FaceName { name }) => obj(vec![("do", s("FaceName")), ("name", s(name))]),
        Does::Act(_, Action::FaceAccount { platform, handle, note }) => obj(vec![("do", s("FaceAccount")), ("platform", s(platform)), ("handle", s(handle)), ("note", s(note))]),
        _ => Value::Null,
    };
    list(lines.filter_map(|l| l.key.as_ref().map(|k| (k, act(&k.does)))).filter(|(_, v)| *v != Value::Null), |(k, v)| obj(vec![("name", s(&k.name)), ("act", v)]))
}
