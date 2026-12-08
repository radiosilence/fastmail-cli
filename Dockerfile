# fastmail-cli as a container. Default command runs the MCP server over HTTP —
# this is the image the mcp-gateway proxies to as a backend (token per request
# via X-Fastmail-Token).
#
# The image holds the static musl binaries CI built; nothing is compiled here.
# The build context is a directory holding `<arch>/fastmail` for each Docker
# architecture (amd64, arm64), which CI stages from the `linux-build`
# tarballs. To build one locally on Linux:
#
#   cargo build --release --locked --target x86_64-unknown-linux-musl
#   mkdir -p dist/amd64
#   cp target/x86_64-unknown-linux-musl/release/fastmail dist/amd64/
#   docker build --platform linux/amd64 -f Dockerfile dist

# scratch: the binary is static, so the image holds it and the three things it
# reads from the filesystem, each copied from a distroless image rather than
# installed, so there is no build stage and no package manager.
FROM scratch

ARG TARGETARCH

# reqwest verifies TLS through rustls-platform-verifier, which on Linux reads
# the system trust store and does not fall back to roots compiled into the
# binary. Without this bundle every HTTPS request fails.
COPY --from=gcr.io/distroless/static-debian13:nonroot \
     /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt

# A home the runtime user owns, and a writable /tmp. Config lives under HOME,
# and attachment extraction runs in a worker given a private temp directory in
# the user's cache, falling back to one under /tmp (see `isolate` in
# src/extract.rs for the order and the checks). scratch has no shell to make
# either, and no passwd to find a home through, so HOME is set explicitly.
COPY --from=gcr.io/distroless/static-debian13:nonroot --chown=65532:65532 \
     /home/nonroot /home/nonroot
COPY --from=gcr.io/distroless/static-debian13:nonroot /tmp /tmp
ENV HOME=/home/nonroot

COPY ${TARGETARCH}/fastmail /fastmail

EXPOSE 8080

# uid 65532, numeric because scratch has no /etc/passwd. The server holds a
# mail account's token for the duration of each request and parses mail from
# the internet, so it gets no root to escalate from. Overriding the uid at
# runtime (Kubernetes `runAsUser`, `docker --user`) needs HOME pointed at a
# directory that uid owns as well.
USER 65532:65532

ENTRYPOINT ["/fastmail"]
CMD ["mcp", "--http", "0.0.0.0:8080"]
