//! Bounded server-side production reporting. No database or HTTP dependencies.
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::{Value as V, json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::time::Instant;

mod files;
mod filter;
mod layout;
mod pdf;
mod tables;
pub use files::render;
pub use filter::{Criteria, Machine, matching_ids};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Format {
    Excel,
    CSV,
    PDF,
}

pub struct Artifact {
    pub name: String,
    pub worker: Option<String>,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

pub const MAX_OUTPUT: usize = 64 * 1024 * 1024;
fn check(deadline: Instant) -> io::Result<()> {
    if Instant::now() >= deadline {
        return Err(io::Error::other("report deadline exceeded"));
    }
    Ok(())
}
fn rows<'a>(v: &'a V, k: &str) -> &'a [V] {
    v[k].as_array().map(Vec::as_slice).unwrap_or_default()
}
fn s<'a>(v: &'a V, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("").trim()
}
fn operator(v: &V) -> bool {
    matches!(s(v, "role"), "aparatchi" | "rezka_master" | "worker")
}
fn display(v: &V) -> String {
    match v {
        V::Null => String::new(),
        V::String(x) => x.clone(),
        _ => v.to_string(),
    }
}

#[cfg(test)]
mod tests;
