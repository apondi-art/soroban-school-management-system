#![allow(deprecated)]

use soroban_sdk::{symbol_short, Address, Env};

/// Emitted when a student makes a tuition payment
pub fn payment_made(env: &Env, student_id: u64, wallet: Address, amount: i128) {
    let topics = (symbol_short!("paid"), wallet);
    env.events().publish(topics, (student_id, amount));
}

/// Emitted when admin promotes a student to a new grade
pub fn grade_promoted(env: &Env, student_id: u64, admin: Address) {
    let topics = (symbol_short!("promoted"), student_id);
    env.events().publish(topics, admin);
}

/// Emitted when admin dismisses a student from the system
pub fn student_dismissed(env: &Env, student_id: u64, admin: Address) {
    let topics = (symbol_short!("dismissed"), student_id);
    env.events().publish(topics, admin);
}
