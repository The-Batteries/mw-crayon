# syntax=docker/dockerfile:1

FROM oven/bun:1-alpine AS web-builder
WORKDIR /app/apps/web
COPY apps/web/package.json apps/web/bun.lock* ./
RUN bun install --frozen-lockfile || bun install
COPY apps/web/ ./
RUN bun run typecheck && bun run build

FROM rust:1-slim-bookworm AS rust-builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY apps/cli/ ./apps/cli/
COPY apps/desktop/ ./apps/desktop/
COPY apps/host-agent/ ./apps/host-agent/
COPY apps/server/ ./apps/server/
COPY apps/worker/ ./apps/worker/
RUN cargo build --release -p crayon-server --locked || cargo build --release -p crayon-server

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=rust-builder /app/target/release/crayon-server /usr/local/bin/crayon-server
COPY --from=web-builder /app/apps/web/dist /app/apps/web/dist

ENV CRAYON_ENV=production
ENV CRAYON_LISTEN_ADDR=0.0.0.0:4040
ENV CRAYON_DATA_DIR=/app/data
ENV CRAYON_WEB_DIST_DIR=/app/apps/web/dist
VOLUME ["/app/data"]
EXPOSE 4040

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:4040/healthz || exit 1

CMD ["/usr/local/bin/crayon-server"]
