FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY examples examples
COPY compat compat
RUN cargo build --release --locked -p gateway --features javascript

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/rust-gateway /usr/local/bin/
USER 65532:65532
ENTRYPOINT ["rust-gateway"]
CMD ["run","--config","/etc/gateway/gateway.yaml"]
