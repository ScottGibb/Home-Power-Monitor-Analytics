# Development uses the requested platform's native Rust toolchain.
FROM rust:1.100.1-bookworm AS dev
RUN apt-get update && apt-get install --no-install-recommends -y \
    cmake=3.25.* pkg-config=1.8.* libssl-dev=3.0.* git=1:2.39.* ca-certificates=20250419* \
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
FROM --platform=$BUILDPLATFORM rust:1.100.1-bookworm AS builder
ARG TARGETARCH
ARG TARGETVARIANT

RUN apt-get update && apt-get install --no-install-recommends -y \
    cmake=3.25.* pkg-config=1.8.* libssl-dev=3.0.* \
    gcc-aarch64-linux-gnu=4:12.* gcc-arm-linux-gnueabihf=4:12.* \
    libc6-dev-arm64-cross=2.36-* libc6-dev-armhf-cross=2.36-* \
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
    ca-certificates=20250419* libssl3=3.0.* libgcc-s1=12.* libstdc++6=12.* zlib1g=1:1.2.* \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home analytics
COPY --from=builder /app/analytics /usr/local/bin/home_power_monitor_analytics
USER 10001
ENV HTTP_BIND_ADDRESS=0.0.0.0 HTTP_PORT=8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/home_power_monitor_analytics"]
