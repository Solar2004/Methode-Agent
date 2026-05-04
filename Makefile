.PHONY: lint lint-rust lint-frontend test test-rust test-frontend build build-rust build-frontend ci coverage clean

lint: lint-rust lint-frontend

lint-rust:
	cargo clippy --workspace --all-targets -- -D warnings
	cargo fmt --check

lint-frontend:
	cd frontend && npm run lint
	cd frontend && npx tsc --noEmit

test: test-rust test-frontend

test-rust:
	cargo test --workspace

test-frontend:
	cd frontend && npx vitest --run

build: build-rust build-frontend

build-rust:
	cargo build --release --workspace

build-frontend:
	cd frontend && npm run build

ci: lint test build

coverage:
	cargo tarpaulin --out html --engine llvm
	cd frontend && npx vitest --run --coverage

clean:
	cargo clean
	cd frontend && rm -rf .next out coverage

check:
	cargo check --workspace
	cd frontend && npx tsc --noEmit

dev:
	cargo run &
	cd frontend && npm run dev

release:
	cargo build --release --workspace
	cd frontend && npm run build
