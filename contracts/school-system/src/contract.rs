use soroban_sdk::{contract, contractimpl, token, Address, Env, String, Vec};

use crate::{
    errors::SchoolError,
    events,
    types::{Grade, PaymentEntry, Store, Student},
};

// --- TTL constants ----------------------------------------------------------

/// Approximate ledger closes per day at ~5 s per ledger.
const LEDGERS_PER_DAY: u32 = 17_280;

/// Bump instance / persistent entries if their remaining TTL falls below
/// this threshold (30 days).
const MIN_TTL: u32 = 30 * LEDGERS_PER_DAY;

/// Extend entries to this maximum TTL (1 year).
const MAX_TTL: u32 = 365 * LEDGERS_PER_DAY;

// --- storage helpers --------------------------------------------------------

/// Extend instance storage TTL on every invocation so Admin, Token, and
/// Counter never expire while the contract is in active use.
fn bump_instance(env: &Env) {
    env.storage().instance().extend_ttl(MIN_TTL, MAX_TTL);
}

fn get_admin(env: &Env) -> Address {
    env.storage()
        .instance()
        .get(&Store::Admin)
        .expect("contract not initialised")
}

fn get_token(env: &Env) -> Address {
    env.storage()
        .instance()
        .get(&Store::Token)
        .expect("contract not initialised")
}

/// Increment and return the next student ID.
fn next_id(env: &Env) -> u64 {
    let id: u64 = env
        .storage()
        .instance()
        .get(&Store::Counter)
        .unwrap_or(0u64)
        + 1;
    env.storage().instance().set(&Store::Counter, &id);
    id
}

fn load_student(env: &Env, id: u64) -> Result<Student, SchoolError> {
    let key = Store::Student(id);
    let student: Student = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(SchoolError::StudentMissing)?;

    // Bump TTL so a recently-accessed record never expires unexpectedly.
    env.storage().persistent().extend_ttl(&key, MIN_TTL, MAX_TTL);

    Ok(student)
}

fn save_student(env: &Env, student: &Student) {
    let key = Store::Student(student.id);
    env.storage().persistent().set(&key, student);
    env.storage().persistent().extend_ttl(&key, MIN_TTL, MAX_TTL);
}

fn load_payments(env: &Env, student_id: u64) -> Vec<PaymentEntry> {
    let key = Store::Payments(student_id);
    let entries: Vec<PaymentEntry> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env));

    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(&key, MIN_TTL, MAX_TTL);
    }

    entries
}

fn save_payments(env: &Env, student_id: u64, entries: &Vec<PaymentEntry>) {
    let key = Store::Payments(student_id);
    env.storage().persistent().set(&key, entries);
    env.storage().persistent().extend_ttl(&key, MIN_TTL, MAX_TTL);
}

// --- contract ---------------------------------------------------------------

#[contract]
pub struct SchoolSystem;

#[contractimpl]
impl SchoolSystem {
    /// Set up the school system with an admin address and accepted token.
    /// Called exactly once by the Soroban protocol at deploy time.
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        // Admin must sign the deployment transaction — prevents setting a
        // fake admin address that the real account never consented to.
        admin.require_auth();

        env.storage().instance().set(&Store::Admin, &admin);
        env.storage().instance().set(&Store::Token, &token);

        // Seed the instance TTL so Admin/Token/Counter survive from day one.
        env.storage().instance().extend_ttl(MIN_TTL, MAX_TTL);
    }

    /// Register a new student. The caller must be the student's own wallet.
    /// Returns the assigned student ID.
    pub fn register(env: Env, wallet: Address, name: String, grade: Grade) -> u64 {
        bump_instance(&env);
        wallet.require_auth();

        let id = next_id(&env);
        let student = Student {
            id,
            name,
            wallet,
            grade,
            total_paid: 0,
        };

        save_student(&env, &student);
        // No need to pre-create the payments list — load_payments returns an
        // empty Vec when no entry exists yet (unwrap_or).

        id
    }

    /// Retrieve a student's details by ID.
    pub fn get_student(env: Env, id: u64) -> Result<Student, SchoolError> {
        bump_instance(&env);
        load_student(&env, id)
    }

    /// Pay school fees. Tokens transfer from the student's wallet to admin.
    pub fn pay_fees(env: Env, student_id: u64, amount: i128) -> Result<(), SchoolError> {
        bump_instance(&env);

        if amount <= 0 {
            return Err(SchoolError::InvalidPayment);
        }

        let mut student = load_student(&env, student_id)?;
        student.wallet.require_auth();

        let token_client = token::TokenClient::new(&env, &get_token(&env));
        token_client.transfer(&student.wallet, &get_admin(&env), &amount);

        student.total_paid += amount;
        save_student(&env, &student);

        let entry = PaymentEntry {
            student_id,
            amount,
            timestamp: env.ledger().timestamp(),
        };
        let mut entries = load_payments(&env, student_id);
        entries.push_back(entry);
        save_payments(&env, student_id, &entries);

        events::payment_made(&env, student_id, student.wallet, amount);
        Ok(())
    }

    /// Return all payment records for a student.
    pub fn payment_records(env: Env, student_id: u64) -> Result<Vec<PaymentEntry>, SchoolError> {
        bump_instance(&env);
        load_student(&env, student_id)?;
        Ok(load_payments(&env, student_id))
    }

    /// Move a student to a different grade level. Admin only.
    pub fn promote(env: Env, student_id: u64, new_grade: Grade) -> Result<(), SchoolError> {
        bump_instance(&env);

        let admin = get_admin(&env);
        admin.require_auth();

        let mut student = load_student(&env, student_id)?;
        student.grade = new_grade;
        save_student(&env, &student);

        events::grade_promoted(&env, student_id, admin);
        Ok(())
    }

    /// Permanently remove a student and all their payment records. Admin only.
    pub fn dismiss(env: Env, student_id: u64) -> Result<(), SchoolError> {
        bump_instance(&env);

        let admin = get_admin(&env);
        admin.require_auth();

        load_student(&env, student_id)?;

        env.storage().persistent().remove(&Store::Student(student_id));
        env.storage().persistent().remove(&Store::Payments(student_id));

        events::student_dismissed(&env, student_id, admin);
        Ok(())
    }
}
