# Build
FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release --locked

# Runtime
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home /srv/studytech studytech
COPY --from=build /src/target/release/studytech-server /usr/local/bin/studytech-server
COPY --from=build /src/target/release/studytech-cli /usr/local/bin/studytech-cli
COPY web /opt/studytech/web
WORKDIR /srv/studytech
ENV STUDY_DIR=/srv/studytech/data BIND=0.0.0.0:8080
RUN mkdir -p /srv/studytech/data && chown -R studytech:studytech /srv/studytech
USER studytech
VOLUME ["/srv/studytech/data"]
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s CMD curl -fsS http://127.0.0.1:8080/health || exit 1
CMD ["studytech-server"]
