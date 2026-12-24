FROM node:24-alpine AS ui
WORKDIR /src
COPY package*.json .npmrc ./
RUN npm ci --no-audit --no-fund
COPY resources resources
COPY vite.config.ts .
RUN npm run build

FROM rust:1.99-slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY database database
COPY src src
RUN cargo build --locked -j 4 && strip target/debug/takt

FROM debian:trixie-slim
WORKDIR /app
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /src/target/debug/takt /usr/local/bin/takt
COPY --from=ui /src/public/build public/build
COPY resources/views resources/views
RUN mkdir -p storage/app storage/logs storage/framework/sessions && chown -R 65534 storage
USER 65534
EXPOSE 8000
CMD ["sh", "-c", "takt migrate --force && exec takt"]
