use crate::table::{self as eb, BridgeKind, Flow};

use crate::abi::{self, Call};
use crate::host::{Book, Said, Sender};

pub fn call_for(kind: BridgeKind, at: &str) -> Result<Call, String> {
    match kind {
        BridgeKind::Arb => abi::deposit_eth(at),
        BridgeKind::Op => abi::bridge_eth(at, eb::DEPOSIT_MIN_GAS),
    }
}

pub fn in_flight<X>(flows: &[Flow<X>], from: u64, to: u64) -> bool {
    eb::in_flight_between(flows, from, to, eb::KIND)
}

#[derive(Debug)]
pub enum Failed<E> {
    Unsaved(Said),
    Send(E),
}

pub fn send<B: Book, S: Sender>(book: &B, sender: &S, f: Flow<B::X>, call: &Call, value: &str) -> Result<S::Sent, Failed<S::Fail>> {
    send_step(book, sender, f, eb::STEP_DEPOSIT, call, value)
}

pub fn send_step<B: Book, S: Sender>(book: &B, sender: &S, f: Flow<B::X>, step: &str, call: &Call, value: &str) -> Result<S::Sent, Failed<S::Fail>> {
    let id = f.id.clone();
    book.begin(f).map_err(Failed::Unsaved)?;
    let note = |x: &mut Flow<B::X>, tx: &str| if step == eb::STEP_DEPOSIT { eb::sent(x, tx) } else { eb::step_sent(x, step, tx) };
    let noted = |tx: &str| book.change(&id, &mut |x| note(x, tx));
    match sender.send(call, value, &noted) {
        Ok(d) => {
            let tx = sender.tx_of(&d);
            let held = book.flows().ok().is_some_and(|l| l.iter().any(|x| x.id != id && eb::step(x, step).is_some_and(|s| s.tx.eq_ignore_ascii_case(&tx))));
            if held {
                let _ = book.done(&id);
            } else {
                let _ = book.change(&id, &mut |x| note(x, &tx));
            }
            Ok(d)
        }
        Err(e) => {
            let unsent = book.flows().ok().and_then(|l| l.into_iter().find(|x| x.id == id)).is_some_and(|x| eb::step(&x, step).is_none_or(|s| s.tx.is_empty()));
            if unsent {
                let _ = book.done(&id);
            }
            Err(Failed::Send(e))
        }
    }
}

pub fn reverted<B: Book>(book: &B, id: &str) {
    let _ = book.done(id);
}
