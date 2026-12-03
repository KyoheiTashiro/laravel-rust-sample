FROM node:24-trixie-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources resources
COPY public public
RUN npm run build

FROM rust:1-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs rustfmt.toml ./
COPY .cargo .cargo
COPY src src
COPY database database
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/laravel-rust-sample /laravel-rust-sample

# Front proxy. Serves the hashed build assets itself; everything else goes to the app.
FROM nginx:1.29-alpine AS web
COPY docker/nginx/default.conf /etc/nginx/conf.d/default.conf
COPY --from=assets /app/public/build /usr/share/nginx/html/build

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /laravel-rust-sample ./laravel-rust-sample
COPY --from=assets /app/public public
# The dev-profile Vite container writes its hot file into a shared volume. Without it the link
# dangles and the app serves the built assets.
RUN ln -s /run/vite/hot public/hot
COPY resources/views resources/views
COPY storage storage
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["./laravel-rust-sample"]
