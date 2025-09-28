# Dockerfile for VM Executor
FROM rust:1.74 as builder
WORKDIR /app
COPY ../../runtime /app
RUN cargo build --release

FROM debian:bullseye-slim
WORKDIR /app
COPY --from=builder /app/target/release/gaaius-vm-runtime /usr/local/bin/gaaius-vm-runtime
ENTRYPOINT ["/usr/local/bin/gaaius-vm-runtime"]
