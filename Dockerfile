FROM node:24-bookworm-slim AS frontend
WORKDIR /build/frontend
RUN corepack enable
COPY frontend/package.json frontend/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY frontend/ ./
RUN pnpm build

FROM rust:1.95.0-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY migration/ migration/
COPY src/ src/
RUN cargo build --locked --release --bin fittracker-cli

FROM debian:bookworm-slim AS production
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 fittracker \
    && useradd --uid 10001 --gid 10001 --no-create-home fittracker \
    && install -o 10001 -g 10001 -d /data
WORKDIR /usr/app
COPY --from=builder /build/target/release/fittracker-cli fittracker-cli
COPY --from=frontend /build/frontend/dist frontend/dist
COPY config/*.yaml config/
USER 10001:10001
EXPOSE 3000
ENTRYPOINT ["/usr/app/fittracker-cli"]
CMD ["--environment", "production", "start"]
