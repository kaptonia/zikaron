use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron_together::{read, Each, Got};

const WAIT: Duration = Duration::from_secs(20);

#[test]
fn a_slow_chain_does_not_hold_back_the_ones_already_read() {
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go = Arc::new(Mutex::new(go_rx));
    let held = go.clone();
    let mut order: Vec<u64> = Vec::new();
    let got = read(
        vec![Each::new(1, (), None), Each::new(2, (), None)],
        move |chain, (), _| -> Result<&'static str, String> {
            if chain == 2 {
                let rx = held.lock().unwrap_or_else(|e| e.into_inner());
                return rx.recv_timeout(WAIT).map(|()| "slow").map_err(|_| "never let go".to_string());
            }
            Ok("fast")
        },
        |chain, _| {
            order.push(chain);
            if chain == 1 {
                let _ = go_tx.send(());
            }
        },
    );
    assert_eq!(order, vec![1, 2], "the fast chain lands while the slow one still reads, and the slow one is let go only by that landing");
    assert_eq!(got, vec![(1, Got::Read("fast")), (2, Got::Read("slow"))], "each chain's own result, in the order given");
}

#[test]
fn a_chain_not_read_is_handed_back_with_its_chain_and_why() {
    let got = read(
        vec![Each::new(10, "a", None), Each::new(42_161, "b", None), Each::new(31_337, "c", None)],
        |chain, part, _| if chain == 42_161 { Err(format!("{part}: node down")) } else { Ok(part.to_string()) },
        |_, _| {},
    );
    assert_eq!(got, vec![(10, Got::Read("a".to_string())), (42_161, Got::Failed("b: node down".to_string())), (31_337, Got::Read("c".to_string()))]);
}

#[test]
fn at_its_limit_a_chain_is_late_the_call_returns_and_the_late_read_is_told_to_stop() {
    let (free_tx, free_rx) = mpsc::channel::<()>();
    let (seen_tx, seen_rx) = mpsc::channel::<bool>();
    let free = Arc::new(Mutex::new(free_rx));
    let seen = Arc::new(Mutex::new(seen_tx));
    let mut landed: Vec<(u64, bool)> = Vec::new();
    let got = read(
        vec![Each::new(1, (), Some(WAIT)), Each::new(2, (), Some(Duration::from_millis(50)))],
        move |chain, (), stop| -> Result<u64, String> {
            if chain == 2 {
                let _ = free.lock().unwrap_or_else(|e| e.into_inner()).recv_timeout(WAIT);
                let _ = seen.lock().unwrap_or_else(|e| e.into_inner()).send(stop.is_set());
                return Ok(2);
            }
            Ok(1)
        },
        |chain, g| landed.push((chain, *g == Got::Late)),
    );
    assert_eq!(got, vec![(1, Got::Read(1)), (2, Got::Late)], "the call came back at the slow chain's limit with the fast chain read");
    landed.sort();
    assert_eq!(landed, vec![(1, false), (2, true)], "both landed: the fast chain read, the slow one late");
    let _ = free_tx.send(());
    assert_eq!(seen_rx.recv_timeout(WAIT), Ok(true), "the late read finds its stop set");
}

#[test]
fn no_chain_reads_nothing_and_lands_nothing() {
    let mut landed = 0usize;
    let got: Vec<(u64, Got<(), ()>)> = read(Vec::<Each<()>>::new(), |_, (), _| Ok(()), |_, _| landed += 1);
    assert!(got.is_empty());
    assert_eq!(landed, 0);
}

#[test]
fn each_chain_lands_exactly_once_whatever_becomes_of_it() {
    let (_keep, never) = mpsc::channel::<()>();
    let never = Arc::new(Mutex::new(never));
    let mut landed: Vec<u64> = Vec::new();
    let got = read(
        vec![Each::new(1, (), None), Each::new(2, (), None), Each::new(3, (), Some(Duration::from_millis(50))), Each::new(4, (), None)],
        move |chain, (), _| -> Result<u64, u64> {
            match chain {
                2 => Err(2),
                3 => {
                    let _ = never.lock().unwrap_or_else(|e| e.into_inner()).recv_timeout(WAIT);
                    Ok(3)
                }
                4 => panic!("a read that breaks"),
                c => Ok(c),
            }
        },
        |chain, _| landed.push(chain),
    );
    landed.sort_unstable();
    assert_eq!(landed, vec![1, 2, 3, 4], "read, failed, late and broken each land once");
    assert_eq!(got, vec![(1, Got::Read(1)), (2, Got::Failed(2)), (3, Got::Late), (4, Got::Lost)]);
}

#[test]
fn one_chain_with_no_limit_is_read_on_the_callers_own_thread() {
    let here = std::thread::current().id();
    let got = read(vec![Each::new(7, (), None)], move |_, (), _| -> Result<bool, ()> { Ok(std::thread::current().id() == here) }, |_, _| {});
    assert_eq!(got, vec![(7, Got::Read(true))]);
}

#[test]
fn chains_read_here_borrow_their_parts_and_each_lands_once_as_it_comes() {
    let mut slots = [0u64; 3];
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go = Mutex::new(go_rx);
    let mut order: Vec<u64> = Vec::new();
    let parts: Vec<(u64, &mut u64)> = vec![1u64, 2, 3].into_iter().zip(slots.iter_mut()).collect();
    let got = zikaron_together::read_here(
        parts,
        |chain, slot: &mut u64| -> Result<u64, String> {
            if chain == 3 {
                go.lock().unwrap_or_else(|e| e.into_inner()).recv_timeout(WAIT).map_err(|_| "never let go".to_string())?;
            }
            if chain == 2 {
                return Err("node down".to_string());
            }
            *slot = chain * 10;
            Ok(chain)
        },
        |chain, _| {
            order.push(chain);
            if order.len() == 2 {
                let _ = go_tx.send(());
            }
        },
    );
    assert_eq!(order.last(), Some(&3), "the slow chain lands last, let go only once the others landed");
    assert_eq!(got, vec![(1, Got::Read(1)), (2, Got::Failed("node down".to_string())), (3, Got::Read(3))]);
    assert_eq!(slots, [10, 0, 30], "each read wrote through its own borrowed part");
}
