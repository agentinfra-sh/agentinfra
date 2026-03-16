.PHONY: setup test-all test-unit test-integration test-proptests lint fmt build build-release dev clean

setup:
	@echo "Setting up development environment..."
	rustup component add rustfmt clippy
	cargo install cargo-audit || true
	cargo install taplo-cli || true
	@if [ -d .git ]; then \
		cp scripts/pre-commit .git/hooks/pre-commit && \
		chmod +x .git/hooks/pre-commit && \
		echo "Pre-commit hook installed."; \
	fi
	@echo "✓ Setup complete. Run 'make test-all' to verify."

test-all: test-unit test-integration test-proptests
	@echo "✓ All tests passed."

test-unit:
	cargo test --workspace --lib --quiet

test-integration:
	cargo test --workspace --test '*' --quiet

test-proptests:
	cargo test --workspace --lib proptest --quiet

lint:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	@TOML_FILES=$$(find . -name '*.toml' -not -path './target/*' -not -path './fixtures/*'); \
	if [ -n "$$TOML_FILES" ] && command -v taplo >/dev/null 2>&1; then \
		taplo fmt --check $$TOML_FILES; \
	fi

fmt:
	cargo fmt --all
	@TOML_FILES=$$(find . -name '*.toml' -not -path './target/*' -not -path './fixtures/*'); \
	if [ -n "$$TOML_FILES" ] && command -v taplo >/dev/null 2>&1; then \
		taplo fmt $$TOML_FILES; \
	fi

build:
	cargo build --workspace

build-release:
	cargo build --workspace --release

dev:
	cargo watch -x 'test --workspace --lib' -x 'clippy --workspace'

clean:
	cargo clean
