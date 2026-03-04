#![feature(never_type)]

mod utils;
mod logger;
mod client;
mod numerics;
mod irc;
mod actions;

use std::io;

#[tokio::main]
async fn main() -> io::Result<()> {
    Ok(())
}

