.PHONY: build test integration package install

# The release uses x86_64-unknown-linux-musl, a binary that runs on every distribution.
target ?= $(shell rustc -vV | sed -n 's/^host: //p')

build:
	cargo build --release --locked --target $(target)
	mkdir -p dist
	cp target/$(target)/release/fox dist/fox

# Needs shellcheck and cargo-deny too.
test:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked
	cargo deny --locked check
	shellcheck -x -P SCRIPTDIR install.sh package.sh integration/fox.sh integration/scripts.sh integration/agents.sh integration/engines.sh integration/live.sh

# Needs Chrome or Chromium, Firefox, the tools of tools.tsv on PATH, jq, and Go for the test site.
integration: build
	go build -o dist/fixture ./integration/fixture
	bash integration/fox.sh dist/fox dist/fixture
	bash integration/scripts.sh dist/fox dist/fixture
	bash integration/agents.sh dist/fox dist/fixture
	bash integration/engines.sh dist/fox dist/fixture
	bash integration/live.sh dist/fox dist/fixture

package: build
	bash package.sh

install:
	bash install.sh
