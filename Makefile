.DEFAULT_GOAL := demo
.PHONY: build demo check timeline release
build:
	cargo build --offline --locked
demo: build
	target/debug/on-the-pond --dir examples/pond check
	cargo run --offline --locked --example preview
	@echo "Open file://$(CURDIR)/target/pond.html"
check: build
	cargo fmt --all --check
	cargo clippy --offline --locked --all-targets -- -D warnings
	cargo test --offline --locked
	target/debug/on-the-pond --dir examples/pond check
timeline: build
	bash scripts/timeline.sh
release:
	cargo build --offline --locked --release
