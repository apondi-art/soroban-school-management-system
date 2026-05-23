# School Management System — Soroban Smart Contract

A school management smart contract built on the [Stellar](https://stellar.org) blockchain using the [Soroban](https://soroban.stellar.org) SDK. It handles student registration, fee payments, grade promotion, and removal — with all state stored on-chain and all sensitive operations protected by wallet authorization.

---

## Table of Contents

- [Overview](#overview)
- [Contract Functions](#contract-functions)
- [Project Structure](#project-structure)
- [Prerequisites](#prerequisites)
- [Getting Started](#getting-started)
- [Running Tests](#running-tests)
- [Deployment](#deployment)
- [Design Decisions](#design-decisions)
- [Error Reference](#error-reference)
- [Events Reference](#events-reference)

---

## Overview

The contract is initialized with an **admin** address and an accepted **token** address (any SEP-41 compatible token such as USDC). Once deployed:

- Any wallet can register itself as a student.
- Registered students can pay fees directly from their wallet to the admin.
- Only the admin can promote a student to a new grade or dismiss them.

All persistent ledger entries include TTL (Time-To-Live) extension on every read and write, ensuring student records and payment history never expire while the contract is in active use.

---

## Contract Functions

| Function | Who can call | Description |
|---|---|---|
| `__constructor(admin, token)` | Deployer (admin must sign) | Initialises the contract. Called once at deploy time. |
| `register(wallet, name, grade)` | Student (self) | Enrols a new student. Returns the assigned student ID. |
| `get_student(id)` | Anyone | Returns the student record for the given ID. |
| `pay_fees(student_id, amount)` | Student (self) | Transfers `amount` tokens from student wallet to admin. |
| `payment_records(student_id)` | Anyone | Returns the full payment history for a student. |
| `promote(student_id, new_grade)` | Admin only | Moves a student to a different grade level. |
| `dismiss(student_id)` | Admin only | Permanently removes a student and their payment records. |

### Grade Levels

```
Primary  →  Secondary  →  University
```

---

## Project Structure

```
soroban-sms/
├── Cargo.toml                        # Workspace config (soroban-sdk = "25")
├── Cargo.lock
├── README.md
└── contracts/
    └── school-system/
        ├── Cargo.toml                # Contract package
        ├── Makefile                  # Build, test, upload, deploy targets
        ├── .env.example              # Environment variable template
        └── src/
            ├── lib.rs                # Crate root, module declarations
            ├── contract.rs           # Contract implementation (SchoolSystem)
            ├── types.rs              # Data types: Student, PaymentEntry, Grade, Store
            ├── errors.rs             # SchoolError enum
            ├── events.rs             # On-chain event emitters
            └── test.rs               # 22 unit tests
```

---

## Prerequisites

| Tool | Version | Install |
|---|---|---|
| Rust | 1.95+ | `curl https://sh.rustup.rs -sSf \| sh` |
| Stellar CLI | 26.0.0+ | [Stellar CLI docs](https://developers.stellar.org/docs/tools/developer-tools/cli/install-stellar-cli) |
| wasm32 target | — | `rustup target add wasm32v1-none` |

Verify your setup:

```bash
rustc --version
stellar --version
```

---

## Getting Started

### 1. Clone and enter the project

```bash
git clone <your-repo-url>
cd soroban-sms
```

### 2. Configure a Stellar identity (testnet)

If you do not have a deployer key yet:

```bash
stellar keys generate deployer --network testnet
stellar keys fund deployer --network testnet
```

Check the address:

```bash
stellar keys address deployer
```

### 3. Set up environment variables

```bash
cp contracts/school-system/.env.example contracts/school-system/.env
```

Edit `.env` and fill in your values:

```env
TESTNET=testnet
SOURCE_TESTNET=deployer
ADMIN=G...               # Your admin Stellar address
TOKEN=C...               # SEP-41 token contract address (e.g. testnet USDC)
```

> **Tip:** You can find the testnet USDC contract address in the [Stellar testnet asset catalogue](https://developers.stellar.org/docs/tokens/stellar-asset-contract).

---

## Running Tests

```bash
cd soroban-sms
cargo test
```

Expected output:

```
running 22 tests
test test::test_dismiss_clears_payment_records ... ok
test test::test_dismiss_removes_student ... ok
test test::test_dismiss_student_not_found ... ok
test test::test_dismissed_student_cannot_be_promoted ... ok
test test::test_dismissed_student_cannot_pay_fees ... ok
test test::test_get_student_not_found ... ok
test test::test_get_student_returns_correct_data ... ok
test test::test_pay_fees_for_unknown_student ... ok
test test::test_pay_fees_rejects_negative_amount ... ok
test test::test_pay_fees_rejects_zero_amount ... ok
test test::test_pay_fees_updates_total ... ok
test test::test_payment_record_order_preserved ... ok
test test::test_payment_records_empty_before_payment ... ok
test test::test_payment_records_not_found_for_unknown_student ... ok
test test::test_payment_records_tracks_all_payments ... ok
test test::test_promote_student_not_found ... ok
test test::test_promote_through_all_grades ... ok
test test::test_promote_updates_student_grade ... ok
test test::test_register_all_grade_levels ... ok
test test::test_register_returns_id ... ok
test test::test_register_sequential_ids ... ok
test test::test_total_paid_accumulates_correctly ... ok

test result: ok. 22 passed; 0 failed; 0 ignored
```

### Other Makefile targets

```bash
cd contracts/school-system

make build    # Compile to WASM
make test     # Run unit tests
make fmt      # Format source code
make clean    # Remove build artifacts
```

---

## Deployment

Deployment is a two-step process: upload the WASM bytecode, then deploy a contract instance from that bytecode.

### Step 1 — Build

```bash
cd soroban-sms
stellar contract build
```

The optimised WASM is written to:
```
target/wasm32v1-none/release/school_system.wasm
```

### Step 2 — Upload WASM to testnet

```bash
cd contracts/school-system
make upload
```

This uploads the WASM and saves the hash to `wasm_hash.txt`.

### Step 3 — Deploy contract instance

```bash
make deploy
```

This deploys the contract using the saved WASM hash and writes the contract ID to `contract_id.txt`.

> The admin address must sign the transaction because the constructor calls `admin.require_auth()`.

### Verify deployment

```bash
stellar contract invoke \
  --id $(cat contracts/school-system/contract_id.txt) \
  --network testnet \
  --source deployer \
  -- \
  get_student --id 1
```

### Manual invocation examples

**Register a student:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source <STUDENT_KEY> \
  -- \
  register \
  --wallet <STUDENT_ADDRESS> \
  --name "Alice" \
  --grade Primary
```

**Pay fees:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source <STUDENT_KEY> \
  -- \
  pay_fees \
  --student_id 1 \
  --amount 1000000
```

**Promote a student (admin only):**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source <ADMIN_KEY> \
  -- \
  promote \
  --student_id 1 \
  --new_grade Secondary
```

**Dismiss a student (admin only):**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source <ADMIN_KEY> \
  -- \
  dismiss \
  --student_id 1
```

---

## Design Decisions

### Storage strategy

| Data | Storage type | Reason |
|---|---|---|
| Admin, Token, Counter | `instance` | Contract-wide config; lives as long as the contract |
| Student records | `persistent` | Per-student data; long-lived but scoped to an ID |
| Payment history | `persistent` | Per-student list; grows over time |

### TTL management

Soroban ledger entries expire if not actively extended. Every read and write in this contract calls `extend_ttl` with a **30-day minimum** and a **1-year maximum** (based on ~17,280 ledgers/day). The constructor seeds the instance TTL immediately so the contract is live from the first block.

### Authorization model

- `register` — the student wallet must sign (prevents registering on behalf of someone else).
- `pay_fees` — the student wallet must sign (prevents others spending their tokens).
- `promote` / `dismiss` — the admin must sign (set immutably at construction time).
- `__constructor` — the admin must sign (prevents setting a fake admin address at deploy time).

### Payment history

All payments are appended to a `Vec<PaymentEntry>` keyed by student ID. The list is loaded and rewritten on each payment. This is simple and works well for a school context where payment frequency is low. For high-frequency use cases, storing each entry under its own key (e.g. `Payments(student_id, index)`) would reduce per-call storage costs.

### Hard delete on dismiss

Dismissed students are fully removed from storage (both the student record and payment history) to avoid orphaned ledger entries and unnecessary ledger rent costs.

---

## Error Reference

| Error | Code | Meaning |
|---|---|---|
| `InvalidPayment` | 1 | Payment amount must be greater than zero |
| `StudentMissing` | 2 | No student found with the given ID |
| `AccessDenied` | 3 | Caller is not the required admin or student |

---

## Events Reference

| Event | Topics | Data | Emitted by |
|---|---|---|---|
| `paid` | `("paid", wallet)` | `(student_id, amount)` | `pay_fees` |
| `promoted` | `("promoted", student_id)` | `admin` | `promote` |
| `dismissed` | `("dismissed", student_id)` | `admin` | `dismiss` |
