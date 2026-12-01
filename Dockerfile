# Dockerfile for building and running xsync with SSH support

# Using the Rust image with a smaller base for fewer layers.
FROM rust:1.78-slim-bullseye

# Install system dependencies required by ssh2 crate.
RUN apt-get update && \
    apt-get install -y libssl-dev libssh2-1-dev && \
    rm -rf /var/lib/apt/lists/*

# Set up working directory
WORKDIR /app

# Copy the source code.
COPY . .

# Build the release binary with the SSH feature enabled.
RUN cargo build --release --features ssh

# Move the binary to a standard location.
RUN cp target/release/xsync /usr/local/bin/

# Default command
ENTRYPOINT ["xsync"]