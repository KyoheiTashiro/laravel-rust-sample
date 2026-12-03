ENV ?= .env
BIN := ./laravel-rust-sample
RUST_IMAGE := rust:1-trixie
CARGO_RUN := docker run --rm -v "$(CURDIR)":/app -w /app \
	-v laravel-rust-sample-test-registry:/usr/local/cargo/registry \
	-v laravel-rust-sample-test-build:/usr/local/cargo/build \
	-e CARGO_TARGET_DIR=/usr/local/cargo/build/target

.PHONY: init key build migrate seed up dev down clean logs app mysql redis test fmt lint

# First-time setup: .env, image, APP_KEY, then migrate, seed and start everything.
init: $(ENV) build key migrate seed up

$(ENV):
	cp .env.example $@

# Fills APP_KEY only when it is empty, so re-running init keeps existing sessions valid.
key:
	@grep -q '^APP_KEY=.' $(ENV) || { \
		key=$$(docker compose run --rm --no-deps -e APP_KEY= app $(BIN) key:generate --show) && \
		test -n "$$key" && \
		sed -i.bak "s|^APP_KEY=.*|APP_KEY=$$key|" $(ENV) && rm $(ENV).bak && \
		echo "APP_KEY generated"; }

build:
	docker compose build

migrate:
	docker compose run --rm app $(BIN) migrate --force

# Adds the demo account. The seeder skips it when it already exists.
seed:
	docker compose run --rm app $(BIN) db:seed --force

# Rebuilds the image, so this also applies code changes. Serves the built frontend assets.
up: build migrate
	docker compose --profile dev stop vite
	docker compose up -d --wait

# Starts the services as they are, plus the Vite dev server in the foreground: frontend edits
# hot-reload without a rebuild. No build or migration here, so run `make init` first and `make up`
# after Rust changes. Ctrl+C or closing the terminal stops Vite only.
dev:
	docker compose up -d --wait
	@trap 'docker compose --profile dev stop vite >/dev/null 2>&1' EXIT; \
		trap 'exit 0' HUP INT TERM; \
		docker compose --profile dev up vite

# --profile dev so the Vite container is removed too.
down:
	docker compose --profile dev down

# Also deletes the database and uploaded files.
clean:
	docker compose --profile dev down -v

logs:
	docker compose logs -f app worker

# The app image has no toolchain, so tests run in a throwaway Rust container on the compose network,
# where src/testing.rs finds MySQL. -j 1 because linking the test binaries in parallel runs out of
# memory. Filter by name with `make test ARGS=notes`.
test:
	docker compose up -d --wait mysql
	$(CARGO_RUN) --network laravel-rust-sample_default $(RUST_IMAGE) cargo test --locked -j 1 $(ARGS)

# The Rust image ships without rustfmt and clippy, so each run installs the component first.
fmt:
	$(CARGO_RUN) $(RUST_IMAGE) sh -c 'rustup component add rustfmt && cargo fmt'

# The same Rust checks as CI.
lint:
	$(CARGO_RUN) $(RUST_IMAGE) sh -c 'rustup component add rustfmt clippy && \
		cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings'

# Shells into the running containers.
app:
	docker compose exec app bash

mysql:
	docker compose exec mysql mysql -umemo -psecret --default-character-set=utf8mb4 memo

redis:
	docker compose exec redis redis-cli
