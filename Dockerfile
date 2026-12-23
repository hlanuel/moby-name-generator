# --- Étape de build ---
FROM rust:1-slim AS build
WORKDIR /app

# Téléchargement des dépendances mis en cache (indépendant du code source)
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && echo '<!doctype html>' > src/index.html \
    && cargo build --release \
    && rm -rf src

# Compilation réelle
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN touch src/main.rs \
    && cargo build --release

# --- Étape d'exécution ---
FROM debian:bookworm-slim

RUN useradd --system --create-home appuser
USER appuser
WORKDIR /home/appuser

COPY --from=build /app/target/release/moby-name-generator /usr/local/bin/moby-name-generator

ENV ADDR=0.0.0.0:8080
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s \
    CMD bash -c 'exec 3<>/dev/tcp/127.0.0.1/8080 && printf "GET /healthz HTTP/1.0\r\n\r\n" >&3 && grep -q ok <&3'

ENTRYPOINT ["moby-name-generator"]
