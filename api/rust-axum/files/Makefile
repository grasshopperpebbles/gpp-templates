.PHONY: build run dev test test-db test-docker clean lint docker-build docker-run setup fmt help

CARGO=cargo
IMAGE={{PLATFORM_SLUG}}:latest
# Toolchain image for running Rust without a local install (keep in step with the Dockerfile)
RUST_IMAGE=rust:1.95

# Build the application
build:
	$(CARGO) build --release --bin server

# Run the application on the host (GPP projects run it in Docker: see README)
run:
	$(CARGO) run --bin server

# Run with hot reload (requires cargo-watch: make setup)
dev:
	cargo watch -x 'run --bin server'

# Clippy (warnings are errors) + tests
test:
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) test

# Run the tests, including the Postgres ones, against a throwaway
# postgres:16-alpine container on TEST_DB_PORT (removed afterwards)
TEST_DB_CONTAINER={{PLATFORM_SLUG}}-test-db
TEST_DB_PORT=55432
test-db:
	docker run -d --rm --name $(TEST_DB_CONTAINER) -e POSTGRES_PASSWORD=postgres -p $(TEST_DB_PORT):5432 postgres:16-alpine
	@until docker exec $(TEST_DB_CONTAINER) pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1; do sleep 1; done
	$(CARGO) clippy --all-targets -- -D warnings
	TEST_DATABASE_URL=postgresql://postgres:postgres@localhost:$(TEST_DB_PORT)/postgres $(CARGO) test; \
	status=$$?; docker stop $(TEST_DB_CONTAINER) >/dev/null; exit $$status

# Run clippy + tests in a Rust container: no local Rust needed
test-docker:
	docker run --rm -v "$(CURDIR)":/src -w /src $(RUST_IMAGE) sh -c 'rustup component add clippy >/dev/null 2>&1; cargo clippy --all-targets -- -D warnings && cargo test'

# Lint
lint:
	$(CARGO) clippy --all-targets -- -D warnings

# Clean build files
clean:
	$(CARGO) clean

# Build the image on its own (in GPP projects the root docker-compose.yml builds it)
docker-build:
	docker build -t $(IMAGE) .

# Run the image on its own, without the database/Redis from the root compose
# (items are kept in memory unless .env points at a reachable Postgres)
docker-run:
	docker run --rm -p 8080:8080 $(if $(wildcard .env),--env-file .env) $(IMAGE)

# Development setup
setup:
	@echo "Installing development tools..."
	cargo install cargo-watch
	@echo "Done! Run 'make dev' for hot reload development."

# Format code
fmt:
	$(CARGO) fmt

# Help
help:
	@echo "Available targets:"
	@echo "  build         - Build the release binary"
	@echo "  run           - Run the application on the host"
	@echo "  dev           - Run with hot reload (requires cargo-watch)"
	@echo "  test          - cargo clippy -D warnings + cargo test"
	@echo "  test-db       - Same plus the Postgres tests, on a throwaway postgres container"
	@echo "  test-docker   - Same as test, inside $(RUST_IMAGE) (no local Rust needed)"
	@echo "  lint          - Run clippy"
	@echo "  clean         - Clean build files"
	@echo "  docker-build  - Build the Docker image on its own"
	@echo "  docker-run    - Run the image on its own (no DB/Redis)"
	@echo "  setup         - Install development tools"
	@echo "  fmt           - Format code"
