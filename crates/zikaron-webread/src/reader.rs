use crate::judge::Missing;
use crate::machine::Machine;
use crate::node::{self, AsHeld, FeeReading, How, Reading};
use crate::nonce::{Gap, Own};
use crate::page::{Asked, Ctx, Keep, Memory, Page, Table};
use crate::patience::Class;
use crate::rpc::{Broke, Trouble as Raw};
use crate::said::Refusal;
use crate::scan::{AgreedLogs, IndexMiss, LogFilter};
use crate::logs::LogsSaid;
use crate::send::{Confirm, Said as ReceiptSaid};
use crate::sending::{self, Count, Sent, Unsent};
use crate::trouble::{with_left, Code, Trouble, Why};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use zikaron::json::Value;

#[derive(Clone, Default)]
pub struct Reader {
    page: Rc<RefCell<Page>>,
}

#[derive(Clone)]
pub struct Action {
    page: Rc<RefCell<Page>>,
    memory: Rc<RefCell<Memory>>,
    keep: Option<Rc<dyn Keep>>,
}

#[derive(Clone, Debug)]
pub enum Question {
    Nodes,
    Ask { method: String, params: Value, how: How },
    Head,
    HeadTime,
    HeadTimeNow,
    BlockTime(u64),
    Balance([u8; 20]),
    Fees,
    Logs { filter: LogFilter, from: u64, to: u64 },
    Nonce { from: [u8; 20], own: Vec<Own> },
    Gap { from: [u8; 20], own: Vec<Own>, nonce: u64 },
    Gas { call: Value, every: bool },
    DataFee(Vec<u8>),
    Send { raw: Vec<u8>, every: bool },
    Receipt { tx: [u8; 32], wait: Duration, beats: Vec<Duration> },
    Held([u8; 32]),
}

#[derive(Clone, Debug)]
pub enum Told {
    Nodes,
    Reading(Reading),
    Head { block: u64, nodes: usize },
    HeadTime { time: u64, block: u64, nodes: usize },
    Time(u64),
    Balance { wei: u128, reading: Reading },
    Fees(FeeReading),
    Logs { read: AgreedLogs, each: Vec<(usize, LogsSaid)> },
    Nonce { next: u64, counts: Vec<Count> },
    Gap(Option<Gap>),
    Gas(u64),
    DataFee(u128),
    Sent(Result<Sent, Unsent>),
    Receipt { read: Confirm, each: Vec<(usize, ReceiptSaid)> },
    Held(AsHeld),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Served {
    Chain(u64),
    NoName,
    Unheard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silence {
    Late,
    Cut,
    Limited,
    Reverted,
    OtherChain,
    Refused,
    Unreadable,
}

impl Silence {
    pub fn of(m: &Missing) -> Silence {
        let t = match m {
            Missing::Unreadable(_) => return Silence::Unreadable,
            Missing::Trouble(t) => t,
        };
        if crate::patience::class_of(t) == Class::RateLimited {
            return Silence::Limited;
        }
        match (t, crate::said::refusal(t)) {
            (Raw::Node(_), Some(Refusal::Reverted)) => Silence::Reverted,
            (_, Some(Refusal::WrongChain)) => Silence::OtherChain,
            (Raw::Transport(Broke::Late { .. }), _) => Silence::Late,
            (Raw::Transport(Broke::Said(_)), _) => Silence::Cut,
            (Raw::Transport(Broke::NotJson | Broke::Shapeless { .. } | Broke::Overlong { .. } | Broke::Unread { .. }), _) => Silence::Unreadable,
            _ => Silence::Refused,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub told: Result<Told, Trouble>,
    pub places: usize,
    pub left: Vec<Why>,
    pub chains: Vec<Served>,
    pub asked: Vec<Asked>,
    pub index_missed: Vec<IndexMiss>,
}

impl Reader {
    pub fn new() -> Reader {
        Reader::default()
    }

    pub fn action(&self, keep: Option<Rc<dyn Keep>>) -> Action {
        Action { page: self.page.clone(), memory: Rc::default(), keep }
    }
}

impl Action {
    pub fn log_asks_at_most(&self, n: u64) {
        self.memory.borrow_mut().asks = n.clamp(crate::action::ASKS_MIN, crate::action::ASKS_MAX);
    }

    pub fn ask(&self, table: &Table, question: Question) -> Machine<Outcome> {
        crate::seam();
        let cx = Rc::new(Ctx::new(self.page.clone(), self.memory.clone(), self.keep.clone(), table.clone()));
        let held = cx.clone();
        Machine::new(cx, Box::pin(async move { outcome(&held, question).await }))
    }
}

async fn outcome(cx: &Ctx, question: Question) -> Outcome {
    let logs = matches!(question, Question::Logs { .. });
    let (told, left) = match if logs { node::open_each(cx).await } else { node::serving(cx).await } {
        Ok((urls, left)) => (told(cx, &urls, question).await.map_err(|t| with_left(t, &left)), left),
        Err(t) => (Err(t), Vec::new()),
    };
    let chain = cx.chain();
    let chains = cx
        .table
        .nodes
        .iter()
        .map(|url| {
            let place = crate::endpoints::place_of(url);
            match cx.page(|p| (p.serves.get(&(place, chain)).copied(), p.unheard.get(url).is_some_and(|c| c.contains(&chain)))) {
                (Some(id), _) => Served::Chain(id),
                (None, true) => Served::Unheard,
                (None, false) => Served::NoName,
            }
        })
        .collect();
    Outcome {
        told,
        places: crate::endpoints::distinct_places(cx.table.nodes.iter().map(String::as_str)),
        left,
        chains,
        asked: cx.told.take(),
        index_missed: cx.memory(|m| m.index_missed.iter().filter(|m| m.chain == chain).cloned().collect()),
    }
}

async fn told(cx: &Ctx, urls: &[String], question: Question) -> Result<Told, Trouble> {
    if urls.is_empty() && !matches!(question, Question::Held(_)) {
        return Err(Trouble::text(Code::NoEndpoint, cx.chain().to_string()));
    }
    Ok(match question {
        Question::Nodes => Told::Nodes,
        Question::Ask { method, params, how } => Told::Reading(node::ask(cx, urls, &method, &params, &how).await?),
        Question::Head => {
            let (block, nodes) = node::head_block(cx, urls).await?;
            Told::Head { block, nodes }
        }
        Question::HeadTime => {
            let (time, block, nodes) = node::head_time(cx, urls).await?;
            Told::HeadTime { time, block, nodes }
        }
        Question::HeadTimeNow => {
            let high = node::high_head(cx, urls).await?;
            Told::Time(node::block_time(cx, urls, high).await?)
        }
        Question::BlockTime(n) => Told::Time(node::block_time(cx, urls, n).await?),
        Question::Balance(who) => {
            let (wei, reading) = node::balance(cx, urls, &who).await?;
            Told::Balance { wei, reading }
        }
        Question::Fees => Told::Fees(node::fee_reading(cx, urls).await),
        Question::Logs { filter, from, to } => {
            let (read, each) = crate::logs::logs_agreed(cx, urls, &filter, from, to).await;
            Told::Logs { read, each }
        }
        Question::Nonce { from, own } => {
            let (next, counts) = sending::next(cx, urls, &from, &own).await?;
            Told::Nonce { next, counts }
        }
        Question::Gap { from, own, nonce } => Told::Gap(sending::gap(cx, urls, &from, &own, nonce).await),
        Question::Gas { call, every } => Told::Gas(sending::gas(cx, urls, &call, every).await?),
        Question::DataFee(payload) => Told::DataFee(sending::data_fee(cx, urls, &payload).await?),
        Question::Send { raw, every: false } => Told::Sent(sending::one_takes(cx, urls, &raw).await),
        Question::Send { raw, every: true } => Told::Sent(sending::every_takes(cx, urls, &raw).await),
        Question::Receipt { tx, wait, beats } => {
            let (read, each) = sending::confirm(cx, urls, &tx, wait, &beats).await;
            Told::Receipt { read, each }
        }
        Question::Held(tx) => Told::Held(node::tx_as_held(cx, urls, &tx).await),
    })
}
