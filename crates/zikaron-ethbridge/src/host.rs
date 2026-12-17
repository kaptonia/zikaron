use crate::table::Flow;

use crate::abi::Call;

pub type Said = (String, String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log {
    pub address: String,
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
    pub index: u64,
    pub block_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub status: u64,
    pub block: u64,
    pub logs: Vec<Log>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub tx: String,
    pub data: Vec<u8>,
}

pub trait Reads {
    fn receipt(&self, tx: &str) -> Result<Option<Receipt>, Said>;
    fn value(&self, tx: &str) -> Result<Option<[u8; 32]>, Said>;
    fn logs(&self, at: &str, topics: Vec<Vec<String>>, index: usize, from: u64, to: u64) -> Result<Vec<Seen>, Said>;
}

pub trait Chains {
    type On: Reads;
    fn on(&self, chain: u64) -> Result<Self::On, String>;
}

pub trait Decimal {
    fn decimal(&self, word: &[u8; 32]) -> String;
}

pub trait Book {
    type X;
    fn flows(&self) -> Result<Vec<Flow<Self::X>>, Said>;
    fn begin(&self, f: Flow<Self::X>) -> Result<(), Said>;
    fn change(&self, id: &str, f: &mut dyn FnMut(&mut Flow<Self::X>)) -> Result<(), String>;
    fn done(&self, id: &str) -> Result<(), String>;
    fn found(&self, step: &str, tx: &str, f: Flow<Self::X>) -> Result<(), Said>;
}

pub trait Sender {
    type Sent;
    type Fail;
    fn send(&self, call: &Call, value: &str, note: &dyn Fn(&str) -> Result<(), String>) -> Result<Self::Sent, Self::Fail>;
    fn tx_of(&self, sent: &Self::Sent) -> String;
}
