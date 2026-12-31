# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
FROM ubuntu:26.04@sha256:a8417def3fc37c2d8cf513fe69ef871d415a45a27847779fae461c5047710edd
# Rust comes with rustup.
RUN apt-get update -qq \
    && apt-get install -y --no-install-recommends \
        build-essential ca-certificates git make pkg-config python3 rustup \
        groff libgtk-4-dev \
        libheif1 \
        libheif-plugin-aomdec \
        libpoppler-glib-dev \
        xvfb
USER ubuntu
ENV PATH=/home/ubuntu/.cargo/bin:$PATH
RUN rustup toolchain install stable --profile minimal --component rustfmt,clippy,llvm-tools \
    && cargo install --locked cargo-deny --version =0.22.3 \
    && cargo install --locked rust-code-analysis-cli --version =0.0.25
