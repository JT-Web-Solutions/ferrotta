# syntax=docker/dockerfile:1

FROM node:24-bookworm-slim AS interface
WORKDIR /src
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM rust:1-bookworm AS program
WORKDIR /src
COPY . .
# .cargo/config.toml keeps build files in a folder shared between projects; here they belong to the cache below.
ENV CARGO_BUILD_BUILD_DIR=/src/target
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target,sharing=locked \
    cargo build --release --locked && cp target/release/ferrotta /ferrotta

FROM debian:bookworm-slim AS package
WORKDIR /src
COPY . .
COPY --from=interface /src/public/build public/build
COPY --from=program /ferrotta /ferrotta
RUN scripts/package.sh /ferrotta /app

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /data --shell /usr/sbin/nologin ferrotta \
    && mkdir /data \
    && chown ferrotta:ferrotta /data

COPY --from=package /app /app
COPY docker/entrypoint.sh /usr/local/bin/ferrotta-entrypoint
RUN ln -s /app/ferrotta /usr/local/bin/ferrotta

# Inside a container, the server has to answer on every interface to be reachable at all.
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr

USER ferrotta
WORKDIR /data
VOLUME /data
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s \
    CMD bash -c 'exec 3<>/dev/tcp/127.0.0.1/${SERVER_PORT}'

ENTRYPOINT ["tini", "--", "ferrotta-entrypoint"]
CMD ["all"]
