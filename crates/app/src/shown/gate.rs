use super::{b, obj, opt, s, text, Seen};
use crate::keybox::PrimaryKind;
use crate::lang::{fill1, t, Key};
use zikaron::json::Value;

pub struct Gate {
    pub kind: &'static str,
    pub title: Key,
    pub say: Option<String>,
    pub locked_out: bool,
    pub empty_out: bool,
    pub by_words: bool,
    pub by_file: bool,
}

pub fn gate_said(f: &crate::fault::Fault) -> String {
    format!("{} {}", f.human(), f.next())
}

pub fn trouble_said(f: &crate::fault::Fault, locked_out: bool) -> Option<String> {
    use crate::fault::Known;
    match f.which() {
        Some(Known::PinWrong) if locked_out => None,
        Some(Known::PinWrong) => Some(fill1(Key::PinWrongLeft, f.tail())),
        Some(Known::KdfBelowFloor) => Some(gate_said(f)),
        _ => Some(f.human().to_string()),
    }
}

pub fn pin_said(why: crate::keybox::PinTrouble) -> &'static str {
    t(if why == crate::keybox::PinTrouble::Shape { Key::PinRules } else { Key::PinTooSimple })
}

impl Seen<'_> {
    pub fn gate(&self, asked_recover: bool, reseal: bool) -> Option<Gate> {
        let state = &self.shell.vault;
        if !state.gate_up() {
            return None;
        }
        if let crate::shell::Vault::Damaged(_) = state {
            return Some(Gate { kind: "damaged", title: Key::VaultDamagedTitle, say: None, locked_out: false, empty_out: false, by_words: false, by_file: false });
        }
        let locked_out = state.is(crate::keybox::State::LockedOut);
        let recover = asked_recover || locked_out;
        let empty_out = locked_out && !self.shell.vault_recoverable;
        let (by_words, by_file) = match self.shell.primary.as_ref().map(|(_, k)| *k) {
            Some(PrimaryKind::Words) => (true, true),
            Some(PrimaryKind::KeyFile) => (false, true),
            None => (false, false),
        };
        let title = if !recover {
            Key::PinGateTitle
        } else if locked_out {
            Key::PinLockedTitle
        } else {
            Key::PinRecoverTitle
        };
        let say = if !recover {
            None
        } else if empty_out {
            Some(t(Key::PinEmptySay).to_string())
        } else if by_words || by_file {
            let how = t(if by_words { Key::GateByWords } else { Key::GateByFile });
            Some(if locked_out { format!("{}{}", t(Key::GateLockedFive), how) } else { how.to_string() })
        } else {
            None
        };
        let kind = match (locked_out, empty_out, recover) {
            (_, true, _) => "reset",
            (true, false, _) => "dead",
            (false, _, true) if by_file && !by_words => "keyfile",
            (false, _, true) => "recover",
            (false, _, false) if reseal => "reseal",
            (false, _, false) => "passcode",
        };
        Some(Gate { kind, title, say, locked_out, empty_out, by_words, by_file })
    }
}

pub fn out(shell: &crate::shell::Shell, recover: bool, reseal: bool) -> Value {
    let seen = super::seen(shell);
    let damaged = match &shell.vault {
        crate::shell::Vault::Damaged(f) => Some(super::words::fault_out(f)),
        _ => None,
    };
    let gate = seen.gate(recover, reseal);
    obj(vec![
        ("up", b(gate.is_some())),
        ("card", s(gate.as_ref().map_or("none", |g| g.kind))),
        ("absent", b(shell.vault.absent())),
        ("unlocked", b(shell.unlocked())),
        ("busy", b(shell.tasks.in_flight(crate::task::Kind::Vault))),
        ("pinLen", super::len(crate::keybox::PIN_LEN)),
        (
            "gate",
            opt(gate.as_ref(), |g| {
                obj(vec![
                    ("kind", s(g.kind)),
                    ("title", s(t(g.title))),
                    ("say", text(g.say.as_ref())),
                    ("lockedOut", b(g.locked_out)),
                    ("reset", b(g.empty_out)),
                    ("byWords", b(g.by_words)),
                    ("byFile", b(g.by_file)),
                ])
            }),
        ),
        ("damaged", opt(damaged, |v| v)),
    ])
}
