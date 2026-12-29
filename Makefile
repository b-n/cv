.PHONY: build publish

build:
	cargo run

publish: build
	@set -e; \
	tmp=$$(mktemp -d); \
	trap 'git worktree remove --force "$$tmp" >/dev/null 2>&1 || true; rm -rf "$$tmp"' EXIT; \
	git fetch origin gh-pages; \
	git worktree add --detach "$$tmp" origin/gh-pages; \
	find "$$tmp" -mindepth 1 -maxdepth 1 ! -name .git -exec rm -rf {} +; \
	cp -a build/. "$$tmp"/; \
	git -C "$$tmp" add -A; \
	if ! git -C "$$tmp" diff --cached --quiet; then \
		git -C "$$tmp" commit -m "updating..."; \
		git -C "$$tmp" push origin HEAD:gh-pages; \
	fi
