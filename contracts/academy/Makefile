-include .env

WASM := ../../target/wasm32-unknown-unknown/release/academy.wasm

.PHONY: build test fmt clean upload deploy

build:
	stellar contract build

test:
	cargo test

fmt:
	cargo fmt --all

clean:
	cargo clean

upload: build
	stellar contract upload \
		--network $(TESTNET) \
		--source $(SOURCE_TESTNET) \
		--wasm $(WASM) \
		| tee wasm_hash.txt

deploy:
	stellar contract deploy \
		--network $(TESTNET) \
		--source $(SOURCE_TESTNET) \
		--wasm-hash $$(cat wasm_hash.txt) \
		-- \
		--admin $(ADMIN) \
		--token $(TOKEN) \
		| tee contract_id.txt
