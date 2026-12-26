.PHONY: build test integration

build:
	cargo build --release --locked
	mkdir -p dist
	cp target/release/fox dist/fox

test:
	cargo fmt --check
	cargo clippy --locked -- -D warnings

# Needs agent-browser 0.45.1, Chromium, Lightpanda 1.0.11 and Obscura 0.2.9 on PATH, and Go for the test site.
integration: build
	go build -o dist/fixture ./integration/fixture
	bash integration/fox.sh dist/fox dist/fixture
	bash integration/papers.sh dist/fox dist/fixture
