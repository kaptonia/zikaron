use crate::{keep, Clock, Fail, Target, SLICE};
use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const CONNECT_CAP: Duration = Duration::from_secs(10);

pub const STAGGER: Duration = Duration::from_millis(250);

static LAST: Mutex<BTreeMap<(String, u16), SocketAddr>> = Mutex::new(BTreeMap::new());

fn last() -> std::sync::MutexGuard<'static, BTreeMap<(String, u16), SocketAddr>> {
    LAST.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn order(addrs: &[SocketAddr], last: Option<SocketAddr>) -> Vec<SocketAddr> {
    let mut seen: Vec<SocketAddr> = Vec::new();
    for a in addrs {
        if !seen.contains(a) {
            seen.push(*a);
        }
    }
    let Some(first) = seen.first().copied() else { return seen };
    let (same, other): (Vec<SocketAddr>, Vec<SocketAddr>) = seen.into_iter().partition(|a| a.is_ipv6() == first.is_ipv6());
    let mut out = Vec::with_capacity(same.len() + other.len());
    let (mut a, mut b) = (same.into_iter(), other.into_iter());
    loop {
        match (a.next(), b.next()) {
            (None, None) => break,
            (x, y) => out.extend(x.into_iter().chain(y)),
        }
    }
    if let Some(l) = last {
        if let Some(i) = out.iter().position(|a| *a == l) {
            let l = out.remove(i);
            out.insert(0, l);
        }
    }
    out
}

pub const LOOPBACK_ONLY_VAR: &str = "ZIKARON_LOOPBACK_ONLY";

static LOOPBACK_ONLY: AtomicBool = AtomicBool::new(false);

fn loopback_only() -> bool {
    if LOOPBACK_ONLY.load(Ordering::SeqCst) {
        return true;
    }
    let set = std::env::var_os(LOOPBACK_ONLY_VAR).is_some_and(|v| !v.is_empty());
    if set {
        LOOPBACK_ONLY.store(true, Ordering::SeqCst);
    }
    set
}

fn held(t: &Target) -> Option<Fail> {
    let host = t.dial_host();
    match host.parse::<IpAddr>() {
        Ok(ip) if ip.is_loopback() => None,
        Ok(ip) => Some(Fail::Connect(format!("{}: not on loopback, held by {LOOPBACK_ONLY_VAR}", SocketAddr::new(ip, t.port)))),
        Err(_) if host.eq_ignore_ascii_case("localhost") => None,
        Err(_) => Some(Fail::Name(format!("{host}: not on loopback, held by {LOOPBACK_ONLY_VAR}"))),
    }
}

pub fn held_to_loopback(f: &Fail) -> bool {
    matches!(f, Fail::Name(s) | Fail::Connect(s) if s.ends_with(LOOPBACK_ONLY_VAR))
}

pub(crate) type Resolver = fn(&str, u16) -> std::io::Result<Vec<SocketAddr>>;

fn system_resolver(host: &str, port: u16) -> std::io::Result<Vec<SocketAddr>> {
    std::net::ToSocketAddrs::to_socket_addrs(&(host, port)).map(|a| a.collect::<Vec<_>>())
}

fn resolve(t: &Target, clock: &Clock) -> Result<Vec<SocketAddr>, Fail> {
    resolve_with(t, clock, system_resolver)
}

fn resolve_with(t: &Target, clock: &Clock, resolver: Resolver) -> Result<Vec<SocketAddr>, Fail> {
    if let (true, Some(f)) = (loopback_only(), held(t)) {
        return Err(f);
    }
    resolved(t, clock, resolver)
}

fn resolved(t: &Target, clock: &Clock, resolver: Resolver) -> Result<Vec<SocketAddr>, Fail> {
    let host = t.dial_host().to_string();
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, t.port)]);
    }
    let (tx, rx) = mpsc::channel();
    let (h, port) = (host.clone(), t.port);
    std::thread::spawn(move || {
        let _ = tx.send(resolver(h.as_str(), port));
    });
    loop {
        if keep::closing() {
            return Err(keep::cut());
        }
        let wait = match clock.left()? {
            Some(left) => left.min(SLICE),
            None => SLICE,
        };
        match rx.recv_timeout(wait) {
            Ok(Ok(addrs)) if !addrs.is_empty() => return Ok(addrs),
            Ok(Ok(_)) => return Err(Fail::Name(host)),
            Ok(Err(e)) => return Err(Fail::Name(format!("{host}: {e}"))),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Fail::Name(host)),
        }
    }
}

pub(crate) fn lookup(host: &str, limit: Duration) -> Vec<IpAddr> {
    if limit.is_zero() {
        return Vec::new();
    }
    let t = Target { scheme: crate::Scheme::Http, host: host.trim().to_ascii_lowercase(), port: 0, path: "/".into() };
    resolve(&t, &Clock::start(limit)).map(|v| v.into_iter().map(|a| a.ip()).collect()).unwrap_or_default()
}

pub(crate) type Attempt = fn(&SocketAddr, Duration) -> std::io::Result<TcpStream>;

pub(crate) fn connect(t: &Target, clock: &Clock) -> Result<TcpStream, Fail> {
    let key = (t.dial_host().to_string(), t.port);
    let addrs = order(&resolve(t, clock)?, last().get(&key).copied());
    let (a, tcp) = race(&addrs, clock, TcpStream::connect_timeout)?;
    last().insert(key, a);
    Ok(tcp)
}

pub(crate) fn race(addrs: &[SocketAddr], clock: &Clock, attempt: Attempt) -> Result<(SocketAddr, TcpStream), Fail> {
    race_capped(addrs, clock, attempt, CONNECT_CAP)
}

fn race_capped(addrs: &[SocketAddr], clock: &Clock, attempt: Attempt, cap: Duration) -> Result<(SocketAddr, TcpStream), Fail> {
    let began = Instant::now();
    let left = clock.left()?;
    let cap_at = match left {
        Some(left) => began + left.min(cap),
        None => began + cap,
    };
    let bound_is_deadline = left.is_some_and(|l| l < cap);
    let mut timed_out = false;
    let (tx, rx) = mpsc::channel::<(SocketAddr, std::io::Result<TcpStream>)>();
    let mut started = 0usize;
    let mut next_at = began;
    let mut failed: Vec<String> = Vec::new();
    loop {
        if keep::closing() {
            return Err(keep::cut());
        }
        let now = Instant::now();
        if started < addrs.len() && now >= next_at && now < cap_at {
            let (a, tx, within) = (addrs[started], tx.clone(), cap_at - now);
            std::thread::spawn(move || {
                let _ = tx.send((a, attempt(&a, within)));
            });
            started += 1;
            next_at = now + STAGGER;
        }
        let until = if started < addrs.len() { next_at.min(cap_at) } else { cap_at };
        let wait = until.saturating_duration_since(Instant::now()).min(SLICE).max(Duration::from_millis(1));
        match rx.recv_timeout(wait) {
            Ok((a, Ok(tcp))) => return Ok((a, tcp)),
            Ok((a, Err(e))) => {
                timed_out |= matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock);
                failed.push(format!("{a}: {e}"));
                next_at = Instant::now();
                if failed.len() == addrs.len() {
                    if timed_out && bound_is_deadline {
                        return Err(clock.late());
                    }
                    return Err(Fail::Connect(failed.join(" · ")));
                }
            }
            Err(_) => {
                if Instant::now() >= cap_at {
                    clock.left()?;
                    let tried: Vec<String> = addrs[..started].iter().map(|a| a.to_string()).collect();
                    failed.push(format!("{} did not connect within {} ms", tried.join(" "), cap.as_millis()));
                    return Err(Fail::Connect(failed.join(" · ")));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(s: &str) -> SocketAddr {
        s.parse().expect("an address")
    }

    #[test]
    fn a_first_address_that_swallows_the_attempt_does_not_hold_up_the_second() {
        let Some(_turn) = keep::turn() else { return };
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let live = l.local_addr().expect("addr");
        let swallowing = a("127.0.0.2:9");
        fn attempt(to: &SocketAddr, within: Duration) -> std::io::Result<TcpStream> {
            if to.ip() == "127.0.0.2".parse::<IpAddr>().expect("ip") {
                std::thread::sleep(within);
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "swallowed"));
            }
            TcpStream::connect_timeout(to, within)
        }
        let clock = Clock::start(Duration::from_secs(30));
        let began = Instant::now();
        let (used, _tcp) = race(&[swallowing, live], &clock, attempt).expect("the second address connects");
        let took = began.elapsed();
        assert_eq!(used, live);
        assert!(took >= STAGGER && took < STAGGER + Duration::from_millis(750), "took {took:?}");
        assert!(took < CONNECT_CAP / 4);
        fn swallow(_: &SocketAddr, within: Duration) -> std::io::Result<TcpStream> {
            std::thread::sleep(within.min(Duration::from_millis(1500)));
            Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "swallowed"))
        }
        let short = Clock::start(Duration::from_millis(600));
        match race(&[swallowing, a("127.0.0.3:9")], &short, swallow) {
            Err(Fail::Late(d)) => assert_eq!(d, Duration::from_millis(600)),
            other => panic!("{:?}", other.map(|x| x.0)),
        }
        fn early(_: &SocketAddr, within: Duration) -> std::io::Result<TcpStream> {
            std::thread::sleep(within.saturating_sub(Duration::from_millis(100)));
            Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "swallowed"))
        }
        let short = Clock::start(Duration::from_millis(600));
        assert!(matches!(race(&[swallowing, a("127.0.0.3:9")], &short, early), Err(Fail::Late(_))));
        fn refuse(_: &SocketAddr, _: Duration) -> std::io::Result<TcpStream> {
            Err(std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "refused"))
        }
        let short = Clock::start(Duration::from_millis(600));
        assert!(matches!(race(&[swallowing, a("127.0.0.3:9")], &short, refuse), Err(Fail::Connect(s)) if s.contains("127.0.0.2:9") && s.contains("127.0.0.3:9")));
    }

    #[test]
    fn the_deadline_running_out_while_resolving_is_late() {
        let Some(_turn) = keep::turn() else { return };
        fn slow(_: &str, _: u16) -> std::io::Result<Vec<SocketAddr>> {
            std::thread::sleep(Duration::from_secs(2));
            Ok(vec!["127.0.0.1:1".parse().expect("an address")])
        }
        let t = crate::parse("http://node.example:8545/").expect("an address");
        let clock = Clock::start(Duration::from_millis(300));
        let began = Instant::now();
        assert_eq!(resolved(&t, &clock, slow).err(), Some(Fail::Late(Duration::from_millis(300))));
        let took = began.elapsed();
        assert!(took >= Duration::from_millis(300) && took < Duration::from_millis(300 + 1500), "took {took:?}");
    }

    #[test]
    fn a_name_that_does_not_resolve_is_named_as_the_name() {
        fn unknown(_: &str, _: u16) -> std::io::Result<Vec<SocketAddr>> {
            Err(std::io::Error::other("no such name"))
        }
        let t = crate::parse("http://no-such-node.invalid/").expect("an address");
        assert_eq!(resolved(&t, &Clock::start(Duration::from_secs(5)), unknown), Err(Fail::Name("no-such-node.invalid: no such name".into())));
    }

    #[test]
    fn closing_down_while_resolving_is_closed() {
        let Some(_turn) = keep::turn() else { return };
        fn slow(_: &str, _: u16) -> std::io::Result<Vec<SocketAddr>> {
            std::thread::sleep(Duration::from_secs(2));
            Ok(vec!["127.0.0.1:1".parse().expect("an address")])
        }
        let t = crate::parse("http://node.example:8545/").expect("an address");
        let clock = Clock::start(Duration::from_secs(30));
        let asking = std::thread::spawn(move || {
            let began = Instant::now();
            (resolved(&t, &clock, slow).err(), began.elapsed())
        });
        std::thread::sleep(Duration::from_millis(100));
        let cut_before = keep::cuts();
        keep::close_down();
        let (said, took) = asking.join().expect("the resolving thread");
        let cut_after = keep::cuts();
        keep::open_up();
        assert_eq!(said, Some(Fail::Closed));
        assert_eq!(cut_after, cut_before + 1, "the cut leaves its trace, once");
        assert!(took < Duration::from_secs(1), "at once, not at the resolver's pace: {took:?}");
    }

    #[test]
    fn the_connect_cap_running_out_names_every_address_tried() {
        let Some(_turn) = keep::turn() else { return };
        fn swallow(_: &SocketAddr, _: Duration) -> std::io::Result<TcpStream> {
            std::thread::sleep(Duration::from_secs(2));
            Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "swallowed"))
        }
        let cap = STAGGER * 3;
        let clock = Clock::start(Duration::from_secs(5));
        let began = Instant::now();
        match race_capped(&[a("127.0.0.2:9"), a("127.0.0.3:9")], &clock, swallow, cap) {
            Err(Fail::Connect(s)) => assert_eq!(s, format!("127.0.0.2:9 127.0.0.3:9 did not connect within {} ms", cap.as_millis())),
            other => panic!("{:?}", other.map(|x| x.0)),
        }
        let took = began.elapsed();
        assert!(took >= cap && took < cap + Duration::from_millis(1500), "took {took:?}");
    }

    #[test]
    fn closing_down_while_connecting_is_closed() {
        let Some(_turn) = keep::turn() else { return };
        fn swallow(_: &SocketAddr, _: Duration) -> std::io::Result<TcpStream> {
            std::thread::sleep(Duration::from_secs(5));
            Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "swallowed"))
        }
        let clock = Clock::start(Duration::from_secs(30));
        let asking = std::thread::spawn(move || {
            let began = Instant::now();
            (race(&[a("127.0.0.2:9"), a("127.0.0.3:9")], &clock, swallow).err().map(|f| f == Fail::Closed), began.elapsed())
        });
        std::thread::sleep(STAGGER + Duration::from_millis(50));
        let cut_before = keep::cuts();
        let raised = Instant::now();
        keep::raise_flag_only();
        let (closed, _) = asking.join().expect("the connecting thread");
        let took = raised.elapsed();
        let cut_after = keep::cuts();
        keep::open_up();
        assert_eq!(closed, Some(true));
        assert_eq!(cut_after, cut_before + 1, "the cut leaves its trace, once");
        assert!(took < SLICE * 4, "within a slice or so, not at the cap: {took:?}");
    }

    #[test]
    fn the_families_take_turns_and_the_last_good_address_leads() {
        let given = [a("[::1]:1"), a("[::2]:1"), a("127.0.0.1:1"), a("[::1]:1"), a("127.0.0.2:1")];
        assert_eq!(order(&given, None), vec![a("[::1]:1"), a("127.0.0.1:1"), a("[::2]:1"), a("127.0.0.2:1")]);
        assert_eq!(order(&given, Some(a("127.0.0.2:1")))[0], a("127.0.0.2:1"));
        assert_eq!(order(&given, Some(a("10.0.0.1:1")))[0], a("[::1]:1"), "an address not resolved now is not tried");
        let v4 = [a("127.0.0.1:1"), a("127.0.0.2:1"), a("[::1]:1")];
        assert_eq!(order(&v4, None), vec![a("127.0.0.1:1"), a("[::1]:1"), a("127.0.0.2:1")]);
        assert!(order(&[], None).is_empty());
    }

    static RESOLVED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    #[test]
    fn a_name_off_loopback_is_refused_before_it_is_resolved() {
        const CHILD: &str = "LOOPBACK_ONLY_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let out = std::process::Command::new(std::env::current_exe().expect("exe"))
                .args(["--exact", "dial::tests::a_name_off_loopback_is_refused_before_it_is_resolved", "--test-threads=1", "--nocapture"])
                .env(CHILD, "1")
                .env("ZIKARON_LOOPBACK_ONLY", "1")
                .output()
                .expect("child");
            assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            return;
        }
        fn counting(_: &str, _: u16) -> std::io::Result<Vec<SocketAddr>> {
            RESOLVED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(vec!["127.0.0.1:1".parse().expect("an address")])
        }
        let at = |url: &str| resolve_with(&crate::parse(url).expect("an address"), &Clock::start(Duration::from_secs(5)), counting);
        let got = at("https://mainnet.example/");
        assert_eq!(RESOLVED.load(std::sync::atomic::Ordering::SeqCst), 0, "victim: whoever runs the resolver a test asked for a public node's name: {got:?}");
        assert!(matches!(&got, Err(f @ Fail::Name(s)) if s.starts_with("mainnet.example: ") && held_to_loopback(f)), "as on a machine with no network; victim: a reader told a name that never resolved did not connect: {got:?}");
        let got = at("http://192.0.2.1:9/");
        assert!(matches!(&got, Err(f @ Fail::Connect(s)) if s.starts_with("192.0.2.1:9: ") && held_to_loopback(f)), "an address has no name to resolve: {got:?}");
        assert_eq!(RESOLVED.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(at("http://localhost:1/").is_ok() && RESOLVED.load(std::sync::atomic::Ordering::SeqCst) == 1, "the loopback name resolves as before");
    }
}
