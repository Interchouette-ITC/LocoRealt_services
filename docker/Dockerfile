# syntax=docker/dockerfile:1
# Production image: Rust API + Angular shop (/) + Angular admin (configured via ADMIN_BASE_PATH), served by nginx on :8080.

FROM node:24-bookworm-slim AS shop
WORKDIR /src/shops/angular
COPY shops/angular/package.json shops/angular/package-lock.json ./
RUN npm ci --no-fund --no-audit
COPY shops/angular/ ./
RUN npm run build

FROM node:24-bookworm-slim AS admin
ARG ADMIN_BASE_PATH
RUN test -n "$ADMIN_BASE_PATH" && printf '%s' "$ADMIN_BASE_PATH" | grep -Eq '^[a-z0-9][a-z0-9_-]*$' \
    || { echo "ERROR: ADMIN_BASE_PATH build arg must be set to a safe path segment (lowercase alnum, - or _)" >&2; exit 1; }
WORKDIR /src/admin/angular
COPY admin/angular/package.json admin/angular/package-lock.json ./
RUN npm ci --no-fund --no-audit
COPY admin/angular/ ./
RUN npm run build -- --base-href "/${ADMIN_BASE_PATH}/"

FROM rust:1-bookworm AS api
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY db ./db
COPY openapi ./openapi
RUN cargo build --release --locked -p locorealt-api --bin locorealt-api -p locorealt-persist --bins \
    && mkdir -p /out \
    && cp target/release/locorealt-api target/release/locorealt-migrate target/release/locorealt-seed /out/

FROM debian:bookworm-slim AS runtime
ARG ADMIN_BASE_PATH
RUN test -n "$ADMIN_BASE_PATH" && printf '%s' "$ADMIN_BASE_PATH" | grep -Eq '^[a-z0-9][a-z0-9_-]*$' \
    || { echo "ERROR: ADMIN_BASE_PATH build arg must be set to a safe path segment (lowercase alnum, - or _)" >&2; exit 1; }
RUN apt-get update && apt-get install -y --no-install-recommends nginx ca-certificates \
    && rm -rf /var/lib/apt/lists/* /etc/nginx/sites-enabled/default
WORKDIR /app
COPY --from=api /out/ /usr/local/bin/
COPY config ./config
COPY translations ./translations
COPY --from=shop /src/shops/angular/dist/shop-angular/browser /app/www/
COPY --from=admin /src/admin/angular/dist/admin-angular/browser /app/admin-staging/
RUN mv /app/admin-staging "/app/www/${ADMIN_BASE_PATH}"
COPY docker/nginx.conf /etc/nginx/conf.d/app.conf.template
RUN sed "s|__ADMIN_BASE_PATH__|${ADMIN_BASE_PATH}|g" /etc/nginx/conf.d/app.conf.template > /etc/nginx/conf.d/app.conf \
    && rm /etc/nginx/conf.d/app.conf.template
COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh && mkdir -p /app/uploads \
    && chown -R www-data:www-data /app/uploads /var/lib/nginx /var/log/nginx \
    && sed -i 's/^user .*/# user removed (runs as www-data)/' /etc/nginx/nginx.conf \
    && sed -i 's#^pid .*#pid /tmp/nginx.pid;#' /etc/nginx/nginx.conf
ENV LOCOREALT_BIND=127.0.0.1:8081 APP_ENV=prod SEED_ON_START=1
EXPOSE 8080
USER www-data
ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
