use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;
use zikaron::json::{canon_bytes, Value};

pub const TRANSPORT: Duration = Duration::from_secs(30);

pub const MAX_ANSWER: usize = 64 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    Node,
    Index,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub ticket: u64,
    pub url: String,
    pub to: To,
    pub method: String,
    pub params: Value,
    pub body: Vec<u8>,
    pub within_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Came {
    Answer { status: u16, body: Vec<u8> },
    Late,
    Cut(String),
}

#[derive(Debug)]
pub struct Turn<T> {
    pub ask: Vec<Request>,
    pub drop: Vec<u64>,
    pub wake_ms: Option<u64>,
    pub done: Option<T>,
}

pub(crate) type Local<'a, R> = Pin<Box<dyn Future<Output = R> + 'a>>;

#[derive(Default)]
struct State {
    now: u64,
    ask: Vec<Request>,
    out: BTreeMap<u64, u64>,
    came: BTreeMap<u64, Came>,
    dropped: Vec<u64>,
    wakes: Vec<u64>,
    stirred: bool,
}

#[derive(Default)]
pub(crate) struct Port(RefCell<State>);

pub(crate) fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

impl Port {
    pub(crate) fn now(&self) -> u64 {
        self.0.borrow().now
    }

    pub(crate) fn wake_at(&self, at: u64) {
        self.0.borrow_mut().wakes.push(at);
    }

    pub(crate) fn stir(&self) {
        self.0.borrow_mut().stirred = true;
    }

    pub(crate) fn post(&self, ticket: u64, to: To, url: &str, method: &str, params: &Value, within: Duration) -> Reply<'_> {
        let body = canon_bytes(&Value::Obj(vec![
            ("id".into(), Value::Int(ticket)),
            ("jsonrpc".into(), Value::Str("2.0".into())),
            ("method".into(), Value::Str(method.into())),
            ("params".into(), params.clone()),
        ]));
        let mut s = self.0.borrow_mut();
        let until = s.now.saturating_add(ms(within));
        s.out.insert(ticket, until);
        s.ask.push(Request { ticket, url: url.to_string(), to, method: method.to_string(), params: params.clone(), body, within_ms: ms(within) });
        Reply { port: self, ticket }
    }

    pub(crate) async fn sleep(&self, d: Duration) {
        let until = self.now().saturating_add(ms(d));
        std::future::poll_fn(|_| self.reached(until)).await
    }

    pub(crate) fn reached(&self, until: u64) -> Poll<()> {
        if self.now() >= until {
            return Poll::Ready(());
        }
        self.wake_at(until);
        Poll::Pending
    }

    fn heard(&self, now: u64, answer: Option<(u64, Came)>) {
        let mut s = self.0.borrow_mut();
        s.now = s.now.max(now);
        if let Some((ticket, came)) = answer {
            if s.out.remove(&ticket).is_some() {
                s.came.insert(ticket, came);
            }
        }
        let late: Vec<u64> = s.out.iter().filter(|(_, until)| **until <= s.now).map(|(t, _)| *t).collect();
        for ticket in late {
            s.out.remove(&ticket);
            s.came.insert(ticket, Came::Late);
            s.dropped.push(ticket);
        }
    }
}

pub(crate) struct Reply<'a> {
    port: &'a Port,
    ticket: u64,
}

impl Future for Reply<'_> {
    type Output = Came;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Came> {
        match self.port.0.borrow_mut().came.remove(&self.ticket) {
            Some(came) => Poll::Ready(came),
            None => Poll::Pending,
        }
    }
}

impl Drop for Reply<'_> {
    fn drop(&mut self) {
        let mut s = self.port.0.borrow_mut();
        s.came.remove(&self.ticket);
        if s.out.remove(&self.ticket).is_some() {
            match s.ask.iter().position(|r| r.ticket == self.ticket) {
                Some(i) => {
                    s.ask.remove(i);
                }
                None => s.dropped.push(self.ticket),
            }
        }
    }
}

pub(crate) trait Ported {
    fn port(&self) -> &Port;
}

pub struct Machine<T> {
    work: Option<Local<'static, T>>,
    held: Rc<dyn Ported>,
}

impl<T> Machine<T> {
    pub(crate) fn new(held: Rc<dyn Ported>, work: Local<'static, T>) -> Machine<T> {
        Machine { work: Some(work), held }
    }

    pub fn tick(&mut self, now_ms: u64) -> Turn<T> {
        self.step(now_ms, None)
    }

    pub fn answer(&mut self, ticket: u64, came: Came, now_ms: u64) -> Turn<T> {
        self.step(now_ms, Some((ticket, came)))
    }

    fn step(&mut self, now: u64, answer: Option<(u64, Came)>) -> Turn<T> {
        let port = self.held.port();
        port.heard(now, answer);
        let mut done = None;
        while let Some(work) = self.work.as_mut() {
            {
                let mut s = port.0.borrow_mut();
                s.wakes.clear();
                s.stirred = false;
            }
            if let Poll::Ready(got) = work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                done = Some(got);
                self.work = None;
            } else if !port.0.borrow().stirred {
                break;
            }
        }
        let mut s = port.0.borrow_mut();
        let wake_ms = if self.work.is_some() { s.wakes.iter().chain(s.out.values()).min().copied() } else { None };
        Turn { ask: std::mem::take(&mut s.ask), drop: std::mem::take(&mut s.dropped), wake_ms, done }
    }
}

pub(crate) fn grace_after(first_ms: u64) -> u64 {
    first_ms.saturating_mul(2).max(ms(crate::endpoints::GRACE_LEAST))
}

pub(crate) async fn until_enough<R>(port: &Port, items: Vec<Local<'_, R>>, lost: impl Fn() -> R, mut enough: impl FnMut(&[Option<R>]) -> bool, answered: impl Fn(&R) -> bool) -> Vec<Option<R>> {
    let n = items.len();
    let mut slots: Vec<Option<R>> = (0..n).map(|_| None).collect();
    let mut out: Vec<Option<Local<'_, R>>> = items.into_iter().map(Some).collect();
    let began = port.now();
    let mut until: Option<u64> = None;
    let stopped = std::future::poll_fn(|cx| {
        for i in 0..n {
            let Some(asking) = out[i].as_mut() else { continue };
            let Poll::Ready(got) = asking.as_mut().poll(cx) else { continue };
            out[i] = None;
            slots[i] = Some(got);
            if n == 1 {
                return Poll::Ready(true);
            }
            if enough(&slots) {
                return Poll::Ready(true);
            }
            if until.is_none() && slots[i].as_ref().is_some_and(&answered) {
                until = Some(port.now().saturating_add(grace_after(port.now() - began)));
            }
        }
        if out.iter().all(Option::is_none) {
            return Poll::Ready(false);
        }
        match until {
            Some(at) => port.reached(at).map(|()| false),
            None => Poll::Pending,
        }
    })
    .await;
    if !stopped {
        for s in slots.iter_mut().filter(|s| s.is_none()) {
            *s = Some(lost());
        }
    }
    slots
}
