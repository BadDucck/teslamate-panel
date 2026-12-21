FROM rust:1-bookworm AS builder

WORKDIR /build
COPY Cargo.toml ./
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
COPY static ./static
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 10001 panel \
    && mkdir -p /data \
    && chown -R panel:panel /data

COPY --from=builder /build/target/release/teslamate-panel /usr/local/bin/teslamate-panel
RUN chmod +x /usr/local/bin/teslamate-panel

USER panel
WORKDIR /data

ENV HOST=0.0.0.0
ENV PORT=3100
ENV DATA_DIR=/data
ENV TZ=UTC

VOLUME ["/data"]
EXPOSE 3100

ENTRYPOINT ["/usr/local/bin/teslamate-panel"]
