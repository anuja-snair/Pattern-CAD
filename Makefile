# Pattern CAD developer commands (FND-020). Run `make help`.
# Toolchains are pinned in rust-toolchain.toml, .nvmrc, package.json and
# .python-version; `make bootstrap` checks them and installs frozen locks.

UV        ?= uv run
CARGO     ?= cargo
PNPM      ?= pnpm
PY        ?= python3

.DEFAULT_GOAL := help
.PHONY: help bootstrap doctor dev api-dev web-dev desktop-dev test rust-test py-test web-test \
        preflight lint fmt-check typecheck contracts boundaries openapi db-test golden \
        private-up private-down compose-check

help: ## List targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-14s %s\n", $$1, $$2}'

bootstrap: ## Check pinned toolchains and install frozen project-local dependencies
	$(PY) tools/bootstrap/bootstrap.py --install

doctor: ## Report environment without installing
	$(PY) tools/bootstrap/bootstrap.py

dev: ## Web + API for local development
	$(MAKE) -j2 api-dev web-dev

api-dev:
	PATTERN_API_AUTH_MODE=dev_header $(UV) uvicorn pattern_api.app:create_app --factory --port 8000 --reload

web-dev:
	$(PNPM) --filter @pattern-cad/web dev

desktop-dev: ## Tauri desktop shell with the web UI and local Rust core
	$(PNPM) --filter @pattern-cad/desktop dev

test: rust-test py-test web-test ## Fast unit/contract suite

rust-test:
	$(CARGO) test --workspace --locked

py-test:
	$(UV) pytest -q

web-test:
	$(PNPM) -r run test

db-test: ## Migration + two-tenant RLS tests (needs PATTERN_TEST_DATABASE_URL)
	PATTERN_REQUIRE_DB=1 $(UV) pytest -q tests/db

preflight: fmt-check lint typecheck boundaries contracts test ## CI-equivalent checks

fmt-check:
	$(CARGO) fmt --all --check
	$(UV) ruff format --check services tests tools

lint:
	$(CARGO) clippy --workspace --all-targets --locked -- -D warnings
	$(UV) ruff check services tests tools

typecheck:
	$(UV) mypy services/api/src
	$(PNPM) -r run typecheck

boundaries: ## Rust crate dependency boundaries
	$(PY) tools/conformance/check_crate_boundaries.py
	$(PY) -m unittest discover -s tools/conformance -p 'test_*.py'

contracts: ## JSON Schema, fixtures and OpenAPI drift
	$(UV) python tools/conformance/validate_contracts.py

openapi: ## Regenerate committed OpenAPI
	$(UV) python -m pattern_api.openapi_export contracts/openapi/openapi.json

golden: ## Complete Phase 1 golden + adversarial suite → golden-report.json (needs PATTERN_TEST_DATABASE_URL)
	$(UV) python tools/golden/run_golden.py

private-up: ## Private edition in evaluation mode (localhost, dev identity) — see deploy/README.md
	deploy/scripts/atelier.sh install --evaluation

private-down: ## Stop the private edition (keeps data)
	deploy/scripts/atelier.sh uninstall

compose-check: ## Validate the private-edition Compose file
	docker compose -f deploy/compose/docker-compose.yml --env-file deploy/compose/.env.example config --quiet
