use soroban_sdk::{contracttype, Address, String};

/// Academic grade level of a student
#[contracttype]
#[derive(Clone)]
pub enum Grade {
    Primary,
    Secondary,
    University,
}

/// Represents a registered student in the school system
#[contracttype]
#[derive(Clone)]
pub struct Student {
    pub id: u64,
    pub name: String,
    pub wallet: Address,
    pub grade: Grade,
    pub total_paid: i128,
    pub active: bool,
}

/// A single tuition payment entry
#[contracttype]
#[derive(Clone)]
pub struct PaymentEntry {
    pub student_id: u64,
    pub amount: i128,
    pub timestamp: u64,
}

/// Storage keys used throughout the contract
#[contracttype]
pub enum Store {
    Admin,
    Token,
    Counter,
    Student(u64),
    Payments(u64),
}
