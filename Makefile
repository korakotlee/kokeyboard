.PHONY: build test run qa

build:
	cargo build

test:
	cargo test

run:
	cargo run --

qa:
	cargo run -q -- --version
