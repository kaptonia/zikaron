#![forbid(unsafe_code)]

pub mod art;
pub mod elf;
pub mod hfs;
pub mod installcheck;
pub mod msidb;
pub mod notices;
pub mod own;
pub mod paths;
pub mod runtime;
pub mod sha256;
pub mod udif;
pub mod windows;

#[path = "../../app/src/zlibx.rs"]
mod zlibx;
