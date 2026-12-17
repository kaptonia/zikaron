use super::*;
use crate::fault::{Fault, Known};

fn home_of(shell: &Shell) -> Result<crate::home::Home, Fault> {
    shell.home.as_ref().map(|h| crate::home::Home::bare(h.root().to_path_buf())).ok_or_else(|| Fault::known(Known::NoHome, String::new()))
}

fn started(shell: &mut Shell, kind: Kind, work: impl FnOnce() -> Result<Done, Fault> + Send + 'static) -> Applied {
    match shell.tasks.spawn(kind, work) {
        Spawned::Started => Applied::Started(kind),
        Spawned::InFlight => Applied::Refused(kind),
    }
}

pub(super) fn bridge(shell: &mut Shell, from: Option<u64>, to: Option<u64>, amount: &str, estimate: bool) -> Applied {
    if !estimate {
        if let Err(f) = shell.may_save_settings() {
            return shell.trouble(f);
        }
    }
    let opened = (|| -> Result<_, Fault> {
        let home = home_of(shell)?;
        let ask = crate::bridge::Ask::of(&shell.settings, &shell.endpoints, from, to)?;
        let amount = crate::bridge::Amount::of(amount)?;
        Ok((home, ask, amount))
    })();
    let (home, ask, amount) = match opened {
        Ok(x) => x,
        Err(f) => return shell.trouble(f),
    };
    if estimate {
        let Some(me) = shell.anchor else {
            return shell.trouble(Fault::known(Known::KeychainMissing, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail002).to_string())));
        };
        return started(shell, Kind::BridgeTrial, move || {
            crate::chainx::speak();
            crate::bridge::trial(&home, &ask, &me, amount).map(Done::BridgeTried)
        });
    }
    let secret = match signing_key(shell, crate::sign::Use::Anchor) {
        Ok(s) => s,
        Err(f) => return shell.trouble(f),
    };
    let gate = match crate::exitgate::ask_of(shell) {
        Ok(g) => g,
        Err(f) => return shell.trouble(f),
    };
    let now = crate::when::wall_secs();
    started(shell, Kind::BridgeSend, move || {
        crate::chainx::speak();
        crate::bridge::send(&home, &ask, &secret, &gate, amount, now).map(Done::Bridged)
    })
}

pub(super) fn read_bridges(shell: &mut Shell, scan: bool, find: Option<(u64, String)>) -> Applied {
    if scan || find.is_some() {
        if let Err(f) = shell.may_save_settings() {
            return shell.trouble(f);
        }
    }
    let opened = (|| -> Result<_, Fault> {
        let home = home_of(shell)?;
        let ask = crate::bridge::Ask::of(&shell.settings, &shell.endpoints, None, None).unwrap_or_else(|_| crate::bridge::Ask::read(&shell.settings, &shell.endpoints));
        Ok((home, ask))
    })();
    let (home, ask) = match opened {
        Ok(x) => x,
        Err(f) => return shell.trouble(f),
    };
    let me = shell.anchor;
    if (scan || find.is_some()) && me.is_none() {
        return shell.trouble(Fault::known(Known::KeychainMissing, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail002).to_string())));
    }
    let writes = shell.settings_writable();
    let secret = if writes && crate::bridge::unsent_here(&home) { signing_key(shell, crate::sign::Use::Anchor).ok() } else { None };
    let now = crate::when::wall_secs();
    started(shell, Kind::BridgeRead, move || {
        crate::chainx::speak();
        let me = me.unwrap_or(crate::key::Address([0; 20]));
        let found = match &find {
            Some((chain, tx)) => Some(crate::bridge::find_tx(&home, &ask, &me, *chain, tx, now)?),
            None => None,
        };
        let scanned = if scan { crate::bridge::scan(&home, &ask, &me, now)? } else { Vec::new() };
        let shown = crate::bridge::seen(&home, &ask, secret.as_ref(), now, writes);
        if let Err(why) = &shown.rows {
            if scan || found.is_some() {
                return Err(why.clone());
            }
        }
        Ok(Done::Bridges { shown, found, scanned })
    })
}
