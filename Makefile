.PHONY: governance fmt clippy test build check injector doctor

governance:
	@bash scripts/check-governance.sh

fmt:
	@cargo fmt --all

clippy:
	@cargo clippy --all-targets --all-features -- -D warnings

test:
	@cargo test --all

build:
	@cargo build --workspace

check: fmt clippy test

injector:
	@bash scripts/build-injector.sh

doctor:
	@cargo run -p cps-launcher -- doctor