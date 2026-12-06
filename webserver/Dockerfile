FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
ENV SQLX_OFFLINE=true
RUN cargo build --release --bin langsafe

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*


RUN useradd -r -u 10001 app \
    && mkdir /data /app \
    && chown app /data /app

USER app
WORKDIR /app
VOLUME /data
COPY --from=builder /app/target/release/langsafe /app/langsafe
ENV RUST_LOG=info
ENV DATABASE_PATH=/data/db.sqlite
EXPOSE 3000
CMD ["/app/langsafe"]
