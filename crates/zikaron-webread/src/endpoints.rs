use zikaron::json::{canon_bytes, Value};

#[derive(Clone, Debug)]
pub struct Reading {
    pub fragment: Value,
    pub sources: Vec<String>,
    pub single_source: bool,
    pub single_source_chains: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct Disagreement {
    pub sources: Vec<String>,
    pub fragments: Vec<Vec<u8>>,
}

pub fn agree_over(runs: Vec<(String, Value)>, thin: Vec<u64>) -> Result<Reading, Disagreement> {
    let places: Vec<Vec<String>> = runs.iter().map(|(n, _)| vec![n.clone()]).collect();
    agree_among(runs, &places, thin)
}

pub fn agree_among(runs: Vec<(String, Value)>, places: &[Vec<String>], thin: Vec<u64>) -> Result<Reading, Disagreement> {
    let sources: Vec<String> = runs.iter().map(|(n, _)| n.clone()).collect();
    let bytes: Vec<Vec<u8>> = runs.iter().map(|(_, v)| canon_bytes(v)).collect();
    let all_same = bytes.windows(2).all(|w| w[0] == w[1]);
    let kept: Vec<usize> = if all_same {
        (0..runs.len()).collect()
    } else {
        match two_alike(&bytes, places) {
            Some(k) => k,
            None => return Err(Disagreement { sources, fragments: bytes }),
        }
    };
    let fragment = kept.first().and_then(|i| runs.get(*i)).map(|(_, v)| v.clone()).unwrap_or(Value::Null);
    let sources: Vec<String> = kept.iter().filter_map(|i| sources.get(*i).cloned()).collect();
    let mut thin = thin;
    thin.sort_unstable();
    thin.dedup();
    Ok(Reading { fragment, sources, single_source: !thin.is_empty(), single_source_chains: thin })
}

pub fn two_alike(bytes: &[Vec<u8>], places: &[Vec<String>]) -> Option<Vec<usize>> {
    let mut groups: Vec<(&[u8], Vec<usize>)> = Vec::new();
    for (i, b) in bytes.iter().enumerate() {
        match groups.iter_mut().find(|(g, _)| *g == b.as_slice()) {
            Some((_, at)) => at.push(i),
            None => groups.push((b.as_slice(), vec![i])),
        }
    }
    let two: Vec<Vec<usize>> = groups
        .into_iter()
        .map(|(_, at)| at)
        .filter(|at| distinct_places(at.iter().flat_map(|i| places.get(*i).into_iter().flatten()).map(String::as_str)) >= 2)
        .collect();
    match two.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

pub fn left_out(names: &[String], reading: &Reading) -> Vec<String> {
    names.iter().filter(|n| !reading.sources.contains(n)).cloned().collect()
}

pub fn project(answer: &Value, facts: &[&str]) -> Value {
    match answer {
        Value::Obj(m) => Value::Obj(
            facts
                .iter()
                .filter_map(|f| m.iter().find(|(k, _)| k == f).map(|(k, v)| (k.clone(), v.clone())))
                .collect(),
        ),
        other => other.clone(),
    }
}

pub fn agree(runs: Vec<(String, Value)>) -> Result<Reading, Disagreement> {
    let thin = if distinct_places(runs.iter().map(|(n, _)| n.as_str())) < 2 { vec![0] } else { Vec::new() };
    agree_over(runs, thin)
}

pub fn place_of(url: &str) -> String {
    crate::address::place_key(url)
}

pub fn places_of<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    names.into_iter().map(place_of).collect()
}

pub fn distinct_places<'a>(names: impl IntoIterator<Item = &'a str>) -> usize {
    let mut keys = places_of(names);
    keys.sort();
    keys.dedup();
    keys.len()
}

pub const GRACE_LEAST: std::time::Duration = std::time::Duration::from_secs(3);

pub const REST_FIRST: std::time::Duration = std::time::Duration::from_secs(2);

pub const REST_MOST: std::time::Duration = std::time::Duration::from_secs(30);

pub fn limits_rest(count: usize, since: std::time::Duration, pauses: &[std::time::Duration]) -> bool {
    count > pauses.len() && since >= pauses.iter().sum::<std::time::Duration>()
}
