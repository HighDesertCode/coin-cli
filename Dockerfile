# syntax=docker/dockerfile:1

# Stage 1
# Alpine uses musl, so the binary has no C library dependency and runs in an empty image.
FROM rust:1.100-alpine3.24 AS build

# A C compiler for `aws-lc-rs`, the crypto library behind HTTPS and JWT signing.
# hadolint ignore=DL3018
RUN apk add --no-cache build-base

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY src ./src

# The empty /config folder becomes the saved API key's folder in the final image.
RUN cargo build --profile dist --locked \
    && mkdir /config

# Stage 2
# Distroless "static" holds CA certificates, time zone data and a non-root user, and nothing else.
FROM gcr.io/distroless/static-debian13:nonroot

LABEL org.opencontainers.image.title="coin-cli" \
      org.opencontainers.image.description="A Rust CLI for the Coinbase Advanced Trade API" \
      org.opencontainers.image.source="https://github.com/HighDesertCode/coin-cli" \
      org.opencontainers.image.licenses="MIT"

COPY --from=build /build/target/dist/coin /usr/local/bin/coin

# `coin` keeps its key in $XDG_CONFIG_HOME/coin-cli. A fixed path means the key is found
# at /config/coin-cli/cdp_api_key.json for any user that runs the container.
ENV XDG_CONFIG_HOME=/config

# 65532 is the image's `nonroot` user. Owning this folder lets `coin auth` write to a volume mounted here.
COPY --from=build --chown=65532:65532 /config /config/coin-cli

USER 65532:65532

ENTRYPOINT ["/usr/local/bin/coin"]
CMD ["--help"]
