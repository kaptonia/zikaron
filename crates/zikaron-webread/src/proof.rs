use crate::rpc::ProofGap;
use crate::wire::W;

pub const HEADER_FIELDS: [&str; 23] = [
    "parentHash",
    "sha3Uncles",
    "miner",
    "stateRoot",
    "transactionsRoot",
    "receiptsRoot",
    "logsBloom",
    "difficulty",
    "number",
    "gasLimit",
    "gasUsed",
    "timestamp",
    "extraData",
    "mixHash",
    "nonce",
    "baseFeePerGas",
    "withdrawalsRoot",
    "blobGasUsed",
    "excessBlobGas",
    "parentBeaconBlockRoot",
    "requestsHash",
    "blockAccessListHash",
    "slotNumber",
];

pub const HEADER_REQUIRED: usize = 15;

pub const HEADER_SCALARS: [&str; 9] = ["difficulty", "number", "gasLimit", "gasUsed", "timestamp", "baseFeePerGas", "blobGasUsed", "excessBlobGas", "slotNumber"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub number: u64,
    pub timestamp: u64,
    pub state_root: [u8; 32],
    pub parent: [u8; 32],
}

pub fn header_rlp(block: &W) -> Option<Vec<u8>> {
    let mut items = Vec::with_capacity(HEADER_FIELDS.len());
    for (i, name) in HEADER_FIELDS.iter().enumerate() {
        if block.member(name).is_none_or(|v| v.is_null()) {
            if i < HEADER_REQUIRED {
                return None;
            }
            break;
        }
        let item = if HEADER_SCALARS.contains(name) { crate::rlp::scalar(&crate::tx::qty(block, name)?) } else { crate::rlp::bytes(&crate::tx::data(block, name)?) };
        items.push(item);
    }
    Some(crate::rlp::list(&items))
}

pub fn header_of(block: &W, hash: &[u8; 32]) -> Result<Header, ProofGap> {
    let rlp = header_rlp(block).ok_or(ProofGap::HeaderUnbuilt)?;
    if zikaron::cryptox::keccak256(&rlp) != *hash {
        return Err(ProofGap::HeaderHash);
    }
    let h32 = |k: &str| crate::tx::data(block, k).and_then(|b| <[u8; 32]>::try_from(b).ok());
    match (crate::tx::qty_u64(block, "number"), crate::tx::qty_u64(block, "timestamp"), h32("stateRoot"), h32("parentHash")) {
        (Some(number), Some(timestamp), Some(state_root), Some(parent)) => Ok(Header { number, timestamp, state_root, parent }),
        _ => Err(ProofGap::HeaderUnbuilt),
    }
}

pub fn code_in(root: &[u8; 32], who: &[u8; 20], proof: &[Vec<u8>]) -> Result<bool, ProofGap> {
    let key = zikaron::cryptox::keccak256(who);
    match verify(root, &key, proof).map_err(|()| ProofGap::AccountProof)? {
        None => Ok(false),
        Some(account) => {
            let item = crate::rlp::decode_all(&account).ok_or(ProofGap::AccountProof)?;
            let code_hash = item.list().filter(|l| l.len() == 4).and_then(|l| l[3].bytes()).filter(|b| b.len() == 32).ok_or(ProofGap::AccountProof)?;
            Ok(code_hash != zikaron::cryptox::keccak256(&[]))
        }
    }
}

enum Next {
    Empty,
    Hash([u8; 32]),
    Inline(crate::rlp::Item),
}

fn next_of(child: &crate::rlp::Item) -> Result<Next, ()> {
    match child {
        crate::rlp::Item::Bytes(b) if b.is_empty() => Ok(Next::Empty),
        crate::rlp::Item::Bytes(b) => <[u8; 32]>::try_from(b.as_slice()).map(Next::Hash).map_err(|_| ()),
        crate::rlp::Item::List(_) => Ok(Next::Inline(child.clone())),
    }
}

pub fn verify(root: &[u8; 32], key: &[u8], proof: &[Vec<u8>]) -> Result<Option<Vec<u8>>, ()> {
    let nibbles: Vec<u8> = key.iter().flat_map(|b| [b >> 4, b & 0x0f]).collect();
    let mut at = 0usize;
    let mut next = Next::Hash(*root);
    let mut given = proof.iter();
    loop {
        let node = match next {
            Next::Empty => return Ok(None),
            Next::Hash(h) => {
                let raw = given.next().ok_or(())?;
                if zikaron::cryptox::keccak256(raw) != h {
                    return Err(());
                }
                crate::rlp::decode_all(raw).ok_or(())?
            }
            Next::Inline(item) => item,
        };
        let items = node.list().ok_or(())?;
        match items.len() {
            17 => {
                if at == nibbles.len() {
                    let v = items[16].bytes().ok_or(())?;
                    return Ok((!v.is_empty()).then(|| v.to_vec()));
                }
                next = next_of(&items[nibbles[at] as usize])?;
                at += 1;
            }
            2 => {
                let path = items[0].bytes().ok_or(())?;
                let Some(first) = path.first() else { return Err(()) };
                let flag = first >> 4;
                if flag > 3 {
                    return Err(());
                }
                let mut p: Vec<u8> = Vec::with_capacity(path.len() * 2);
                if flag & 1 == 1 {
                    p.push(first & 0x0f);
                }
                for b in &path[1..] {
                    p.push(b >> 4);
                    p.push(b & 0x0f);
                }
                let rest = &nibbles[at..];
                if flag & 2 == 2 {
                    return if rest == p.as_slice() { Ok(Some(items[1].bytes().ok_or(())?.to_vec())) } else { Ok(None) };
                }
                if !rest.starts_with(&p) {
                    return Ok(None);
                }
                at += p.len();
                next = next_of(&items[1])?;
                if matches!(next, Next::Empty) {
                    return Err(());
                }
            }
            _ => return Err(()),
        }
    }
}
