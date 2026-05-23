use soroban_sdk::{symbol_short, Address, Env};

pub fn fee_paid(env: &Env, learner_id: u64, wallet: Address, amount: i128) {
    let topics = (symbol_short!("fee_paid"), wallet);
    env.events().publish(topics, (learner_id, amount));
}

pub fn level_changed(env: &Env, learner_id: u64, admin: Address) {
    let topics = (symbol_short!("lvl_chng"), learner_id);
    env.events().publish(topics, admin);
}

pub fn learner_expelled(env: &Env, learner_id: u64, admin: Address) {
    let topics = (symbol_short!("expelled"), learner_id);
    env.events().publish(topics, admin);
}
