use soroban_sdk::{contract, contractimpl, token, Address, Env, String, Vec};

use crate::{
    errors::SchoolError,
    events,
    types::{Grade, PaymentEntry, Store, Student},
};

// --- storage helpers --------------------------------------------------------

fn get_admin(env: &Env) -> Address {
    env.storage().instance().get(&Store::Admin).unwrap()
}

fn get_token(env: &Env) -> Address {
    env.storage().instance().get(&Store::Token).unwrap()
}

/// Increment and return the next student ID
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
    env.storage()
        .persistent()
        .get(&Store::Student(id))
        .ok_or(SchoolError::StudentMissing)
}

fn save_student(env: &Env, student: &Student) {
    env.storage()
        .persistent()
        .set(&Store::Student(student.id), student);
}

fn load_payments(env: &Env, student_id: u64) -> Vec<PaymentEntry> {
    env.storage()
        .persistent()
        .get(&Store::Payments(student_id))
        .unwrap_or(Vec::new(env))
}

fn save_payments(env: &Env, student_id: u64, entries: &Vec<PaymentEntry>) {
    env.storage()
        .persistent()
        .set(&Store::Payments(student_id), entries);
}

// --- contract ---------------------------------------------------------------

#[contract]
pub struct SchoolSystem;

#[contractimpl]
impl SchoolSystem {
    /// Set up the school system with an admin address and accepted token.
    /// Can only be called once at deployment time.
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&Store::Admin) {
            panic!("school system already set up");
        }
        env.storage().instance().set(&Store::Admin, &admin);
        env.storage().instance().set(&Store::Token, &token);
    }

    /// Register a new student. The caller must be the student's own wallet.
    /// Returns the assigned student ID.
    pub fn register(env: Env, wallet: Address, name: String, grade: Grade) -> u64 {
        wallet.require_auth();

        let id = next_id(&env);
        let student = Student {
            id,
            name,
            wallet,
            grade,
            total_paid: 0,
            active: true,
        };

        save_student(&env, &student);
        // Pre-create an empty payment list so payment_records always works
        // for a valid student who has not paid yet.
        save_payments(&env, id, &Vec::new(&env));

        id
    }

    /// Retrieve a student's details by ID.
    pub fn get_student(env: Env, id: u64) -> Result<Student, SchoolError> {
        load_student(&env, id)
    }

    /// Pay school fees. Tokens transfer from the student's wallet to admin.
    pub fn pay_fees(env: Env, student_id: u64, amount: i128) -> Result<(), SchoolError> {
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
        load_student(&env, student_id)?;
        Ok(load_payments(&env, student_id))
    }

    /// Move a student to a different grade level. Admin only.
    pub fn promote(env: Env, student_id: u64, new_grade: Grade) -> Result<(), SchoolError> {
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
        let admin = get_admin(&env);
        admin.require_auth();

        load_student(&env, student_id)?;

        env.storage().persistent().remove(&Store::Student(student_id));
        env.storage().persistent().remove(&Store::Payments(student_id));

        events::student_dismissed(&env, student_id, admin);
        Ok(())
    }
}
