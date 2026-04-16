# ガチャアルゴリズム — Rustライブラリ実装ガイド

## ライブラリ名

**「pure-gacha」**: 純粋な偶然を与える

## プロジェクト概要

独自のガチャアルゴリズムをRustで実装し、PyO3/maturin経由でPythonライブラリとして公開する。
最終的にはPyPIにOSSとして公開する。

**設計哲学の核心：**
> 「偶然性は結果が良くて嬉しいのではなく、偶然性によって得られた結果だから嬉しい」

- 実装者が確率を操作する手段はアーキテクチャ上存在しない
- 数式構造そのものがプルごとにランダムに組み変わる
- 品質のばらつきは設計上の意図（バグではなく仕様）

---

## リファレンス実装

**`prototype_v1.py`** が完成済みのPythonプロトタイプ。
Rust実装は、このファイルの動作を忠実に移植することがゴール。
動作・ロジック・出力特性が一致しているかを常に照合すること。

---

## アーキテクチャ — 4段階パイプライン

```
destiny: i64（実装者が渡す整数 1 つ）
    │
    ▼
【Stage 1】SHA256(destiny_str + os_entropy_8bytes) → [u8; 32]
    │
    ▼
【Stage 2】自己参照的バイト分配
    h[31] が残り29バイトの読み方を決定
    → struct_bytes / param_bytes / map_bytes の3スライス
    │
    ▼
【Stage 3】二分木による数式構築・実行
    ① struct_bytes → 深さD(2〜4) と 各ノードの演算子
         byte % 2 == 0 → 二項演算子（25種）
         byte % 2 == 1 → 単項演算子（25種）
    ② param_bytes  → 定数（0.0〜100.0スケール）
    ③ map_bytes    → 各葉が destiny 由来の値か、定数か
    destiny と struct_bytes[0..4] を SHA256 に掛けた結果が葉の値になる
    │
    ▼
【Stage 4】SHA256(raw_str + h[0..8]) → u32 / u32::MAX → f64 (0.0〜1.0)
```

### Stage 2 の詳細ロジック（Pythonより）

```python
meta = h[31]
a = meta % 28 + 1           # 1〜28
remaining = 29 - a
b = a + (meta >> 4) % max(remaining, 1) + 1
return h[0:a], h[a:b], h[b:30]
```

### Stage 3 の destiny マッピング（独自性の核心）

```python
# destiny をハッシュに掛ける際、struct_bytes の先頭 4 バイトを結合キーに使う。
# ハッシュ構造そのものが destiny 値の解釈を変える。
key = str(destiny).encode() + bytes(struct_bytes[0:4])
digest = sha256(key)
destiny_value = u32_from_be(digest[0:4]) / 0xFFFFFFFF * 100.0
```

---

## 演算子（計50個）

### 二項演算子（25個）

| # | 名前 | 計算 |
|---|------|------|
| 0 | add | a + b |
| 1 | sub | a - b |
| 2 | mul | a * b |
| 3 | safe_div | b.abs() > 1e-10 なら a/b、さもなくば a |
| 4 | safe_pow | abs(a) ^ ((b%3)+1)、有限でなければ a |
| 5 | safe_mod | b.abs() > 1e-10 なら a%b、さもなくば a |
| 6 | max | max(a, b) |
| 7 | min | min(a, b) |
| 8 | avg | (a+b)/2 |
| 9 | abs_diff | (a-b).abs() |
| 10 | xor | (a.abs() as u64) ^ (b.abs() as u64) |
| 11 | and | (a.abs() as u64) & (b.abs() as u64) |
| 12 | or | (a.abs() as u64) \| (b.abs() as u64) |
| 13 | shl | (a.abs() as u64) << (b.abs() as u64 % 8) |
| 14 | shr | (a.abs() as u64) >> (b.abs() as u64 % 8) |
| 15 | atan2 | a.atan2(b) |
| 16 | hypot | a.hypot(b) |
| 17 | sq_diff | (a-b).powi(2) |
| 18 | sum_sq | a.powi(2) + b.powi(2) |
| 19 | a_mul_inv_b | a * (1.0 - b) |
| 20 | diff_product | (a+b) * (a-b) |
| 21 | copysign | a.abs() * b.signum() |
| 22 | logistic_map | b * a * (1.0 - a) |
| 23 | tent_map | if a < 0.5 { b * a } else { b * (1.0 - a) } |
| 24 | henon_map | 1.0 - b * a.powi(2) |

### 単項演算子（25個）

| # | 名前 | 計算 |
|---|------|------|
| 0 | sin | a.sin() |
| 1 | cos | a.cos() |
| 2 | safe_tan | a.tan()、非有限なら a |
| 3 | asin_sin | a.sin().asin() |
| 4 | acos_cos | a.cos().acos() |
| 5 | atan | a.atan() |
| 6 | safe_sinh | a.abs().min(10.0).sinh() |
| 7 | safe_cosh | a.abs().min(10.0).cosh() |
| 8 | tanh | a.tanh() |
| 9 | log1p_abs | (a.abs() + 1.0).ln() |
| 10 | log2_abs | (a.abs() + 1.0).log2() |
| 11 | log10_abs | (a.abs() + 1.0).log10() |
| 12 | safe_exp | (a % 10.0).exp()、非有限なら a |
| 13 | sqrt_abs | a.abs().sqrt() |
| 14 | abs | a.abs() |
| 15 | negate | -a |
| 16 | reciprocal | a.abs() > 1e-10 なら 1/a、さもなくば a |
| 17 | sq | a.powi(2) |
| 18 | cube | a.powi(3) |
| 19 | floor_mod100 | a.floor() % 100.0 |
| 20 | ceil_mod100 | a.ceil() % 100.0 |
| 21 | sigmoid | 1.0 / (1.0 + (-a).exp())、非有限なら a |
| 22 | self_inhibit | a * (1.0 - a) |
| 23 | degrees_mod360 | a.to_degrees() % 360.0 |
| 24 | sin_abs_scale | a.sin() * a.abs() |

---

## Rustクレート構成

```
pure-gacha/
├── Cargo.toml               ← workspace 定義
├── pyproject.toml           ← maturin プロジェクト（PyPI パッケージ定義）
├── LICENSE-MIT / LICENSE-APACHE
├── README.md
├── gacha-core/              ← Rust クレート（ライブラリ本体）
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs           ← pub use + 公開 API
│   │   ├── pipeline.rs      ← stage1〜stage4 の実装
│   │   ├── operators.rs     ← BINARY_OPS・UNARY_OPS の実装
│   │   └── tree.rs          ← 二分木の構築・実行ロジック
│   └── tests/
│       └── integration.rs
└── gacha-py/                ← PyO3 バインディング crate（cdylib）
    ├── Cargo.toml
    └── src/
        └── lib.rs           ← #[pyclass] / #[pymethods] / #[pymodule]
```

> `pyproject.toml` は **workspace root に置く**。これにより sdist の tarball root と pyproject ディレクトリが一致し、`LICENSE-*` / `README.md` が PyPI の検証を通る正しいパスで配置される。

---

## PyO3 / maturin セットアップ

```toml
# gacha-py/Cargo.toml
[dependencies]
gacha-core = { path = "../gacha-core" }
pyo3 = { version = "0.21", features = ["extension-module", "abi3-py39"] }

[lib]
name = "pure_gacha"
crate-type = ["cdylib"]
```

```toml
# pyproject.toml（workspace root）
[build-system]
requires = ["maturin>=1.5,<2.0"]
build-backend = "maturin"

[project]
name = "pure-gacha"              # PyPI 配布名（ハイフン）

[tool.maturin]
module-name = "pure_gacha"       # Python インポート名（アンダースコア）
manifest-path = "gacha-py/Cargo.toml"  # ビルド対象の crate を workspace 内で指定
features = ["pyo3/extension-module", "pyo3/abi3-py39"]
```

Pythonから見えるAPIは必ずシンプルに保つ：

```python
from pure_gacha import Gacha

gacha = Gacha()
result: float = gacha.pull(destiny=42)
```

**API 契約：**
- `Gacha()` はコンストラクタ引数を取らない
- `pull(destiny: int) -> float` に単一の整数 `destiny` を渡す
- 返り値は `0.0 <= x <= 1.0`
- 複数の「運命変数」を受け取る機能は**提供しない**

---

## 実装上の制約（厳守）

1. **`os.urandom(8)` 相当を必ず使うこと**
   Stage 1 でシステムエントロピーを注入する。`OsRng` を使用。
   同じ `destiny` でも毎回異なる結果が出る可能性がなければ設計違反。

2. **非有限値（NaN・Inf）は必ず default_val にフォールバック**
   `f64::is_finite()` でチェックし、非有限なら `destiny_value`（`destiny` を
   ハッシュした値）に置換。

3. **演算子の順番・インデックスを変えない**
   `(byte >> 1) % 25` のインデックスと演算子の対応は固定。
   変えると乱数の性質が変わる。

4. **destiny マッピングのロジックを変えない**
   `destiny` を `struct_bytes[0..4]` と連結して SHA256 に掛ける部分が
   独自性の核心。この計算方法を変えないこと。

5. **演算子をユーザーに選ばせない**
   全50個は内部に固定。外部から演算子を注入・変更する機能を追加しない。

6. **公開 API を拡張しない**
   `Gacha()` と `pull(destiny)` 以外の API を安易に増やさない。シンプルさを保つ。

---

## テスト方針

### 分布テスト（必須）

```rust
// 1000回実行して各バケット(0.1刻み)が 70〜130 の範囲に収まること
#[test]
fn test_distribution_uniformity() { ... }
```

Pythonプロトタイプの検証済み基準：バケットあたり **86〜123** の範囲。

### Invariantテスト

- `pull(destiny)` の返り値が常に `0.0 <= x <= 1.0` の範囲内であること
- 同じ `destiny` でも OS エントロピーによって異なる値が得られ得ること
- 異なる `destiny` を与えたとき分布が偏らないこと

### Pythonとの数値一致は不要

Stage 1 で `os.urandom()` を使っているため、PythonとRustで完全に同じ値を出すことは不可能で、それで正しい。分布特性が一致していれば合格。

---

## エラーハンドリング

`destiny: i64` は常に有効な値なので、`Gacha::pull` はエラーを返さない。
将来エラー条件を追加する場合は `Result<f64, GachaError>` に戻り値を変更し、
PyO3 経由では `PyValueError` 等にマッピングする。

---

## 依存クレート

```toml
# gacha-core/Cargo.toml
[dependencies]
sha2 = "0.10"        # SHA256
rand = "0.8"         # OsRng
```

PyO3側：
```toml
pyo3 = { version = "0.21", features = ["extension-module"] }
```

---

## 開発フロー

1. `cargo test` が通る状態を常に保つ
2. 変更を加えたら必ず分布テストを実行する
3. 数値の精度が必要な箇所は `f64` を使う（`f32` 禁止）
4. `unsafe` は原則禁止（使う場合は必ずコメントで理由を書く）

---

## 参照ドキュメント

- Pythonプロトタイプ: `prototype/prototype_v1.py`
- PyO3公式: https://pyo3.rs
- maturin公式: https://www.maturin.rs