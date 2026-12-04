FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        curl \
        git \
        libudev-dev \
        libusb-1.0-0-dev \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

USER vscode
RUN cargo +stable install --locked espup \
    && cargo +stable install --locked espflash \
    && cargo +stable install --locked --version 0.32.0 --features remote probe-rs-tools \
    && espup install --targets esp32s3 \
    && printf '\n. "$HOME/export-esp.sh"\n' >> "$HOME/.bashrc"
