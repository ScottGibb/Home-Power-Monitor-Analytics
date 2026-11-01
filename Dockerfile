# Development uses the requested platform's native Rust toolchain.
FROM rust:1.99.1-bookworm AS dev
RUN apt-get update && apt-get install --no-install-recommends -y \
    cmake pkg-config libssl-dev git ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add rustfmt clippy
WORKDIR /app
COPY . .
ENV SQLX_OFFLINE=true CARGO_NET_GIT_FETCH_WITH_CLI=true \
    HTTP_BIND_ADDRESS=0.0.0.0 HTTP_PORT=8080
RUN cargo fetch --locked
EXPOSE 8080
CMD ["sleep", "infinity"]

# Production cross-compiles on the build host for the selected Pi architecture.
FROM --platform=$BUILDPLATFORM rust:1.99.1-bookworm AS builder
ARG TARGETARCH
ARG TARGETVARIANT

RUN apt-get update && apt-get install --no-install-recommends -y \
    cmake pkg-config libssl-dev gcc-aarch64-linux-gnu gcc-arm-linux-gnueabihf \
    libc6-dev-arm64-cross libc6-dev-armhf-cross \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY examples ./examples
COPY .sqlx ./.sqlx
COPY .cargo ./.cargo
COPY .git ./.git
ENV SQLX_OFFLINE=true CARGO_NET_GIT_FETCH_WITH_CLI=true
RUN case "${TARGETARCH}/${TARGETVARIANT}" in \
      arm64/*) target=aarch64-unknown-linux-gnu ;; \
      arm/v7) target=armv7-unknown-linux-gnueabihf ;; \
      *) echo "Unsupported platform: ${TARGETARCH}/${TARGETVARIANT}" >&2; exit 1 ;; \
    esac \
    && rustup target add "$target" \
    && cargo build --locked --release --all-features --target "$target" \
    && cp "target/$target/release/home_power_monitor_analytics" /app/analytics

FROM debian:bookworm-slim AS prod
RUN apt-get update && apt-get install --no-install-recommends -y \
    ca-certificates libssl3 libgcc-s1 libstdc++6 zlib1g \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home analytics
COPY --from=builder /app/analytics /usr/local/bin/home_power_monitor_analytics
USER analytics
ENV HTTP_BIND_ADDRESS=0.0.0.0 HTTP_PORT=8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/home_power_monitor_analytics"]
