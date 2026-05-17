# syntax=docker/dockerfile:1.6
#
# Multi-stage build, multi-arch friendly (linux/amd64 et linux/arm64) :
#  - builder : rust:alpine, cible musl, +crt-static => binaire 100% statique
#  - runtime : scratch (juste le binaire + /etc/resolv.conf injecté par
#    le runtime + CAs Mozilla embarquées via reqwest/rustls/webpki-roots)

FROM rust:1-alpine AS builder

# Buildx injecte TARGETARCH automatiquement quand on construit multi-plateforme ;
# on l'utilise pour scoper les caches Cargo afin que amd64 et arm64
# n'écrasent pas leurs artefacts respectifs.
ARG TARGETARCH

RUN apk add --no-cache musl-dev

WORKDIR /build

# Le flag `+crt-static` est appliqué via .cargo/config.toml uniquement sur la
# cible musl (cf. .cargo/config.toml du projet). On le copie en premier afin
# qu'il soit présent avant `cargo build`.
COPY .cargo ./.cargo
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Caches BuildKit scopés par arch ; on extrait le binaire de target/ avant la
# fin du RUN car la cache mount est tmpfs. On passe --target explicitement pour
# que cargo isole les rustflags du host (proc-macros) de ceux de la cible
# (binaire final avec +crt-static).
RUN --mount=type=cache,id=cargo-registry-${TARGETARCH},target=/usr/local/cargo/registry \
    --mount=type=cache,id=cargo-target-${TARGETARCH},target=/build/target \
    case "$TARGETARCH" in \
        amd64) RUST_TARGET=x86_64-unknown-linux-musl ;; \
        arm64) RUST_TARGET=aarch64-unknown-linux-musl ;; \
        *) echo "unsupported arch: $TARGETARCH" >&2 && exit 1 ;; \
    esac && \
    cargo build --release --target "$RUST_TARGET" && \
    cp "/build/target/$RUST_TARGET/release/tautulli2tracearr" /tautulli2tracearr

# Vérifie qu'aucune entrée DT_NEEDED ne subsiste : c'est le seul vrai test
# de portabilité vers scratch. `ldd` sur musl est trompeur car static-PIE
# affiche encore le loader.
RUN if readelf -d /tautulli2tracearr 2>/dev/null | grep -q "(NEEDED)"; then \
        echo "FAIL: le binaire a des dépendances dynamiques (DT_NEEDED) :" >&2; \
        readelf -d /tautulli2tracearr | grep NEEDED >&2; \
        exit 1; \
    fi


FROM scratch

COPY --from=builder /tautulli2tracearr /tautulli2tracearr

ENV BIND_ADDR=0.0.0.0:8181 \
    RUST_LOG=info,tautulli2tracearr=info,tower_http=info

EXPOSE 8181

USER 65534:65534

ENTRYPOINT ["/tautulli2tracearr"]
