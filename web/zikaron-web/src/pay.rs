use zikaron::cryptox;
use zikaron_webread::rlp;
use zikaron_webread::send::Unsigned;

fn selector(signature: &str) -> [u8; 4] {
    let h = cryptox::keccak256(signature.as_bytes());
    [h[0], h[1], h[2], h[3]]
}

fn number(n: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&n.to_be_bytes());
    w
}

pub fn registry_calldata(hashes: &[[u8; 32]]) -> Vec<u8> {
    if let [one] = hashes {
        return [&selector("anchor(bytes32)")[..], one].concat();
    }
    let mut out = selector("anchorMany(bytes32[])").to_vec();
    out.extend_from_slice(&number(32));
    out.extend_from_slice(&number(hashes.len() as u64));
    hashes.iter().for_each(|h| out.extend_from_slice(h));
    out
}

pub fn carried_calldata(entry: &[u8]) -> Vec<u8> {
    let mut out = registry_calldata(&[cryptox::sha256(entry)]);
    out.extend_from_slice(entry);
    out
}

pub fn signed(tx: &Unsigned, key: &[u8; 32]) -> Option<(Vec<u8>, [u8; 32])> {
    let payload = tx.payload();
    let (r, s, v) = cryptox::sign_digest(key, &cryptox::keccak256(&payload))?;
    let y = v.checked_sub(27)?;
    let fields = rlp::decode_all(&payload[1..])?;
    let mut cells: Vec<Vec<u8>> = fields.list()?.iter().map(|i| i.bytes().map_or_else(|| rlp::list(&[]), rlp::bytes)).collect();
    cells.extend([rlp::scalar(&[y]), rlp::scalar(&r), rlp::scalar(&s)]);
    let mut raw = vec![2u8];
    raw.extend_from_slice(&rlp::list(&cells));
    let hash = cryptox::keccak256(&raw);
    Some((raw, hash))
}

const DECIMALS: u32 = 18;

fn digits(wei: u128, up: bool) -> String {
    if wei == 0 {
        return "0".to_string();
    }
    let first = (DECIMALS + 1).saturating_sub(wei.ilog10() + 1);
    let places = 4.max(first + 2).min(DECIMALS);
    let step = 10u128.pow(DECIMALS - places);
    let scaled = wei / step + u128::from(up && wei % step != 0);
    let scale = 10u128.pow(places);
    let mut frac = format!("{:0width$}", scaled % scale, width = places as usize);
    while frac.len() > 4 && frac.ends_with('0') {
        frac.pop();
    }
    format!("{}.{}", scaled / scale, frac)
}

pub fn at_most(wei: u128) -> String {
    format!("{} ETH", digits(wei, true))
}

pub fn at_least(wei: u128) -> String {
    format!("{} ETH", digits(wei, false))
}
