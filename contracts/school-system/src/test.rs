#![cfg(test)]

use soroban_sdk::{testutils::Address as _, token, Address, Env, String};

use crate::{
    contract::{SchoolSystem, SchoolSystemClient},
    types::Grade,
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
    client: SchoolSystemClient<'a>,
    student_wallet: Address,
    token: token::StellarAssetClient<'a>,
}

fn setup<'a>() -> Ctx<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let (token_addr, token) = deploy_token(&env, &admin);

    let contract_id = env.register(SchoolSystem, (&admin, &token_addr));
    let client = SchoolSystemClient::new(&env, &contract_id);

    let student_wallet = Address::generate(&env);

    Ctx {
        env,
        client,
        student_wallet,
        token,
    }
}

// --- register ---------------------------------------------------------------

#[test]
fn test_register_returns_id() {
    let ctx = setup();
    let name = String::from_str(&ctx.env, "Alice");
    let id = ctx.client.register(&ctx.student_wallet, &name, &Grade::Primary);
    assert_eq!(id, 1);
}

#[test]
fn test_register_sequential_ids() {
    let ctx = setup();
    let second_wallet = Address::generate(&ctx.env);

    let id1 = ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );
    let id2 = ctx.client.register(
        &second_wallet,
        &String::from_str(&ctx.env, "Bob"),
        &Grade::Secondary,
    );

    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
}

// --- get_student ------------------------------------------------------------

#[test]
fn test_get_student_returns_correct_data() {
    let ctx = setup();
    let name = String::from_str(&ctx.env, "Alice");

    ctx.client.register(&ctx.student_wallet, &name, &Grade::Secondary);

    let student = ctx.client.get_student(&1u64);
    assert_eq!(student.id, 1);
    assert_eq!(student.name, name);
    assert!(student.active);
    assert_eq!(student.total_paid, 0);
}

#[test]
fn test_get_student_not_found() {
    let ctx = setup();
    let result = ctx.client.try_get_student(&999u64);
    assert!(result.is_err());
}

// --- pay_fees ---------------------------------------------------------------

#[test]
fn test_pay_fees_updates_total() {
    let ctx = setup();
    let amount = 1_000_000i128;

    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    ctx.token.mint(&ctx.student_wallet, &amount);

    let result = ctx.client.try_pay_fees(&1u64, &amount);
    assert!(result.is_ok());

    let student = ctx.client.get_student(&1u64);
    assert_eq!(student.total_paid, amount);
}

#[test]
fn test_pay_fees_rejects_zero_amount() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    let result = ctx.client.try_pay_fees(&1u64, &0i128);
    assert!(result.is_err());
}

#[test]
fn test_pay_fees_rejects_negative_amount() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    let result = ctx.client.try_pay_fees(&1u64, &-500i128);
    assert!(result.is_err());
}

// --- payment_records --------------------------------------------------------

#[test]
fn test_payment_records_tracks_all_payments() {
    let ctx = setup();
    let amount1 = 500_000i128;
    let amount2 = 750_000i128;

    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    ctx.token.mint(&ctx.student_wallet, &(amount1 + amount2));

    ctx.client.pay_fees(&1u64, &amount1);
    ctx.client.pay_fees(&1u64, &amount2);

    let records = ctx.client.payment_records(&1u64);
    assert_eq!(records.len(), 2);
    assert_eq!(records.get(0).unwrap().amount, amount1);
    assert_eq!(records.get(1).unwrap().amount, amount2);
}

#[test]
fn test_payment_records_empty_before_payment() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    let records = ctx.client.payment_records(&1u64);
    assert_eq!(records.len(), 0);
}

#[test]
fn test_payment_records_not_found_for_unknown_student() {
    let ctx = setup();
    let result = ctx.client.try_payment_records(&999u64);
    assert!(result.is_err());
}

// --- promote ----------------------------------------------------------------

#[test]
fn test_promote_updates_student_grade() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    let result = ctx.client.try_promote(&1u64, &Grade::University);
    assert!(result.is_ok());

    let student = ctx.client.get_student(&1u64);
    assert!(matches!(student.grade, Grade::University));
}

#[test]
fn test_promote_student_not_found() {
    let ctx = setup();
    let result = ctx.client.try_promote(&999u64, &Grade::Secondary);
    assert!(result.is_err());
}

// --- dismiss ----------------------------------------------------------------

#[test]
fn test_dismiss_removes_student() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    let result = ctx.client.try_dismiss(&1u64);
    assert!(result.is_ok());

    let get_result = ctx.client.try_get_student(&1u64);
    assert!(get_result.is_err());
}

#[test]
fn test_dismiss_clears_payment_records() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    ctx.token.mint(&ctx.student_wallet, &500_000i128);
    ctx.client.pay_fees(&1u64, &500_000i128);

    ctx.client.dismiss(&1u64);

    let result = ctx.client.try_payment_records(&1u64);
    assert!(result.is_err());
}

#[test]
fn test_dismiss_student_not_found() {
    let ctx = setup();
    let result = ctx.client.try_dismiss(&999u64);
    assert!(result.is_err());
}

// --- edge cases -------------------------------------------------------------

#[test]
fn test_pay_fees_for_unknown_student() {
    let ctx = setup();
    // Paying for a student ID that was never registered must fail
    let result = ctx.client.try_pay_fees(&42u64, &500_000i128);
    assert!(result.is_err());
}

#[test]
fn test_total_paid_accumulates_correctly() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Bob"),
        &Grade::Secondary,
    );

    let p1 = 200_000i128;
    let p2 = 300_000i128;
    let p3 = 100_000i128;
    ctx.token.mint(&ctx.student_wallet, &(p1 + p2 + p3));

    ctx.client.pay_fees(&1u64, &p1);
    ctx.client.pay_fees(&1u64, &p2);
    ctx.client.pay_fees(&1u64, &p3);

    let student = ctx.client.get_student(&1u64);
    assert_eq!(student.total_paid, p1 + p2 + p3);
}

#[test]
fn test_register_all_grade_levels() {
    let ctx = setup();
    let w2 = Address::generate(&ctx.env);
    let w3 = Address::generate(&ctx.env);

    let id1 = ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );
    let id2 = ctx.client.register(
        &w2,
        &String::from_str(&ctx.env, "Bob"),
        &Grade::Secondary,
    );
    let id3 = ctx.client.register(
        &w3,
        &String::from_str(&ctx.env, "Carol"),
        &Grade::University,
    );

    assert!(matches!(ctx.client.get_student(&id1).grade, Grade::Primary));
    assert!(matches!(ctx.client.get_student(&id2).grade, Grade::Secondary));
    assert!(matches!(ctx.client.get_student(&id3).grade, Grade::University));
}

#[test]
fn test_promote_through_all_grades() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    ctx.client.promote(&1u64, &Grade::Secondary);
    assert!(matches!(ctx.client.get_student(&1u64).grade, Grade::Secondary));

    ctx.client.promote(&1u64, &Grade::University);
    assert!(matches!(ctx.client.get_student(&1u64).grade, Grade::University));
}

#[test]
fn test_dismissed_student_cannot_pay_fees() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    ctx.token.mint(&ctx.student_wallet, &1_000_000i128);
    ctx.client.dismiss(&1u64);

    // Paying fees after dismissal must fail because student no longer exists
    let result = ctx.client.try_pay_fees(&1u64, &500_000i128);
    assert!(result.is_err());
}

#[test]
fn test_dismissed_student_cannot_be_promoted() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    ctx.client.dismiss(&1u64);

    let result = ctx.client.try_promote(&1u64, &Grade::Secondary);
    assert!(result.is_err());
}

#[test]
fn test_payment_record_order_preserved() {
    let ctx = setup();
    ctx.client.register(
        &ctx.student_wallet,
        &String::from_str(&ctx.env, "Alice"),
        &Grade::Primary,
    );

    let amounts = [100_000i128, 200_000i128, 50_000i128, 400_000i128];
    let total: i128 = amounts.iter().sum();
    ctx.token.mint(&ctx.student_wallet, &total);

    for &a in &amounts {
        ctx.client.pay_fees(&1u64, &a);
    }

    let records = ctx.client.payment_records(&1u64);
    assert_eq!(records.len(), 4);
    for (i, &expected) in amounts.iter().enumerate() {
        assert_eq!(records.get(i as u32).unwrap().amount, expected);
    }
}
