use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use zikaron_webread::{Action, Came, Keep, Machine, Outcome, Question, Reader, Request, Table};

#[derive(Default)]
struct Desk {
    next: usize,
    new: Vec<(usize, Machine<Outcome>)>,
    told: BTreeMap<usize, Outcome>,
    now: u64,
    wakes: Vec<u64>,
}

#[derive(Clone)]
pub struct Asker {
    reader: Reader,
    keep: Option<Rc<dyn Keep>>,
    action: Action,
    desk: Rc<RefCell<Desk>>,
}

pub struct Asked {
    desk: Rc<RefCell<Desk>>,
    slot: usize,
}

impl Future for Asked {
    type Output = Outcome;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Outcome> {
        match self.desk.borrow_mut().told.remove(&self.slot) {
            Some(o) => Poll::Ready(o),
            None => Poll::Pending,
        }
    }
}

pub struct Rest {
    desk: Rc<RefCell<Desk>>,
    until: u64,
}

impl Future for Rest {
    type Output = ();
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        let mut d = self.desk.borrow_mut();
        if d.now >= self.until {
            return Poll::Ready(());
        }
        d.wakes.push(self.until);
        Poll::Pending
    }
}

pub type Part<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

pub async fn all<T>(parts: Vec<Part<'_, T>>, at_once: usize) -> Vec<T> {
    let mut open: Vec<Option<Part<'_, T>>> = parts.into_iter().map(Some).collect();
    let mut got: Vec<Option<T>> = open.iter().map(|_| None).collect();
    std::future::poll_fn(|cx| {
        let mut room = at_once.max(1);
        for (part, slot) in open.iter_mut().zip(got.iter_mut()) {
            while let Some(p) = part.as_mut().filter(|_| room > 0) {
                match p.as_mut().poll(cx) {
                    Poll::Ready(t) => {
                        *slot = Some(t);
                        *part = None;
                    }
                    Poll::Pending => {
                        room -= 1;
                        break;
                    }
                }
            }
        }
        if open.iter().all(Option::is_none) { Poll::Ready(()) } else { Poll::Pending }
    })
    .await;
    got.into_iter().flatten().collect()
}

pub async fn both<A, B>(a: impl Future<Output = A>, b: impl Future<Output = B>) -> (A, B) {
    let (mut a, mut b) = (Box::pin(a), Box::pin(b));
    let (mut one, mut two) = (None, None);
    std::future::poll_fn(|cx| {
        if one.is_none() {
            if let Poll::Ready(x) = a.as_mut().poll(cx) {
                one = Some(x);
            }
        }
        if two.is_none() {
            if let Poll::Ready(x) = b.as_mut().poll(cx) {
                two = Some(x);
            }
        }
        match (one.take(), two.take()) {
            (Some(x), Some(y)) => Poll::Ready((x, y)),
            (x, y) => {
                (one, two) = (x, y);
                Poll::Pending
            }
        }
    })
    .await
}

impl Asker {
    pub fn anew(&self) -> Asker {
        Asker { action: self.reader.action(self.keep.clone()), ..self.clone() }
    }

    pub fn now(&self) -> u64 {
        self.desk.borrow().now
    }

    pub fn rest(&self, ms: u64) -> Rest {
        Rest { desk: self.desk.clone(), until: self.now().saturating_add(ms) }
    }

    pub fn ask(&self, table: &Table, question: Question) -> Asked {
        let machine = self.action.ask(table, question);
        let mut d = self.desk.borrow_mut();
        let slot = d.next;
        d.next += 1;
        d.new.push((slot, machine));
        Asked { desk: self.desk.clone(), slot }
    }
}

struct Job<T> {
    id: u64,
    work: Pin<Box<dyn Future<Output = T>>>,
    desk: Rc<RefCell<Desk>>,
    out: BTreeMap<usize, Machine<Outcome>>,
    wakes: BTreeMap<usize, u64>,
}

pub struct Reads<T> {
    reader: Reader,
    jobs: Vec<Job<T>>,
    started: u64,
    asked_by: BTreeMap<u64, (u64, usize)>,
}

pub struct Beat<T> {
    pub ask: Vec<Request>,
    pub drop: Vec<u64>,
    pub wake_ms: Option<u64>,
    pub done: Vec<T>,
}

impl<T> Default for Reads<T> {
    fn default() -> Reads<T> {
        Reads { reader: Reader::new(), jobs: Vec::new(), started: 0, asked_by: BTreeMap::new() }
    }
}

impl<T> Reads<T> {
    pub fn start<F: Future<Output = T> + 'static>(&mut self, keep: Option<Rc<dyn Keep>>, work: impl FnOnce(Asker) -> F) {
        let desk = Rc::new(RefCell::new(Desk::default()));
        let asker = Asker { reader: self.reader.clone(), action: self.reader.action(keep.clone()), keep, desk: desk.clone() };
        self.started += 1;
        self.jobs.push(Job { id: self.started, work: Box::pin(work(asker)), desk, out: BTreeMap::new(), wakes: BTreeMap::new() });
    }

    pub fn idle(&self) -> bool {
        self.jobs.is_empty()
    }

    pub fn beat(&mut self, now_ms: u64, mut answer: Option<(u64, Came)>) -> Beat<T> {
        let mut beat = Beat { ask: Vec::new(), drop: Vec::new(), wake_ms: None, done: Vec::new() };
        let to = answer.as_ref().and_then(|(t, _)| self.asked_by.remove(t));
        let mut left = Vec::new();
        for mut job in std::mem::take(&mut self.jobs) {
            let mut stirred: Vec<usize> = job.out.keys().copied().collect();
            job.desk.borrow_mut().now = now_ms;
            let done = loop {
                for slot in std::mem::take(&mut stirred) {
                    let Some(m) = job.out.get_mut(&slot) else { continue };
                    let turn = match (to, &answer) {
                        (Some(s), Some((ticket, _))) if s == (job.id, slot) => {
                            let ticket = *ticket;
                            let Some((_, came)) = answer.take() else { continue };
                            m.answer(ticket, came, now_ms)
                        }
                        _ => m.tick(now_ms),
                    };
                    for r in &turn.ask {
                        self.asked_by.insert(r.ticket, (job.id, slot));
                    }
                    for t in &turn.drop {
                        self.asked_by.remove(t);
                    }
                    beat.ask.extend(turn.ask);
                    beat.drop.extend(turn.drop);
                    match turn.wake_ms {
                        Some(w) => job.wakes.insert(slot, w),
                        None => job.wakes.remove(&slot),
                    };
                    if let Some(o) = turn.done {
                        job.out.remove(&slot);
                        job.wakes.remove(&slot);
                        job.desk.borrow_mut().told.insert(slot, o);
                    }
                }
                job.desk.borrow_mut().wakes.clear();
                if let Poll::Ready(t) = job.work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                    break Some(t);
                }
                let new = std::mem::take(&mut job.desk.borrow_mut().new);
                if new.is_empty() {
                    break None;
                }
                stirred = new.iter().map(|(s, _)| *s).collect();
                job.out.extend(new);
            };
            match done {
                Some(t) => {
                    beat.done.push(t);
                    let open: Vec<u64> = self.asked_by.iter().filter(|(_, (id, _))| *id == job.id).map(|(t, _)| *t).collect();
                    for t in open {
                        self.asked_by.remove(&t);
                        beat.ask.retain(|r| r.ticket != t);
                        beat.drop.push(t);
                    }
                }
                None => left.push(job),
            }
        }
        beat.wake_ms = left.iter().flat_map(|j| j.wakes.values().copied().chain(j.desk.borrow().wakes.iter().copied()).collect::<Vec<_>>()).min();
        self.jobs = left;
        beat
    }
}
