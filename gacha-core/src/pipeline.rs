//! 4 段パイプライン — Python プロトタイプを忠実に移植。
//!
//! ```text
//! Stage 1: destiny + OSエントロピー → SHA256(32バイト)
//! Stage 2: h[31] が残り29バイトの分け方を決める自己参照的分配
//! Stage 3: 二分木による数式構築・実行（tree モジュール）
//! Stage 4: raw + h[0..8] のハッシュ → 0.0〜1.0 に正規化
//! ```

use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::tree;

/// Stage 1: `destiny` の文字列表現 + OS エントロピー 8 バイトを SHA256 でハッシュ。
///
/// `OsRng` を必ず使うこと。同じ `destiny` でも毎回異なる結果が出得る性質を壊してはならない。
fn stage1(destiny: i64) -> [u8; 32] {
    let mut entropy = [0u8; 8];
    OsRng.fill_bytes(&mut entropy);

    let mut hasher = Sha256::new();
    hasher.update(destiny.to_string().as_bytes());
    hasher.update(entropy);
    hasher.finalize().into()
}

/// Stage 2: `h[31]` が残り 29 バイトの分割方法を自己参照的に決定する。
///
/// 返り値は `(struct_bytes, param_bytes, map_bytes)`。
/// いずれのスライスも長さ 1 以上が保証される。
fn stage2(h: &[u8; 32]) -> (&[u8], &[u8], &[u8]) {
    let meta = h[31] as usize;
    let a = (meta % 28) + 1; // 1..=28
    let remaining = 29 - a;
    let b = a + (meta >> 4) % remaining.max(1) + 1;
    (&h[0..a], &h[a..b], &h[b..30])
}

/// Stage 4: raw 値と h[0..8] を結合して SHA256 → 先頭 4 バイトを 0.0〜1.0 に正規化。
fn stage4(raw: f64, h: &[u8; 32]) -> f64 {
    let key = format!("{raw:.10}");
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    hasher.update(&h[0..8]);
    let digest = hasher.finalize();
    let u = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    u as f64 / u32::MAX as f64
}

/// パイプライン全体を 1 度実行する。
pub(crate) fn run(destiny: i64) -> f64 {
    let h = stage1(destiny);
    let (s, p, m) = stage2(&h);
    let raw = tree::execute(s, p, m, destiny);
    stage4(raw, &h)
}
