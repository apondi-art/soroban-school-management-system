#![no_std]

mod contract;
mod errors;
mod events;
mod types;

#[cfg(test)]
mod test;

pub use contract::SchoolSystem;
