# syntax=docker/dockerfile:1
FROM rust:1-alpine AS source
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src src

FROM source AS test
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/app/target \
    cargo test --locked

FROM source AS build-windows
RUN apk add --no-cache mingw-w64-gcc && rustup target add x86_64-pc-windows-gnu
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/app/target,id=windows-target \
    cargo build --release --locked --target x86_64-pc-windows-gnu \
    && cp target/x86_64-pc-windows-gnu/release/discord-status.exe /

# docker build --target exe --output . .
FROM scratch AS exe
COPY --from=build-windows /discord-status.exe /

FROM source AS build-linux
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/discord-status /

# Runs on Linux only: a container on Windows or macOS cannot reach the Discord app.
FROM scratch
COPY --from=build-linux /discord-status /
ENTRYPOINT ["/discord-status"]
