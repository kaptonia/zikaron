use super::words::{held_amount, no_amount};
use super::{b, list, obj, opt, s, text, Amount, Mark, Seen};
use crate::lang::{fill1, fill2, t, Key};
use crate::nav::{Step, Sub};
use crate::own::{NetPick, OwnStep};
use crate::task::Done;
use zikaron::json::Value;

pub fn gas_request(address: &str, chain_id: u64) -> String {
    format!("ethereum:{address}@{chain_id}")
}

pub struct Gas {
    pub mark: Mark,
    pub said: Amount,
    pub addr: Option<String>,
    pub code: Option<String>,
}

impl Seen<'_> {
    pub fn progress(&self) -> crate::nav::Progress {
        crate::nav::Progress::of(self.shell)
    }

    pub fn network_chosen(&self) -> Option<String> {
        let row = self.shell.identities.as_ref().and_then(|r| r.now()).and_then(|(row, _)| row.network.as_ref().map(|c| c.name().to_string()));
        row.filter(|n| crate::deploy::is_choice(n)).or_else(|| self.shell.machine.network.clone())
    }

    pub fn network_raw(&self) -> String {
        self.network_chosen().unwrap_or_else(|| crate::machine::pick(&self.shell.machine))
    }

    pub fn network_pick(&self, typed: Option<&str>) -> NetPick {
        crate::own::net_pick(self.shell.home.as_ref().map(|_| &self.shell.settings), typed, &self.network_raw())
    }

    pub fn later(&self, step: Step, done: bool) -> bool {
        let role = self.shell.settings.role;
        step.deferrable(role) && !done
    }

    pub fn wizard_made(&self, step: Step) -> Option<(Key, String)> {
        match step {
            Step::Key => self.shell.anchor.map(|a| (Key::IdAddress, a.hex())),
            Step::Own(OwnStep::Genesis) => self.shell.home.as_ref().map(|h| (Key::CfWhere, h.root().display().to_string())),
            Step::Own(OwnStep::Network | OwnStep::Gas) => None,
            Step::Backup => self.shell.machine.backup.as_ref().map(|b| (Key::DataBackupFile, b.path.clone())),
            Step::Pin => None,
        }
    }

    pub fn gas_step(&self) -> Gas {
        let (mark, said) = match self.chain_read() {
            Err(f) => (Mark::Bad, no_amount(fill1(Key::SetReadFailedNow, f.human()))),
            Ok(Some(Done::Chain { gas_wei: Some(w), .. })) => (if *w > 0 { Mark::Ok } else { Mark::Bad }, held_amount(*w, |x| self.write_gas_words(x))),
            _ => (Mark::Todo, no_amount(t(Key::SetNotRead))),
        };
        let addr = self.shell.anchor.map(|a| a.hex());
        let code = addr.as_deref().zip(self.shell.settings.chain_id()).map(|(a, chain)| gas_request(a, chain));
        Gas { mark, said, addr, code }
    }
}

pub struct View<'a> {
    pub step: Option<usize>,
    pub checking: bool,
    pub network: Option<&'a str>,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let pr = seen.progress();
    let want = v.step.and_then(|i| Step::ALL.get(i)).copied().or_else(|| pr.first_open()).unwrap_or(Step::Pin);
    let step = pr.gate(want);
    let at = Step::ALL.iter().position(|s| *s == step).unwrap_or(0);
    let done = pr.done(step);
    let sub = if step == Step::Key && shell.new_words.is_some() && v.checking { Sub::Check } else { Sub::First };
    let back = crate::nav::prev(step, sub).is_some();
    let gas = seen.gas_step();
    let last = at + 1 == Step::ALL.len();
    let pick = seen.network_pick(v.network);
    obj(vec![
        (
            "steps",
            list(Step::ALL.iter().enumerate(), |(i, x)| obj(vec![("title", s(t(x.title()))), ("done", b(pr.done(*x))), ("open", b(i != at && (pr.done(*x) || i < at)))])),
        ),
        ("at", super::len(at)),
        ("count", s(fill2(Key::WizCount, &(at + 1).to_string(), &Step::ALL.len().to_string()))),
        ("title", s(t(step.title()))),
        ("done", b(done)),
        ("last", b(last)),
        ("back", b(back)),
        ("later", text(seen.later(step, done).then(|| t(if last { Key::WizLaterDo } else { Key::WizLater })))),
        ("firstOpen", opt(pr.first_open().and_then(|x| Step::ALL.iter().position(|y| *y == x)), super::len)),
        ("words", b(shell.new_words.is_some())),
        ("made", opt(seen.wizard_made(step), |(k, v)| obj(vec![("title", s(t(k))), ("said", s(v))]))),
        ("network", s(pick.name())),
        (
            "networks",
            list([NetPick::Main, NetPick::Custom, NetPick::Test], |p| obj(vec![("name", s(p.name())), ("said", s(p.shown())), ("on", b(p == pick))])),
        ),
        ("ledger", text(seen.marked_title())),
        (
            "gas",
            obj(vec![
                ("state", super::marked(gas.mark, &gas.said.shown)),
                ("whole", s(&gas.said.whole)),
                ("address", text(gas.addr.as_ref())),
                ("code", text(gas.code.as_ref())),
                ("reading", b(shell.tasks.in_flight(crate::task::Kind::Chain))),
            ]),
        ),
        ("carries", s(seen.data_content())),
    ])
}

#[cfg(test)]
mod gas_address {
    #[test]
    fn the_gas_code_names_the_chosen_networks_chain() {
        let a = "0x5d5a0de8ac3b41b649e0985c141d1735832cbf8f";
        assert_eq!(super::gas_request(a, 11_155_111), "ethereum:0x5d5a0de8ac3b41b649e0985c141d1735832cbf8f@11155111");
        assert_eq!(super::gas_request(a, 1), "ethereum:0x5d5a0de8ac3b41b649e0985c141d1735832cbf8f@1");
    }
}
