//! # gacha-core
//!
//! 「純粋な偶然を与える」ガチャアルゴリズムの Rust 実装。
//!
//! - 実装者が操作できるのは `destiny` という整数 1 つだけ
//! - 数式構造そのものがプルごとにハッシュ由来でランダムに組み変わる
//! - 品質のばらつきは**設計上の意図**（バグではなく仕様）
//!
//! ## 使用例
//!
//! ```
//! use gacha_core::Gacha;
//!
//! let gacha = Gacha::new();
//! let value: f64 = gacha.pull(42);
//! assert!((0.0..=1.0).contains(&value));
//! ```

mod operators;
mod pipeline;
mod tree;

/// ガチャアルゴリズムの公開インターフェース。
///
/// 現状は状態を持たないが、将来的な拡張のためにインスタンス化する設計を維持する。
/// `pull()` は毎回 OS エントロピーを注入するため、同じ `destiny` でも異なる値を返し得る。
#[derive(Debug, Default, Clone, Copy)]
pub struct Gacha;

impl Gacha {
    /// 新しい `Gacha` インスタンスを生成する。
    pub fn new() -> Self {
        Self
    }

    /// `destiny` を元に 0.0〜1.0 の浮動小数値を 1 つ引く。
    pub fn pull(&self, destiny: i64) -> f64 {
        pipeline::run(destiny)
    }
}
