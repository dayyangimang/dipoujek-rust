# Stage 1: Build binary pakai Rust terbaru
FROM rust:latest AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Stage 2: Runtime image yang ringan
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/flowstate-dashboard /app/flowstate-dashboard
COPY --from=builder /app/public /app/public

EXPOSE 8000
CMD ["./flowstate-dashboard"]
