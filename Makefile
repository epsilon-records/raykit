# RayKit formatting and static analysis.
#
# `make check` is the single local command that matches the lint CI workflow.
# Install the tools once with:
#   rustup component add rustfmt clippy
#   cargo install cargo-deny --locked
#   pip install ruff==0.17.8
#   npm install
#   # shellcheck and actionlint from your package manager

.DEFAULT_GOAL := check

SHELL_SCRIPTS := $(shell git ls-files '*.sh')

.PHONY: check format lint test

check: format lint

format:
	cargo fmt --all -- --check
	ruff format --check .
	npx --no-install prettier --check "**/*.{html,css,js,json,ts}"

lint:
	cargo clippy --locked --all-targets --all-features -- -D warnings
	cargo deny check
	ruff check .
	@if [ -n "$(SHELL_SCRIPTS)" ]; then shellcheck $(SHELL_SCRIPTS); else echo "no shell scripts to check"; fi
	actionlint
	npx --no-install eslint .
	npx --no-install stylelint "**/*.css"
	npm run typecheck

test:
	python3 web/check_site.py
	python3 -m unittest test_obj
	npm test --workspaces
	cargo test --locked --all-targets
