FROM rust:1.98.1-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
ARG BUILD_RUN=
RUN --mount=type=cache,id=cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=cargo-target,target=/src/target \
    cargo build --release --locked \
    && install -m 0755 target/release/dpi-proxy /usr/local/bin/dpi-proxy

FROM debian:trixie-slim
COPY --from=build /usr/local/bin/dpi-proxy /usr/local/bin/dpi-proxy
ENV DPI_PROXY_HOST=0.0.0.0
EXPOSE 18118
USER 10001:10001
ENTRYPOINT ["/usr/local/bin/dpi-proxy"]
