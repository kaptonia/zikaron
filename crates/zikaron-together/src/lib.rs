#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn new() -> Stop {
        Stop(Arc::new(AtomicBool::new(false)))
    }

    pub fn is_set(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    pub fn flag(&self) -> Arc<AtomicBool> {
        self.0.clone()
    }

    fn set(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Got<R, E> {
    Read(R),
    Failed(E),
    Late,
    Lost,
}

impl<R, E> Got<R, E> {
    pub fn read(&self) -> Option<&R> {
        match self {
            Got::Read(r) => Some(r),
            _ => None,
        }
    }

    pub fn is_read(&self) -> bool {
        matches!(self, Got::Read(_))
    }

    fn of(r: Result<R, E>) -> Got<R, E> {
        match r {
            Ok(r) => Got::Read(r),
            Err(e) => Got::Failed(e),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Each<P> {
    pub chain: u64,
    pub part: P,
    pub within: Option<Duration>,
}

impl<P> Each<P> {
    pub fn new(chain: u64, part: P, within: Option<Duration>) -> Each<P> {
        Each { chain, part, within }
    }
}

type Sent<R, E> = (usize, Option<Result<R, E>>);

pub fn read<P, R, E, F, L>(chains: Vec<Each<P>>, read: F, mut land: L) -> Vec<(u64, Got<R, E>)>
where
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static,
    F: Fn(u64, P, &Stop) -> Result<R, E> + Send + Sync + 'static,
    L: FnMut(u64, &Got<R, E>),
{
    let n = chains.len();
    let ids: Vec<u64> = chains.iter().map(|c| c.chain).collect();
    let mut slots: Vec<Option<Got<R, E>>> = (0..n).map(|_| None).collect();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 && chains[0].within.is_none() {
        let Some(one) = chains.into_iter().next() else { return Vec::new() };
        let stop = Stop::new();
        let got = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(one.chain, one.part, &stop))) {
            Ok(r) => Got::of(r),
            Err(_) => Got::Lost,
        };
        land(one.chain, &got);
        return vec![(one.chain, got)];
    }
    let read = Arc::new(read);
    let (tx, rx) = mpsc::channel::<Sent<R, E>>();
    let started = Instant::now();
    let mut stops: Vec<Stop> = Vec::with_capacity(n);
    let mut deadlines: Vec<Option<Instant>> = Vec::with_capacity(n);
    let mut here: Vec<(usize, Arc<Mutex<Option<P>>>)> = Vec::new();
    for (i, each) in chains.into_iter().enumerate() {
        let stop = Stop::new();
        stops.push(stop.clone());
        deadlines.push(each.within.map(|d| started + d));
        let held = Arc::new(Mutex::new(Some(each.part)));
        let (read, tx, taken, chain) = (read.clone(), tx.clone(), held.clone(), each.chain);
        let thread = std::thread::Builder::new().name(format!("zikaron-together-{chain}")).spawn(move || {
            let part = taken.lock().unwrap_or_else(|e| e.into_inner()).take();
            let got = part.and_then(|p| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(chain, p, &stop))).ok());
            let _ = tx.send((i, got));
        });
        if thread.is_err() {
            here.push((i, held));
        }
    }
    drop(tx);
    let mut pending = n;
    for (i, held) in here {
        let part = held.lock().unwrap_or_else(|e| e.into_inner()).take();
        let got = match part.map(|p| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(ids[i], p, &stops[i])))) {
            Some(Ok(r)) => Got::of(r),
            _ => Got::Lost,
        };
        land(ids[i], &got);
        slots[i] = Some(got);
        pending -= 1;
    }
    while pending > 0 {
        let next = (0..n).filter(|i| slots[*i].is_none()).filter_map(|i| deadlines[i]).min();
        let got = match next {
            Some(at) => rx.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected),
        };
        match got {
            Ok((i, r)) => {
                if slots[i].is_some() {
                    continue;
                }
                let g = match r {
                    Some(r) => Got::of(r),
                    None => Got::Lost,
                };
                land(ids[i], &g);
                slots[i] = Some(g);
                pending -= 1;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let now = Instant::now();
                for i in 0..n {
                    if slots[i].is_none() && deadlines[i].is_some_and(|d| d <= now) {
                        stops[i].set();
                        land(ids[i], &Got::Late);
                        slots[i] = Some(Got::Late);
                        pending -= 1;
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                for i in 0..n {
                    if slots[i].is_none() {
                        land(ids[i], &Got::Lost);
                        slots[i] = Some(Got::Lost);
                    }
                }
                pending = 0;
            }
        }
    }
    ids.into_iter().zip(slots).map(|(c, g)| (c, g.unwrap_or(Got::Lost))).collect()
}

pub fn read_here<P, R, E, F, L>(chains: Vec<(u64, P)>, read: F, mut land: L) -> Vec<(u64, Got<R, E>)>
where
    P: Send,
    R: Send,
    E: Send,
    F: Fn(u64, P) -> Result<R, E> + Sync,
    L: FnMut(u64, &Got<R, E>),
{
    let n = chains.len();
    let ids: Vec<u64> = chains.iter().map(|(c, _)| *c).collect();
    let one = |chain: u64, part: P| match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(chain, part))) {
        Ok(r) => Got::of(r),
        Err(_) => Got::Lost,
    };
    if n <= 1 {
        return chains
            .into_iter()
            .map(|(c, p)| {
                let got = one(c, p);
                land(c, &got);
                (c, got)
            })
            .collect();
    }
    let mut slots: Vec<Option<Got<R, E>>> = (0..n).map(|_| None).collect();
    std::thread::scope(|s| {
        let (tx, rx) = mpsc::channel::<(usize, Got<R, E>)>();
        let mut here: Vec<(usize, Arc<Mutex<Option<P>>>)> = Vec::new();
        for (i, (chain, part)) in chains.into_iter().enumerate() {
            let held = Arc::new(Mutex::new(Some(part)));
            let (tx, taken, one) = (tx.clone(), held.clone(), &one);
            let thread = std::thread::Builder::new().name(format!("zikaron-together-{chain}")).spawn_scoped(s, move || {
                let part = taken.lock().unwrap_or_else(|e| e.into_inner()).take();
                let got = part.map_or(Got::Lost, |p| one(chain, p));
                let _ = tx.send((i, got));
            });
            if thread.is_err() {
                here.push((i, held));
            }
        }
        drop(tx);
        for (i, held) in here {
            let part = held.lock().unwrap_or_else(|e| e.into_inner()).take();
            let got = part.map_or(Got::Lost, |p| one(ids[i], p));
            land(ids[i], &got);
            slots[i] = Some(got);
        }
        for (i, got) in rx.iter() {
            land(ids[i], &got);
            slots[i] = Some(got);
        }
    });
    ids.into_iter().zip(slots).map(|(c, g)| (c, g.unwrap_or(Got::Lost))).collect()
}
