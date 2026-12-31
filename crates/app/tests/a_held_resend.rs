use app::handset::{boot, Hand, Start};
use app::lang::Lang;
use app::task::{Kind, Offer, Stuck};
use std::sync::{mpsc, Arc};
use zikaron::json::{parse, Value};
use zikaron_anchor::send::Fees;

const TX: &str = "0x00000000000000000000000000000000000000000000000000000000000000b1";

fn stuck(max_fee: u64) -> Stuck {
    let fees = |max_fee| Fees { max_fee, priority: 1, gas_limit: 60_000, from_chain: true, data: 0 };
    Stuck { txs: vec![TX.to_string()], chain: 31_337, from: [0x11; 20], nonce: 5, to: [0x22; 20], input: Vec::new(), sent: fees(2), offer: Offer::Unheld { fees: fees(max_fee), base_now: 1 }, left: Vec::new(), unpriced: None, need: None, replay: None }
}

fn press(h: &mut Hand, cap: u64) -> Value {
    h.act(&parse(format!(r#"{{"do":"BumpFee","tx":"{TX}","cap":"{cap}"}}"#).as_bytes()).expect("json"))
}

fn answers(h: &mut Hand, now: &mut u64) -> Vec<Value> {
    let mut all = Vec::new();
    for _ in 0..40 {
        *now += 100;
        let t = h.turn(*now).out();
        all.extend(t.member("landed").and_then(Value::as_arr).cloned().unwrap_or_default());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    all.retain(|a| a.member("of").is_some());
    all
}

#[test]
fn a_resend_pressed_while_a_receipt_is_read_waits_for_it_and_is_answered_once() {
    let root = std::env::temp_dir().join(format!("zk-held-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut now = 1_700_000_000_000;
    let mut h = boot(&Start { root: root.display().to_string(), lang: Some(Lang::En), now_ms: now }, Arc::new(|| {})).expect("starts");
    for (offered, cap, code) in [(9, 8, Some("CAP_BELOW")), (9, 9, None)] {
        let (go, wait) = mpsc::channel::<()>();
        let _ = h.shell.tasks.spawn(Kind::Anchor, move || {
            let _ = wait.recv();
            Err(app::fault::Fault::known(app::fault::Known::Unreachable, String::new()))
        });
        let got = press(&mut h, cap);
        assert_eq!((got.member("applied").and_then(Value::as_str), got.member("of").and_then(Value::as_str)), (Some("Started"), Some("anchor")));
        assert!(answers(&mut h, &mut now).is_empty(), "nothing goes out while the receipt is being read");
        h.shell.stuck = Some(stuck(offered));
        go.send(()).expect("the round ends");
        let said = answers(&mut h, &mut now);
        assert_eq!(said.len(), 1, "victim: one whose press was lost, and who pays twice for pressing again: {said:?}");
        let fault = said[0].member("fault").and_then(|f| f.member("code")).and_then(Value::as_str);
        match code {
            Some(c) => assert_eq!(fault, Some(c), "the price went past what was shown"),
            None => assert!(fault.is_some_and(|f| f != "CAP_BELOW"), "it was tried, and refused for this machine's own reason: {said:?}"),
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}
