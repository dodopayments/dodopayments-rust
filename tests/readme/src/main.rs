//! The Rust samples of the README. CI compiles them, and nothing runs them.

#![allow(unused)]

use dodopayments::reqwest::header::HeaderMap;
use dodopayments::{Client, Result};

include!(concat!(env!("OUT_DIR"), "/samples.rs"));

fn main() {}
