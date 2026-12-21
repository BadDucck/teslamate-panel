FROM rust:1-bookworm AS builder

WORKDIR /build
COPY Cargo.toml ./
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
COPY static ./static
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates jq tzdata \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /build/target/release/teslamate-panel /usr/local/bin/teslamate-panel
COPY ha-entrypoint.sh /usr/local/bin/ha-entrypoint.sh
RUN chmod +x /usr/local/bin/ha-entrypoint.sh /usr/local/bin/teslamate-panel

EXPOSE 3100
ENTRYPOINT ["/usr/local/bin/ha-entrypoint.sh"]
