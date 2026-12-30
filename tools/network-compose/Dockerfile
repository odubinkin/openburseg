FROM rust:1.91-bookworm AS build
WORKDIR /engine
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/engine/target \
    touch src/lib.rs relay/src/lib.rs relay/src/main.rs tools/save-derive/src/lib.rs && \
    cargo build --locked -p openburseg-relay && \
    cargo test --locked -p openburseg --lib --no-run --message-format=json >build.json && \
    cp "$(sed -n 's/.*"executable":"\([^"]*openburseg-[a-f0-9]*\)".*/\1/p' build.json)" /player && \
    cp target/debug/openburseg-relay /relay

FROM rust:1.91-bookworm
COPY --from=build /player /relay /
ENV BURSEG_TEST_RELAY=wss://edge BURSEG_TEST_CA=/public/ca.der
CMD ["/player","--exact","network::integration::isolated_wss","--ignored","--nocapture"]
