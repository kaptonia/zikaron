#![forbid(unsafe_code)]

pub const A4: &str = "A4";

pub fn seam() {
    zikaron::trace::mark(A4);
}

pub mod action;
pub mod address;
pub mod deploy;
pub mod endpoints;
pub mod judge;
mod logs;
mod machine;
pub mod node;
pub mod nonce;
mod page;
pub mod patience;
pub mod proof;
pub mod reader;
pub mod rlp;
pub mod rpc;
pub mod said;
pub mod scan;
pub mod send;
pub mod sending;
pub mod settled;
pub mod trie;
pub mod trouble;
pub mod tx;
pub mod wire;

pub use judge::FactTables;
pub use logs::LogsSaid;
pub use machine::{Came, Machine, Request, To, Turn, MAX_ANSWER};
pub use node::{How, Reading};
pub use page::{Asked, Keep, Said, Table};
pub use reader::{Action, Outcome, Question, Reader, Served, Silence, Told};
