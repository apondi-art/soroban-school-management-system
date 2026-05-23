use soroban_sdk::{contracttype, Address, String};

/// Academic level of a learner
#[contracttype]
#[derive(Clone)]
pub enum Level {
    Junior,
    Senior,
    Graduate,
}

/// Represents a registered learner in the academy
#[contracttype]
#[derive(Clone)]
pub struct Learner {
    pub id: u64,
    pub name: String,
    pub wallet: Address,
    pub level: Level,
    pub total_fees_paid: i128,
    pub enrolled: bool,
}

/// A single fee payment record
#[contracttype]
#[derive(Clone)]
pub struct FeeRecord {
    pub learner_id: u64,
    pub amount: i128,
    pub timestamp: u64,
}

/// Storage keys used throughout the contract
#[contracttype]
pub enum Key {
    Admin,
    Token,
    Counter,
    Learner(u64),
    Fees(u64),
}
