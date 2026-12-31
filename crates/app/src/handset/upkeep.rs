use zikaron::json::Value;

use super::Hand;
use crate::action::Applied;
use crate::lang::{fill1, fill2, t, Key};
use crate::shell::Shell;
use crate::shown::words::size_say;
use crate::shown::{b, n, obj, opt, s, text};
use crate::task::Kind;
use crate::update::{shown, Did, Phase, Release};

pub const ALLOW: &str = "allow";

const ABORTED: i64 = 3;

#[derive(Default)]
pub(super) struct Upkeep {
    fetching: Option<Release>,
    broken: Option<Release>,
    updated: Option<String>,
    allow: bool,
    said: Option<String>,
}

fn ended(status: i64, message: &str) -> String {
    let key = match status {
        2 => Key::InstallBlocked,
        ABORTED => Key::NotInstalledKept,
        4 => Key::InstallInvalid,
        5 => Key::InstallConflict,
        6 => Key::InstallStorage,
        7 => Key::InstallIncompatible,
        _ => return fill1(Key::InstallFailed, if message.trim().is_empty() { "?" } else { message.trim() }),
    };
    t(key).to_string()
}

impl Upkeep {
    pub(super) fn boot(shell: &mut Shell) -> Upkeep {
        let here = crate::update::here();
        let kept = crate::home::machine_dir().map(|m| crate::update::read_kept(&crate::update::dir_in(&m))).unwrap_or_default();
        shell.update.start(std::env::consts::OS == "android");
        Upkeep { updated: (kept.version == Some(here)).then(|| shown(here)), ..Upkeep::default() }
    }
}

impl Hand {
    pub(super) fn update_before(&mut self, a: &crate::action::Action) {
        use crate::action::Action;
        if !matches!(a, Action::CheckUpdate | Action::FetchUpdate | Action::OpenUpdate) {
            return;
        }
        self.upkeep.said = None;
        self.upkeep.allow = false;
        self.upkeep.updated = None;
        if let (Action::FetchUpdate, Some(r)) = (a, self.upkeep.broken.take()) {
            self.shell.update.phase = Phase::Found(r);
        }
    }

    pub(super) fn update_after(&mut self, got: &Applied) {
        if !matches!(got, Applied::Update(Did::Opened | Did::Shown(_) | Did::Unmatched(_))) {
            return;
        }
        match crate::platform::hosted::installer_said() {
            Some(x) if x == ALLOW => self.upkeep.allow = true,
            Some(x) => self.upkeep.said = Some(ended(1, &x)),
            None => {}
        }
        if let Applied::Update(Did::Unmatched(v)) = got {
            self.upkeep.said = Some(fill1(Key::UpdateSumsFailed, &shown(*v)));
        }
    }

    pub fn installed(&mut self, status: i64, message: &str) {
        if status != 0 {
            self.upkeep.said = Some(ended(status, message));
        }
    }

    pub(super) fn update_turn(&mut self) -> Option<f64> {
        match (&self.shell.update.phase, self.upkeep.fetching.take()) {
            (Phase::Fetching(r), _) => {
                self.upkeep.fetching = Some(r.clone());
                self.upkeep.broken = None;
            }
            (Phase::Unreached, Some(was)) => self.upkeep.broken = Some(was),
            _ => {}
        }
        if self.shell.unlocked() && crate::turn::update_due(&mut self.shell) {
            let _ = crate::action::apply(&mut self.shell, crate::action::Action::CheckUpdate);
        }
        if let Some(say) = self.shell.update.say.take() {
            let line = crate::shown::said::update_notice(say);
            self.news.push(super::lookout::update_note(&format!("{say:?}"), &line.text));
            self.say(None, [line]);
        }
        crate::turn::update_wake(&self.shell)
    }

    pub(super) fn update_out(&self) -> Value {
        let sh = &self.shell;
        let up = &self.upkeep;
        let key = |word: Key, does: &str| obj(vec![("word", s(t(word))), ("does", s(does))]);
        let mut bar = None;
        let (state, line, small, press) = match (&sh.update.phase, &up.broken) {
            _ if sh.tasks.in_flight(Kind::UpdateCheck) => ("asking", t(Key::UpdateChecking).to_string(), String::new(), Value::Null),
            (Phase::Unreached, Some(r)) => ("broken", t(Key::UpdateBroken).to_string(), fill1(Key::UpdateBrokenSmall, &shown(r.version)), key(Key::UpdateRefetch, "FetchUpdate")),
            (Phase::Unreached, None) => ("unreached", t(Key::UpdateFailedHere).to_string(), t(Key::UpdateNoPage).to_string(), key(Key::UpdateRetry, "CheckUpdate")),
            (Phase::Unknown | Phase::Current, _) if up.updated.is_some() => ("updated", fill1(Key::UpdatedTo, up.updated.as_deref().unwrap_or_default()), String::new(), key(Key::UpdateCheckGo, "CheckUpdate")),
            (Phase::Unknown, _) => ("none", String::new(), String::new(), key(Key::UpdateCheckGo, "CheckUpdate")),
            (Phase::Current, _) => ("current", t(Key::UpdateCurrent).to_string(), String::new(), key(Key::UpdateCheckGo, "CheckUpdate")),
            (Phase::NoPackage(_), _) => ("nopkg", t(Key::UpdateNoPackage).to_string(), String::new(), key(Key::UpdateCheckGo, "CheckUpdate")),
            (Phase::Found(r), _) => ("found", fill1(Key::UpdateFound, &shown(r.version)), fill2(Key::UpdateFoundSmall, &r.published, &size_say(r.package.size)), key(Key::UpdateFetchGo, "FetchUpdate")),
            (Phase::Fetching(r), _) => {
                let stage = crate::task::stage(Kind::UpdateFetch).unwrap_or_default();
                if stage.at == crate::update::VERIFYING {
                    ("verifying", fill1(Key::UpdateVerifying, &shown(r.version)), String::new(), Value::Null)
                } else {
                    let total = if stage.total > 0 { u64::from(stage.total) << 10 } else { r.package.size };
                    let done = u64::from(stage.done) << 10;
                    bar = Some((done * 1000).checked_div(total).unwrap_or(0).min(1000));
                    ("fetching", fill1(Key::UpdateFetching, &shown(r.version)), format!("{} / {}", size_say(done), size_say(total)), key(Key::CfBack, "CancelUpdate"))
                }
            }
            (Phase::Ready(r), _) => ("ready", fill1(Key::UpdateReady, &shown(r.version)), fill1(Key::UpdateReadySmall, &r.block.to_string()), key(Key::UpdateInstall, "OpenUpdate")),
            (Phase::Summed(r), _) => ("summed", fill1(Key::UpdateSummed, &shown(r.version)), t(Key::UpdateSummedSmall).to_string(), key(Key::UpdateInstall, "OpenUpdate")),
            (Phase::Failed { release, sums }, _) => {
                let word = if *sums { Key::UpdateSumsFailed } else { Key::UpdateChainFailed };
                (if *sums { "sums" } else { "chain" }, fill1(word, &shown(release.version)), t(Key::UpdateDeletedSmall).to_string(), key(Key::UpdateRefetch, "FetchUpdate"))
            }
            (Phase::Unverified(r), _) => ("unread", fill1(Key::UpdateUnverified, &shown(r.version)), t(Key::UpdateNoMainnet).to_string(), key(Key::UpdateRetry, "FetchUpdate")),
        };
        obj(vec![
            ("state", s(state)),
            ("line", s(line)),
            ("small", s(small)),
            ("permille", opt(bar, n)),
            ("key", press),
            ("said", text(up.said.as_ref())),
            ("allow", b(up.allow)),
        ])
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_way_an_install_ends_is_said_by_its_own_sentence() {
        let all: std::collections::BTreeSet<String> = (2..=7).map(|n| super::ended(n, "INSTALL_FAILED")).chain([super::ended(1, "INSTALL_FAILED_X")]).collect();
        assert_eq!(all.len(), 7, "victim: one who cannot tell whether the update is on: {all:?}");
        assert!(super::ended(1, "INSTALL_FAILED_X").contains("INSTALL_FAILED_X"));
    }
}
