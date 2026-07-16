FROM rust:1.96-slim AS builder
WORKDIR /src
COPY . .
RUN cargo build --release --locked --bin clite

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/clite /usr/local/bin/clite
COPY --from=builder /src/config/example.toml /app/config/example.toml
WORKDIR /app
USER 65532:65532
ENTRYPOINT ["clite"]
CMD ["config/example.toml"]
