# ── Stage 1: Build ─────────────────────────────────────────────────────────────
FROM rust:1.85-slim AS builder

WORKDIR /app

# Cache dependencies before copying source
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Build the real source
COPY src ./src
RUN touch src/main.rs && cargo build --release

# ── Stage 2: Runtime ───────────────────────────────────────────────────────────
# pandoc/pandoc image already contains the pandoc binary
FROM pandoc/pandoc:3.6-ubuntu

WORKDIR /app

COPY --from=builder /app/target/release/rust-pandoc-server /usr/local/bin/rust-pandoc-server


ENTRYPOINT ["rust-pandoc-server"]
