# rust-gateway: build with the release profile, run on a distroless base
# (glibc and CA certificates, no shell, non-root).
#   docker build -t rust-gateway .
#   docker run -p 8080:8080 -p 9080:9080 -e GW_ADMIN_TOKEN=change-me rust-gateway
# Behind a TLS-inspecting proxy, hand its CA to cargo as a build secret:
#   docker build --secret id=ca_bundle,src=/path/to/ca.crt \
#     --build-arg HTTPS_PROXY=$HTTPS_PROXY --network host -t rust-gateway .
FROM rust:1.97-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    --mount=type=secret,id=ca_bundle \
    if [ -f /run/secrets/ca_bundle ]; then export CARGO_HTTP_CAINFO=/run/secrets/ca_bundle; fi \
 && cargo build --release --locked -p gateway \
 && cp target/release/rust-gateway /rust-gateway

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /rust-gateway /usr/local/bin/rust-gateway
COPY docker/gateway.yaml /etc/rust-gateway/gateway.yaml
WORKDIR /home/nonroot
EXPOSE 8080 9080
ENTRYPOINT ["/usr/local/bin/rust-gateway"]
CMD ["run", "--config", "/etc/rust-gateway/gateway.yaml"]
