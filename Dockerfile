FROM rust:1.88 as builder

WORKDIR /app

# Install diesel_cli
RUN cargo install diesel_cli --no-default-features --features postgres

# Copy source files
COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/
COPY migrations/ ./migrations/
COPY diesel.toml ./

# Build the application
RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    libpq5 \
    ca-certificates \
    libfontconfig1-dev \
    libfreetype6-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary and diesel_cli from builder
COPY --from=builder /app/target/release/diesel-benchmark /app/
COPY --from=builder /usr/local/cargo/bin/diesel /usr/local/bin/
COPY --from=builder /app/migrations/ ./migrations/
COPY --from=builder /app/diesel.toml ./

# Make binary executable
RUN chmod +x /app/diesel-benchmark

CMD ["./diesel-benchmark"]