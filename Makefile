.PHONY: help fmt fmt-check clippy lint test check ci install-hooks

help:
	@echo "Targets:"
	@echo "  make fmt           Format code"
	@echo "  make fmt-check     Check formatting (CI)"
	@echo "  make clippy        Run clippy (CI)"
	@echo "  make test          Run tests (CI)"
	@echo "  make check         Run all CI checks"
	@echo "  make install-hooks Install git pre-commit hook"

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

lint: clippy

test:
	cargo test --workspace --all-targets

check: fmt-check clippy test

ci: check

install-hooks:
	git config core.hooksPath .githooks
	@echo "Git hooks path set to .githooks"
