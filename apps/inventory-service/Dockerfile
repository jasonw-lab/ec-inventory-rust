# Build stage
FROM rust:1.75 AS builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./
COPY migration/Cargo.toml migration/Cargo.toml

# Copy source code
COPY src ./src
COPY migration/src ./migration/src

# Build release binary
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 app

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/inventory-service /app/
COPY .env /app/.env
COPY keys /app/keys

# Change ownership
RUN chown -R app:app /app

USER app

EXPOSE 8080

CMD ["/app/inventory-service"]
