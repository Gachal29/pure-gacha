//! Stage 3: 二分木による数式構築・実行
//!
//! - `struct_bytes` が深さ・演算子・入力マッピング用のオフセットを決める
//! - `param_bytes` が葉の定数値を決める
//! - `map_bytes` が各葉を「destiny 由来の値か／定数か」に振り分ける
//!
//! 数式の構造そのものがハッシュ由来のバイト列からランダムに決まるのが核心。

use sha2::{Digest, Sha256};

use crate::operators::{BINARY_OPS, UNARY_OPS};

/// `destiny` を `struct_bytes` 先頭 4 バイトと組み合わせて SHA256 に掛け、
/// 0.0〜100.0 スケールの浮動小数に変換する。
///
/// オフセットの決定ロジック `(0 * 4) % struct_bytes.len() == 0` は
/// 独自性の核心なので変更してはいけない。
fn hash_destiny(struct_bytes: &[u8], destiny: i64) -> f64 {
    let end = 4.min(struct_bytes.len());
    let mut key = destiny.to_string().into_bytes();
    key.extend_from_slice(&struct_bytes[0..end]);
    let digest = Sha256::digest(&key);
    let u = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    u as f64 / u32::MAX as f64 * 100.0
}

struct Builder<'a> {
    struct_bytes: &'a [u8],
    param_bytes: &'a [u8],
    map_bytes: &'a [u8],
    destiny_value: f64,
    default_val: f64,
    s_idx: usize,
    p_idx: usize,
    m_idx: usize,
}

impl Builder<'_> {
    fn next_leaf(&mut self) -> f64 {
        if self.m_idx >= self.map_bytes.len() {
            return self.default_val;
        }
        let byte = self.map_bytes[self.m_idx] as usize;
        self.m_idx += 1;
        // choice < 1 → destiny 由来の値、choice == 1 → param 由来の定数
        if byte % 2 == 0 {
            self.destiny_value
        } else {
            let param_len = self.param_bytes.len();
            let i = self.p_idx % param_len;
            let j = (self.p_idx + 1) % param_len;
            self.p_idx += 2;
            let hi = self.param_bytes[i] as f64;
            let lo = self.param_bytes[j] as f64;
            (hi * 256.0 + lo) / 65535.0 * 100.0
        }
    }

    fn build(&mut self, depth: u32) -> f64 {
        if depth == 0 {
            return self.next_leaf();
        }
        let byte = self.struct_bytes[self.s_idx % self.struct_bytes.len()];
        self.s_idx += 1;
        let result = if byte % 2 == 0 {
            let op = BINARY_OPS[((byte >> 1) as usize) % BINARY_OPS.len()];
            let left = self.build(depth - 1);
            let right = self.build(depth - 1);
            op(left, right)
        } else {
            let op = UNARY_OPS[((byte >> 1) as usize) % UNARY_OPS.len()];
            let child = self.build(depth - 1);
            op(child)
        };
        if result.is_finite() {
            result
        } else {
            self.default_val
        }
    }
}

/// Stage 3 のエントリポイント。raw 値（未正規化 float）を返す。
pub(crate) fn execute(
    struct_bytes: &[u8],
    param_bytes: &[u8],
    map_bytes: &[u8],
    destiny: i64,
) -> f64 {
    debug_assert!(!struct_bytes.is_empty(), "struct_bytes must be non-empty");
    debug_assert!(!param_bytes.is_empty(), "param_bytes must be non-empty");

    let destiny_value = hash_destiny(struct_bytes, destiny);
    let depth = u32::from(struct_bytes[0] % 3) + 2;

    let mut builder = Builder {
        struct_bytes,
        param_bytes,
        map_bytes,
        destiny_value,
        default_val: destiny_value,
        s_idx: 1,
        p_idx: 0,
        m_idx: 0,
    };
    builder.build(depth)
}
