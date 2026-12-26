# Same toolchain as rust-toolchain.toml.
FROM rust:1.95.0-bookworm

ARG USERNAME=probe-rs
ARG USER_UID=1000
ARG USER_GID=${USER_UID}

# Install dependencies, and create an unprivileged user that owns the Rust
# toolchain, so `cargo install` and `rustup target add` work without root.
RUN apt-get update \
    && apt-get install -y --no-install-recommends libudev-dev \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid "${USER_GID}" "${USERNAME}" \
    && useradd --uid "${USER_UID}" --gid "${USER_GID}" --create-home --shell /bin/bash "${USERNAME}" \
    && chown -R "${USERNAME}:${USERNAME}" "${CARGO_HOME}" "${RUSTUP_HOME}"

USER ${USERNAME}
