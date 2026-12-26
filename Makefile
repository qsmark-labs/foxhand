.PHONY: build test integration

build:
	cargo build --release --locked
	mkdir -p dist
	cp target/release/fox dist/fox

test:
	cargo fmt --check
	cargo clippy --locked -- -D warnings

# Needs agent-browser 0.45.1 and Chromium on PATH, and Go for the test site.
integration: build
	go build -o dist/fixture ./integration/fixture
	bash integration/fox.sh dist/fox dist/fixture
