# syntax=docker/dockerfile:1

# Dependency planner: cargo-chef records the dependency graph so the compiled
# dependencies cache across source changes. Keep the Rust minor version in step
# with the toolchain you develop on.
FROM lukemathwalker/cargo-chef:latest-rust-1.95 AS chef
WORKDIR /src

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Build stage. Cargo.lock is committed; --locked fails the build if it is stale.
FROM chef AS builder
COPY --from=planner /src/recipe.json recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json

COPY . .
RUN cargo build --release --locked --bin server

# Runtime stage
FROM debian:bookworm-slim

# ca-certificates for outbound TLS (Postgres sslmode, rediss://).
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --uid 10001 appuser

WORKDIR /app
COPY --from=builder /src/target/release/server /app/server

# Numeric UID so orchestrators can verify runAsNonRoot.
USER 10001:10001

ENV SERVER_ADDR=:8080
EXPOSE 8080

# The binary probes /health on whatever port SERVER_ADDR names, so changing
# SERVER_ADDR does not break the healthcheck (update EXPOSE/port mappings too).
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD ["/app/server", "--healthcheck"]

CMD ["/app/server"]
