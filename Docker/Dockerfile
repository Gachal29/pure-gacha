## pure-gacha 開発用イメージ
##   - Rust（cargo / rustfmt / clippy）
##   - Python 3.11（maturin で PyO3 バインディングをビルド）
FROM rust:1.82-bookworm

ARG DEBIAN_FRONTEND=noninteractive

# --- システム依存 -------------------------------------------------------------
RUN apt-get update && apt-get install -y --no-install-recommends \
        python3 \
        python3-pip \
        python3-venv \
        python3-dev \
        build-essential \
        pkg-config \
        libssl-dev \
        curl \
        git \
    && rm -rf /var/lib/apt/lists/*

# --- Python venv (PEP 668 回避 & 依存を分離) ----------------------------------
ENV VIRTUAL_ENV=/opt/venv
RUN python3 -m venv "$VIRTUAL_ENV"
ENV PATH="$VIRTUAL_ENV/bin:$PATH"

RUN pip install --no-cache-dir --upgrade pip \
    && pip install --no-cache-dir \
        "maturin[patchelf]>=1.5,<2.0" \
        pytest

# --- Rust コンポーネント ------------------------------------------------------
RUN rustup component add rustfmt clippy

# login shell でも cargo / venv の PATH を維持する
RUN printf '%s\n' \
        'export VIRTUAL_ENV=/opt/venv' \
        'export PATH=/opt/venv/bin:/usr/local/cargo/bin:$PATH' \
        > /etc/profile.d/pure-gacha.sh

# --- ワークスペース -----------------------------------------------------------
WORKDIR /workspace

CMD ["/bin/bash"]
