#![cfg(test)]

use soroban_sdk::{testutils::Address as _, token, Address, Env, String};

use crate::{
    contract::{Academy, AcademyClient},
    types::Level,
};

// --- test helpers -----------------------------------------------------------

fn deploy_token<'a>(env: &Env, admin: &Address) -> (Address, token::StellarAssetClient<'a>) {
    let contract_id = env.register_stellar_asset_contract_v2(admin.clone());
    (
        contract_id.address(),
        token::StellarAssetClient::new(env, &contract_id.address()),
    )
}

struct Ctx<'a> {
    env: Env,
    client: AcademyClient<'a>,
    admin: Address,
    learner_wallet: Address,
    token_addr: Address,
    token: token::StellarAssetClient<'a>,
}

fn setup<'a>() -> Ctx<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let (token_addr, token) = deploy_token(&env, &admin);

    let contract_id = env.register(Academy, (&admin, &token_addr));
    let client = AcademyClient::new(&env, &contract_id);

    let learner_wallet = Address::generate(&env);

    Ctx {
        env,
        client,
        admin,
        learner_wallet,
        token_addr,
        token,
    }
}

// --- enroll -----------------------------------------------------------------

#[test]
fn test_enroll_returns_id() {
    let ctx = setup();
    let name = String::from_str(&ctx.env, "Alice");
    let id = ctx.client.enroll(&ctx.learner_wallet, &name, &Level::Junior);
    assert_eq!(id, 1);
}

#[test]
fn test_enroll_sequential_ids() {
    let ctx = setup();
    let second_wallet = Address::generate(&ctx.env);

    let id1 = ctx
        .client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);
    let id2 = ctx
        .client
        .enroll(&second_wallet, &String::from_str(&ctx.env, "Bob"), &Level::Senior);

    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
}

// --- get_learner ------------------------------------------------------------

#[test]
fn test_get_learner_returns_correct_data() {
    let ctx = setup();
    let name = String::from_str(&ctx.env, "Alice");

    ctx.client.enroll(&ctx.learner_wallet, &name, &Level::Senior);

    let learner = ctx.client.get_learner(&1u64);
    assert_eq!(learner.id, 1);
    assert_eq!(learner.name, name);
    assert!(learner.enrolled);
    assert_eq!(learner.total_fees_paid, 0);
}

#[test]
fn test_get_learner_not_found() {
    let ctx = setup();
    let result = ctx.client.try_get_learner(&999u64);
    assert!(result.is_err());
}

// --- pay_fee ----------------------------------------------------------------

#[test]
fn test_pay_fee_updates_total() {
    let ctx = setup();
    let amount = 1_000_000i128;

    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    ctx.token.mint(&ctx.learner_wallet, &amount);

    let result = ctx.client.try_pay_fee(&1u64, &amount);
    assert!(result.is_ok());

    let learner = ctx.client.get_learner(&1u64);
    assert_eq!(learner.total_fees_paid, amount);
}

#[test]
fn test_pay_fee_rejects_zero_amount() {
    let ctx = setup();
    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    let result = ctx.client.try_pay_fee(&1u64, &0i128);
    assert!(result.is_err());
}

#[test]
fn test_pay_fee_rejects_negative_amount() {
    let ctx = setup();
    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    let result = ctx.client.try_pay_fee(&1u64, &-500i128);
    assert!(result.is_err());
}

// --- fee_history ------------------------------------------------------------

#[test]
fn test_fee_history_tracks_all_payments() {
    let ctx = setup();
    let amount1 = 500_000i128;
    let amount2 = 750_000i128;

    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    ctx.token.mint(&ctx.learner_wallet, &(amount1 + amount2));

    ctx.client.pay_fee(&1u64, &amount1);
    ctx.client.pay_fee(&1u64, &amount2);

    let history = ctx.client.fee_history(&1u64);
    assert_eq!(history.len(), 2);
    assert_eq!(history.get(0).unwrap().amount, amount1);
    assert_eq!(history.get(1).unwrap().amount, amount2);
}

#[test]
fn test_fee_history_empty_before_payment() {
    let ctx = setup();
    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    let history = ctx.client.fee_history(&1u64);
    assert_eq!(history.len(), 0);
}

#[test]
fn test_fee_history_not_found_for_unknown_learner() {
    let ctx = setup();
    let result = ctx.client.try_fee_history(&999u64);
    assert!(result.is_err());
}

// --- change_level -----------------------------------------------------------

#[test]
fn test_change_level_updates_learner() {
    let ctx = setup();
    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    let result = ctx.client.try_change_level(&1u64, &Level::Graduate);
    assert!(result.is_ok());

    let learner = ctx.client.get_learner(&1u64);
    assert!(matches!(learner.level, Level::Graduate));
}

#[test]
fn test_change_level_not_found() {
    let ctx = setup();
    let result = ctx.client.try_change_level(&999u64, &Level::Senior);
    assert!(result.is_err());
}

// --- expel ------------------------------------------------------------------

#[test]
fn test_expel_removes_learner() {
    let ctx = setup();
    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    let result = ctx.client.try_expel(&1u64);
    assert!(result.is_ok());

    // Learner should no longer be retrievable
    let get_result = ctx.client.try_get_learner(&1u64);
    assert!(get_result.is_err());
}

#[test]
fn test_expel_clears_fee_history() {
    let ctx = setup();
    ctx.client
        .enroll(&ctx.learner_wallet, &String::from_str(&ctx.env, "Alice"), &Level::Junior);

    ctx.token.mint(&ctx.learner_wallet, &500_000i128);
    ctx.client.pay_fee(&1u64, &500_000i128);

    ctx.client.expel(&1u64);

    // Fee history should also be gone (learner not found)
    let result = ctx.client.try_fee_history(&1u64);
    assert!(result.is_err());
}

#[test]
fn test_expel_not_found() {
    let ctx = setup();
    let result = ctx.client.try_expel(&999u64);
    assert!(result.is_err());
}
