FROM rust:1.87-bookworm AS builder

WORKDIR /app

COPY apps/api/Cargo.toml ./apps/api/Cargo.toml
COPY apps/api/Cargo.lock ./apps/api/Cargo.lock
COPY apps/api/src ./apps/api/src
COPY database/migrations ./database/migrations
COPY apps/api/public ./apps/api/public

RUN cargo build --release --manifest-path apps/api/Cargo.toml

FROM debian:bookworm-slim

RUN useradd --create-home --shell /usr/sbin/nologin appuser

WORKDIR /app

COPY --from=builder /app/apps/api/target/release/althea /app/althea
COPY --from=builder /app/database/migrations /app/migrations
COPY --from=builder /app/apps/api/public /app/public

ENV PORT=8080
EXPOSE 8080

USER appuser

CMD ["./althea"]
