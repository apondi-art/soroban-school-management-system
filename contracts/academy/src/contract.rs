use soroban_sdk::{contract, contractimpl, token, Address, Env, String, Vec};

use crate::{
    errors::Error,
    events,
    types::{FeeRecord, Key, Learner, Level},
};

// --- storage helpers --------------------------------------------------------

fn read_admin(env: &Env) -> Address {
    env.storage().instance().get(&Key::Admin).unwrap()
}

fn read_token(env: &Env) -> Address {
    env.storage().instance().get(&Key::Token).unwrap()
}

/// Returns the next learner ID and bumps the counter
fn next_id(env: &Env) -> u64 {
    let id: u64 = env
        .storage()
        .instance()
        .get(&Key::Counter)
        .unwrap_or(0u64)
        + 1;
    env.storage().instance().set(&Key::Counter, &id);
    id
}

fn load_learner(env: &Env, id: u64) -> Result<Learner, Error> {
    env.storage()
        .persistent()
        .get(&Key::Learner(id))
        .ok_or(Error::NotFound)
}

fn save_learner(env: &Env, learner: &Learner) {
    env.storage()
        .persistent()
        .set(&Key::Learner(learner.id), learner);
}

fn load_fees(env: &Env, learner_id: u64) -> Vec<FeeRecord> {
    env.storage()
        .persistent()
        .get(&Key::Fees(learner_id))
        .unwrap_or(Vec::new(env))
}

fn save_fees(env: &Env, learner_id: u64, records: &Vec<FeeRecord>) {
    env.storage()
        .persistent()
        .set(&Key::Fees(learner_id), records);
}

// --- contract ---------------------------------------------------------------

#[contract]
pub struct Academy;

#[contractimpl]
impl Academy {
    /// Initialise the academy with an admin wallet and accepted token.
    /// Can only be called once.
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&Key::Admin) {
            panic!("academy already initialised");
        }
        env.storage().instance().set(&Key::Admin, &admin);
        env.storage().instance().set(&Key::Token, &token);
    }

    /// Enrol a new learner.  The caller must be the learner's own wallet.
    /// Returns the assigned learner ID.
    pub fn enroll(env: Env, wallet: Address, name: String, level: Level) -> u64 {
        wallet.require_auth();

        let id = next_id(&env);
        let learner = Learner {
            id,
            name,
            wallet,
            level,
            total_fees_paid: 0,
            enrolled: true,
        };

        save_learner(&env, &learner);
        // Pre-create an empty fee ledger so fee_history never fails for
        // a valid learner who has not paid yet.
        save_fees(&env, id, &Vec::new(&env));

        id
    }

    /// Retrieve a learner's details by ID.
    pub fn get_learner(env: Env, id: u64) -> Result<Learner, Error> {
        load_learner(&env, id)
    }

    /// Pay academy fees.  Tokens are transferred from the learner's wallet
    /// directly to the admin.
    pub fn pay_fee(env: Env, learner_id: u64, amount: i128) -> Result<(), Error> {
        if amount <= 0 {
            return Err(Error::BadAmount);
        }

        let mut learner = load_learner(&env, learner_id)?;
        learner.wallet.require_auth();

        let token_client = token::TokenClient::new(&env, &read_token(&env));
        token_client.transfer(&learner.wallet, &read_admin(&env), &amount);

        learner.total_fees_paid += amount;
        save_learner(&env, &learner);

        let record = FeeRecord {
            learner_id,
            amount,
            timestamp: env.ledger().timestamp(),
        };
        let mut records = load_fees(&env, learner_id);
        records.push_back(record);
        save_fees(&env, learner_id, &records);

        events::fee_paid(&env, learner_id, learner.wallet, amount);
        Ok(())
    }

    /// Return all fee payment records for a learner.
    pub fn fee_history(env: Env, learner_id: u64) -> Result<Vec<FeeRecord>, Error> {
        // Ensure the learner exists before returning anything
        load_learner(&env, learner_id)?;
        Ok(load_fees(&env, learner_id))
    }

    /// Move a learner to a different academic level.  Admin only.
    pub fn change_level(env: Env, learner_id: u64, new_level: Level) -> Result<(), Error> {
        let admin = read_admin(&env);
        admin.require_auth();

        let mut learner = load_learner(&env, learner_id)?;
        learner.level = new_level;
        save_learner(&env, &learner);

        events::level_changed(&env, learner_id, admin);
        Ok(())
    }

    /// Permanently remove a learner and their fee history.  Admin only.
    pub fn expel(env: Env, learner_id: u64) -> Result<(), Error> {
        let admin = read_admin(&env);
        admin.require_auth();

        // Guard: learner must exist
        load_learner(&env, learner_id)?;

        env.storage().persistent().remove(&Key::Learner(learner_id));
        env.storage().persistent().remove(&Key::Fees(learner_id));

        events::learner_expelled(&env, learner_id, admin);
        Ok(())
    }
}
