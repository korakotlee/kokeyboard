.PHONY: build test run qa install uninstall

build:
	cargo build

test:
	cargo test
	sh -n scripts/install.sh scripts/uninstall.sh

run:
	cargo run --

qa:
	cargo run -q -- --version

install:
	./scripts/install.sh

uninstall:
	./scripts/uninstall.sh
