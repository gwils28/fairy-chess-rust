.PHONY: check test lint wasm web-test web-build perft dev

check: lint test wasm web-test web-build

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

perft:
	cargo test --release -p fairy-engine --test perft -- --ignored

wasm:
	cd web && npm run wasm

web-test:
	cd web && npm run check && npm test

web-build:
	cd web && npm run build

dev: wasm
	cd web && npm run dev
