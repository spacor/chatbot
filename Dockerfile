# Multi-stage build for Rust chatbot

# Stage 1: Build
FROM rust:1.75 AS builder

WORKDIR /app

# Copy workspace manifests
COPY Cargo.toml ./
COPY chatbot/Cargo.toml ./chatbot/
COPY hello_world/Cargo.toml ./hello_world/

# Create dummy source files to cache dependencies
RUN mkdir -p chatbot/src hello_world/src && \
    echo "fn main() {}" > chatbot/src/main.rs && \
    echo "fn main() {}" > hello_world/src/main.rs

# Build dependencies (this layer will be cached)
RUN cargo build --release -p chatbot

# Remove dummy files
RUN rm -rf chatbot/src hello_world/src

# Copy actual source code
COPY chatbot/src ./chatbot/src
COPY hello_world/src ./hello_world/src

# Build the actual application
RUN cargo build --release -p chatbot

# Stage 2: Runtime
FROM gcr.io/distroless/cc-debian12

WORKDIR /app

# Copy the built binary from builder
COPY --from=builder /app/target/release/chatbot /app/chatbot

# Run as non-root user
USER nonroot:nonroot

# Expose port
EXPOSE 3000

# Run the application
CMD ["/app/chatbot"]
