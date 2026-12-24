FROM rust:1.99-slim

RUN apt-get update && apt-get install -y \
    git curl ca-certificates build-essential pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add rust-analyzer rust-src rustfmt clippy

RUN cargo install --locked crates-lsp

WORKDIR /workspace
