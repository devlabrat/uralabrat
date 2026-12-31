WASM_TARGET := wasm32-unknown-unknown
WASM_BINDGEN ?= wasm-bindgen

.PHONY: build serve dev check

build:
	cargo build --locked --release --target $(WASM_TARGET)
	$(WASM_BINDGEN) --target web --no-typescript --out-dir assets/wasm target/$(WASM_TARGET)/release/uralabrat.wasm

serve:
	python3 -m http.server 8000 --bind 127.0.0.1

dev:
	cargo fmt --all
	$(MAKE) check

check:
	cargo fmt --all -- --check
	cargo clippy --locked --target $(WASM_TARGET) -- -D warnings
	cargo test --locked
