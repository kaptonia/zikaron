use zikaron_ethbridge::host::{Log, Said};
use zikaron_ethbridge::table::{BASE_WITHDRAW, OP_WITHDRAW};
use zikaron_ethbridge::withdraw::{self as wd, Proves, Reach, Sent};
use zikaron::json::Value as In;

fn sample() -> In {
    sample_of("op-withdraw.json")
}

fn sample_of(name: &str) -> In {
    let b = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples").join(name)).expect("the sample is in the tree");
    zikaron::json::parse(&b).expect("the sample reads")
}

fn hex(s: &str) -> Vec<u8> {
    zikaron::hexfmt::decode(s.trim()).expect("hex in the sample")
}

fn word(s: &str) -> [u8; 32] {
    hex(s).try_into().expect("a word")
}

fn num(v: &In, k: &str) -> u64 {
    match v.member(k) {
        Some(In::Int(n)) => u64::try_from(*n).expect("a block number or time"),
        _ => panic!("{k} is not a number in the sample"),
    }
}

fn text<'a>(v: &'a In, k: &str) -> &'a str {
    v.member(k).and_then(In::as_str).unwrap_or_else(|| panic!("{k} is not text in the sample"))
}

fn list(v: &In, k: &str) -> Vec<Vec<u8>> {
    v.member(k).and_then(In::as_arr).map(Vec::as_slice).unwrap_or_default().iter().filter_map(In::as_str).map(hex).collect()
}

struct Chain(In);

impl Proves for Chain {
    fn l1_call(&self, at: &str, data: &[u8]) -> Result<Vec<u8>, Said> {
        self.l1_answer(at, data)?.ok_or_else(|| ("E_CHAIN_EXECUTION".to_string(), "reverted".to_string()))
    }

    fn l1_answer(&self, at: &str, data: &[u8]) -> Result<Option<Vec<u8>>, Said> {
        let asked = zikaron_ethbridge::abi::hex_of(data);
        if data[..4] == wd::GAME_COUNT.selector() {
            return Ok(Some(hex(text(&self.0, "l1_count"))));
        }
        for c in self.0.member("l1").and_then(In::as_arr).map(Vec::as_slice).unwrap_or_default() {
            if text(c, "to").eq_ignore_ascii_case(at) && text(c, "data").eq_ignore_ascii_case(&asked) {
                return Ok(c.member("out").and_then(In::as_str).map(hex));
            }
        }
        Err(("E_CHAIN_UNREAD".to_string(), format!("the sample holds no answer for {at} {asked}")))
    }

    fn l1_now(&self) -> Result<u64, Said> {
        Ok(num(&self.0, "l1_now"))
    }

    fn l2_head(&self) -> Result<u64, Said> {
        Ok(num(&self.0, "l2_head"))
    }

    fn l2_header(&self, n: u64) -> Result<(Vec<(String, String)>, [u8; 32]), Said> {
        let h = self.0.member("headers").and_then(|x| x.member(&n.to_string())).ok_or_else(|| ("E_CHAIN_UNREAD".to_string(), format!("no header {n} in the sample")))?;
        let fields = match h.member("fields") {
            Some(In::Obj(m)) => m.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect(),
            _ => Vec::new(),
        };
        Ok((fields, word(text(h, "hash"))))
    }

    fn l2_proof(&self, node: usize, addr: &str, _slot: &[u8; 32], n: u64) -> Option<(String, Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), Said>)> {
        if node > 0 {
            return None;
        }
        let p = self.0.member("proof").expect("a proof in the sample");
        assert_eq!((num(p, "block"), addr.to_ascii_lowercase()), (n, "0x4200000000000000000000000000000000000016".to_string()), "the proof is read at the block the game reaches, from the message passer");
        Some(("sample".to_string(), Ok((list(p, "account"), list(p, "storage")))))
    }

    fn l1_cost(&self, gas: u64) -> Result<u128, Said> {
        Ok(u128::from(gas))
    }

    fn l1_balance(&self, _who: &str) -> Result<u128, Said> {
        Ok(u128::MAX)
    }

    fn l1_code(&self, _who: &str) -> Result<bool, Said> {
        Ok(false)
    }

    fn l1_limit(&self, _from: &str, _call: &zikaron_ethbridge::abi::Call) -> Result<Result<u64, String>, Said> {
        Ok(Ok(0))
    }
}

#[test]
fn a_withdrawal_starts_only_when_a_game_can_prove_it_and_says_the_wait_before_the_claim() {
    let c = zikaron_ethbridge::steps::check(&Chain(sample()), &OP_WITHDRAW, "0x00000000000000000000000000000000000000a1", true).expect("mainnet pays and a game covers the newest state");
    let facts = wd::facts(&Chain(sample()), &OP_WITHDRAW).expect("facts");
    assert_eq!(c.claim_after, facts.maturity + facts.finality, "victim: one told a claim opens sooner than the portal allows");
}

fn logs(v: &In) -> Vec<Log> {
    v.member("logs").and_then(In::as_arr).map(Vec::as_slice).unwrap_or_default().iter().map(|l| Log { address: text(l, "address").to_string(), topics: l.member("topics").and_then(In::as_arr).map(Vec::as_slice).unwrap_or_default().iter().filter_map(In::as_str).map(word).collect(), data: hex(text(l, "data")), index: 0, block_hash: [0; 32] }).collect()
}

#[test]
fn a_real_mainnet_proof_is_rebuilt_byte_for_byte_from_the_chain() {
    let s = sample();
    let input = hex(text(&s, "prove_input"));
    let w = wd::tuple_of(&input[4..]).expect("the proof's withdrawal reads");
    let start = s.member("withdrawal").expect("the withdrawal");
    assert_eq!(wd::passed_of(&OP_WITHDRAW, &logs(start)), Some(w.clone()), "victim: one whose withdrawal is found again from its OP transaction and must be the very one proven");
    let p = Chain(s.clone());
    let facts = wd::facts(&p, &OP_WITHDRAW).expect("the portal's facts read");
    assert_eq!(facts.game_type, 9, "the portal proves with super-root games");
    let sent = Sent { hash: w.hash(), block: num(start, "block"), time: num(start, "time") };
    let picked = wd::pick(&p, &OP_WITHDRAW, &facts, Some(&sent), true).expect("the game is picked").expect("a game covers it");
    assert_eq!((picked.game.index, picked.game.reach, picked.l2_block), (0, Reach::Time(1_797_260_263), 160_830_743), "the game reaches a time; the block is the last one not after it");
    let call = wd::prove_call(&OP_WITHDRAW, &w, picked.game.index, &picked.out, &picked.proof).expect("the call builds");
    assert_eq!(call.data, input, "victim: one whose proof on mainnet would revert, a fee paid for nothing");
    let ahead = wd::pick(&p, &OP_WITHDRAW, &facts, None, true).expect("the check before sending reads").expect("a game can be proven against");
    assert_eq!(ahead.game.index, 0);
}

#[test]
fn a_game_whose_claim_does_not_match_is_passed_over() {
    let mut s = sample();
    if let In::Obj(m) = &mut s {
        for (k, v) in m.iter_mut() {
            if k == "l1" {
                if let In::Arr(calls) = v {
                    for c in calls.iter_mut() {
                        if let In::Obj(f) = c {
                            if f.iter().any(|(k, v)| k == "data" && v.as_str().is_some_and(|d| d.starts_with("0x5e234947"))) {
                                for (k, v) in f.iter_mut() {
                                    if k == "out" {
                                        *v = In::Str(format!("0x{}", "11".repeat(32)));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let input = hex(text(&s, "prove_input"));
    let w = wd::tuple_of(&input[4..]).unwrap();
    let start = s.member("withdrawal").unwrap();
    let p = Chain(s.clone());
    let facts = wd::facts(&p, &OP_WITHDRAW).unwrap();
    let sent = Sent { hash: w.hash(), block: num(start, "block"), time: num(start, "time") };
    let e = wd::pick(&p, &OP_WITHDRAW, &facts, Some(&sent), true).unwrap_err();
    assert_eq!(e.0, wd::E_FLOW_PROOF_BAD, "victim: one who would prove against a game that claims a root no node proves");
}

#[test]
fn real_claims_are_rebuilt_and_their_hashes_are_the_portals() {
    let s = sample();
    let plain = s.member("finalize").unwrap();
    let input = hex(text(plain, "input"));
    let w = wd::tuple_of(&input[4..]).expect("the claim's withdrawal reads");
    assert_eq!(w.hash(), word(text(plain, "hash")), "the hash is the one the portal logged as finalized");
    assert_eq!(wd::finalize_call(&OP_WITHDRAW, &w).unwrap().data, input);
    let usdt = s.member("finalize_usdt").unwrap();
    let input = hex(text(usdt, "input"));
    let w = wd::tuple_of(&input[4..]).expect("the old USDT claim's withdrawal reads");
    assert_eq!(w.hash(), word(text(usdt, "hash")), "an old USDT withdrawal, sent by the L2 messenger with its message, hashes as the portal does");
    assert_eq!(&w.sender, &[0x42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x07]);
    let prover = zikaron_ethbridge::abi::hex_of(&input[4 + 32 + 12..4 + 64]);
    assert_eq!(wd::finalize_for_call(&OP_WITHDRAW, &w, &prover).unwrap().data, input, "the claim for another prover is the call the portal took");
}

#[test]
fn a_real_base_proof_is_rebuilt_byte_for_byte_from_a_game_that_counts_blocks_by_its_sequence_number() {
    let s = sample_of("base-withdraw.json");
    let input = hex(text(&s, "prove_input"));
    let w = wd::tuple_of(&input[4..]).expect("the proof's withdrawal reads");
    let start = s.member("withdrawal").expect("the withdrawal");
    assert_eq!(wd::passed_of(&BASE_WITHDRAW, &logs(start)), Some(w.clone()), "victim: one whose Base withdrawal is found again from its Base transaction and must be the very one proven");
    let p = Chain(s.clone());
    let facts = wd::facts(&p, &BASE_WITHDRAW).expect("the portal's facts read");
    assert_eq!((facts.game_type, facts.maturity, facts.finality), (621, 86_400, 0), "Base's portal as read on mainnet");
    let sent = Sent { hash: w.hash(), block: num(start, "block"), time: num(start, "time") };
    let picked = wd::pick(&p, &BASE_WITHDRAW, &facts, Some(&sent), true).expect("the game is picked").expect("a game covers it");
    let Reach::Block(n) = picked.game.reach else { panic!("victim: one whose Base withdrawal is read against a time: {:?}", picked.game.reach) };
    assert_eq!(picked.l2_block, n, "the game's sequence number is the Base block proven at");
    let ends = picked.game.ends.expect("the game says when it resolves");
    assert!(ends > picked.game.created, "the game resolves after it is created");
    let call = wd::prove_call(&BASE_WITHDRAW, &w, picked.game.index, &picked.out, &picked.proof).expect("the call builds");
    assert_eq!(call.data, input, "victim: one whose proof on mainnet would revert, a fee paid for nothing");
    let wait = wd::claim_wait(&facts, &picked.game);
    assert_eq!(wait, facts.maturity.max(ends - picked.game.created + facts.finality), "victim: one told a Base claim opens a day after proving while the game resolves days later");
    assert_eq!(wd::claim_at(&facts, picked.game.created, Some(ends)), ends.max(picked.game.created + facts.maturity), "the claim opens when the game resolves, not before the proof's own wait");
    let c = zikaron_ethbridge::steps::check(&Chain(s), &BASE_WITHDRAW, "0x00000000000000000000000000000000000000a1", false).expect("mainnet pays and a game covers the newest state");
    assert_eq!(c.claim_after, wait, "the wait said before sending is the game's own, read from the chain");
}

#[test]
fn a_game_of_a_type_this_version_does_not_read_is_no_game_to_prove_against() {
    let s = sample_of("base-withdraw.json");
    let mut t = s.clone();
    if let In::Obj(m) = &mut t {
        for (k, v) in m.iter_mut() {
            if k == "l1" {
                if let In::Arr(calls) = v {
                    for c in calls.iter_mut() {
                        if let In::Obj(f) = c {
                            if f.iter().any(|(k, v)| k == "data" && v.as_str().is_some_and(|d| d.starts_with("0xbb8aa1fc"))) {
                                for (k, v) in f.iter_mut() {
                                    if k == "out" {
                                        let out = v.as_str().unwrap_or_default().to_string();
                                        *v = In::Str(format!("0x{}{}", "0".repeat(60), "2711") + &out[66..]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let p = Chain(t);
    let facts = wd::facts(&p, &BASE_WITHDRAW).unwrap();
    let index = u64::from_str_radix(text(&s, "l1_count").trim_start_matches("0x"), 16).expect("a count") - 1;
    assert_eq!(wd::game_at(&p, &facts, 8453, index).expect("the row reads"), None, "victim: one whose withdrawal would be proven against a game read in a shape it does not have");
    assert!(wd::game_at(&Chain(s), &facts, 8453, index).expect("the row reads").is_some(), "the same row with its own type reads");
}

struct Nodes {
    chain: Chain,
    bad: Vec<bool>,
}

impl Proves for Nodes {
    fn l1_call(&self, at: &str, data: &[u8]) -> Result<Vec<u8>, Said> {
        self.chain.l1_call(at, data)
    }

    fn l1_answer(&self, at: &str, data: &[u8]) -> Result<Option<Vec<u8>>, Said> {
        self.chain.l1_answer(at, data)
    }

    fn l1_now(&self) -> Result<u64, Said> {
        self.chain.l1_now()
    }

    fn l2_head(&self) -> Result<u64, Said> {
        self.chain.l2_head()
    }

    fn l2_header(&self, n: u64) -> Result<(Vec<(String, String)>, [u8; 32]), Said> {
        self.chain.l2_header(n)
    }

    fn l2_proof(&self, node: usize, addr: &str, slot: &[u8; 32], n: u64) -> Option<(String, Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), Said>)> {
        let bad = *self.bad.get(node)?;
        let (_, got) = self.chain.l2_proof(0, addr, slot, n)?;
        let got = got.map(|(mut account, storage)| {
            if bad {
                if let Some(b) = account.first_mut().and_then(|x| x.last_mut()) {
                    *b ^= 0x01;
                }
            }
            (account, storage)
        });
        Some((format!("node-{node}"), got))
    }

    fn l1_cost(&self, gas: u64) -> Result<u128, Said> {
        self.chain.l1_cost(gas)
    }

    fn l1_balance(&self, who: &str) -> Result<u128, Said> {
        self.chain.l1_balance(who)
    }

    fn l1_code(&self, who: &str) -> Result<bool, Said> {
        self.chain.l1_code(who)
    }

    fn l1_limit(&self, from: &str, call: &zikaron_ethbridge::abi::Call) -> Result<Result<u64, String>, Said> {
        self.chain.l1_limit(from, call)
    }
}

#[test]
fn a_node_whose_proof_does_not_check_is_passed_over_for_the_next_and_all_bad_names_each() {
    let s = sample();
    let input = hex(text(&s, "prove_input"));
    let w = wd::tuple_of(&input[4..]).expect("the proof's withdrawal reads");
    let start = s.member("withdrawal").expect("the withdrawal");
    let sent = Sent { hash: w.hash(), block: num(start, "block"), time: num(start, "time") };
    let p = Nodes { chain: Chain(s.clone()), bad: vec![true, false] };
    let facts = wd::facts(&p, &OP_WITHDRAW).expect("the portal's facts read");
    let picked = wd::pick(&p, &OP_WITHDRAW, &facts, Some(&sent), true).expect("the second node's proof is taken").expect("a game covers it");
    let call = wd::prove_call(&OP_WITHDRAW, &w, picked.game.index, &picked.out, &picked.proof).expect("the call builds");
    assert_eq!(call.data, input, "victim: one whose first node answers a proof that does not check and who is stopped though the next node has a good one");
    let all_bad = Nodes { chain: Chain(s), bad: vec![true, true] };
    let e = wd::pick(&all_bad, &OP_WITHDRAW, &facts, Some(&sent), true).unwrap_err();
    assert_eq!(e.0, wd::E_FLOW_PROOF_BAD, "every node's proof fails the check");
    assert!(e.1.contains("node-0") && e.1.contains("node-1"), "the refusal names what each node said: {}", e.1);
}
