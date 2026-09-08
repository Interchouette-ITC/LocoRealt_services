# LocoRealt_services local gates

CLIPPY_FLAGS := -D warnings -D clippy::all -D clippy::pedantic -D clippy::nursery
CARGO ?= cargo +stable
OPENAPI_OUT ?= openapi/openapi.json
LOCOREALT_BIND ?= 127.0.0.1:8081
DATABASE_URL ?= postgres://locorealt:locorealt@127.0.0.1:5434/locorealt
COMPOSE ?= docker compose -f docker/compose.yml

.PHONY: help fmt format lint test run-api shop-angular admin-angular angular-ci db-up db-down db-wait db-migrate db-seed openapi openapi-check ci

.DEFAULT_GOAL := help

help:
	@echo "LocoRealt_services targets"
	@echo "  make fmt / format   cargo fmt --check / cargo fmt"
	@echo "  make lint           fmt check + clippy (workspace)"
	@echo "  make test           cargo test --workspace"
	@echo "  make run-api        Serenade listen on LOCOREALT_BIND ($(LOCOREALT_BIND))"
	@echo "  make shop-angular   ng serve public shop (port 4244)"
	@echo "  make admin-angular  ng serve admin back-office (port 4245)"
	@echo "  make angular-ci     format + lint + vitest + build (shop and admin)"
	@echo "  make db-up          start local Postgres (compose, host :5434)"
	@echo "  make db-down        stop local Postgres"
	@echo "  make db-migrate     apply SQLx migrations"
	@echo "  make db-seed        migrate + idempotent catalog/admin seed"
	@echo "  make openapi        validate openapi/openapi.json"
	@echo "  make openapi-check  ensure committed OpenAPI dump exists and validates"
	@echo "  make ci             lint + test + openapi-check"

fmt:
	$(CARGO) fmt --check

format:
	$(CARGO) fmt

lint: fmt
	$(CARGO) clippy --workspace --all-targets -- $(CLIPPY_FLAGS)

test:
	$(CARGO) test --workspace

run-api:
	LOCOREALT_BIND=$(LOCOREALT_BIND) DATABASE_URL=$(DATABASE_URL) $(CARGO) run -p locorealt-api --bin locorealt-api

db-up:
	$(COMPOSE) up -d

db-down:
	$(COMPOSE) down

db-wait:
	@echo "waiting for Postgres at $(DATABASE_URL)"
	@for i in 1 2 3 4 5 6 7 8 9 10; do \
		PGPASSWORD=locorealt psql "$(DATABASE_URL)" -c 'select 1' >/dev/null 2>&1 && exit 0; \
		sleep 1; \
	done; \
	echo "Postgres not ready"; exit 1

db-migrate: db-wait
	DATABASE_URL=$(DATABASE_URL) $(CARGO) run -p locorealt-persist --bin locorealt-migrate

db-seed: db-wait
	DATABASE_URL=$(DATABASE_URL) $(CARGO) run -p locorealt-persist --bin locorealt-seed

openapi:
	$(CARGO) run -p locorealt-api --bin locorealt-openapi

openapi-check: openapi
	@test -f "$(OPENAPI_OUT)" || (echo "missing $(OPENAPI_OUT)"; exit 1)

shop-angular:
	npm --prefix shops/angular start

admin-angular:
	npm --prefix admin/angular start

angular-ci:
	npm --prefix shops/angular ci --no-fund --no-audit
	npm --prefix shops/angular run format:check
	npm --prefix shops/angular run lint
	npm --prefix shops/angular test -- --watch=false
	npm --prefix shops/angular run build
	npm --prefix admin/angular ci --no-fund --no-audit
	npm --prefix admin/angular run format:check
	npm --prefix admin/angular run lint
	npm --prefix admin/angular test -- --watch=false
	npm --prefix admin/angular run build

ci: lint test openapi-check
