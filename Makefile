.PHONY: build test integration install

build:
	cargo build --release --locked
	mkdir -p dist
	cp target/release/fox dist/fox

test:
	cargo fmt --check
	cargo clippy --locked -- -D warnings

# Needs agent-browser 0.45.1, Chromium and Lightpanda 1.0.11 on PATH, and Go for the test site.
integration: build
	go build -o dist/fixture ./integration/fixture
	bash integration/fox.sh dist/fox dist/fixture
	bash integration/scripts.sh dist/fox dist/fixture
	bash integration/agents.sh dist/fox dist/fixture

# The command, and the skill that tells agents about it.
install: build
	install -Dm755 dist/fox $(HOME)/.local/bin/fox
	install -Dm644 skill/SKILL.md $(HOME)/.claude/skills/fox/SKILL.md
	install -Dm755 examples/papers.rhai $(HOME)/.claude/skills/fox/papers.rhai
