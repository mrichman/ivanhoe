# Build stage
FROM rust:trixie AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Install system dependencies for GUI
RUN apt-get update && apt-get install -y \
    libxcb1-dev \
    libxrandr-dev \
    libxss-dev \
    libxcursor-dev \
    libxcomposite-dev \
    libasound2-dev \
    libxi-dev \
    libgl1-mesa-dev \
    && rm -rf /var/lib/apt/lists/*

RUN cargo build --release

# Runtime stage
FROM debian:trixie-slim

RUN apt-get update && apt-get install -y \
    libxcb1 \
    libxrandr2 \
    libxss1 \
    libxcursor1 \
    libxcomposite1 \
    libasound2 \
    libxi6 \
    libgl1-mesa-dri \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/ivanhoe /usr/local/bin/

CMD ["ivanhoe"]
