"""
独自ガチャアルゴリズム - Pythonプロトタイプ v1
================================================
設計思想：
  偶然性によって得られた結果だから嬉しい。
  実装者が渡せる情報は整数値のみ（1つ以上）。
  確率の操作は設計上不可能。

4段階パイプライン：
  Stage 1: 複数入力 + OSエントロピー → SHA256ハッシュ
  Stage 2: ハッシュを自己参照的に3分割（h[31]が分割方法を決定）
  Stage 3: 二分木による数式構築・実行
           各入力値はstruct_bytesの異なる位置と組み合わせてハッシュされる
           → 入力とパラメータの対応関係がランダムに決まる（独自性の核心）
  Stage 4: raw値 + h でハッシュして0.0〜1.0に正規化

演算子（計50個）：
  二項演算子 25個（算術・ビット演算・カオス写像 等）
  単項演算子 25個（三角関数・双曲線関数・対数 等）

使用例：
  GachaAlgorithm(42).pull()
  GachaAlgorithm(user_id, weather, temperature).pull()
"""

import hashlib
import math
import os


# ── 二項演算子（25個） ──────────────────────────────────

def safe_div(a, b):
    return a / b if abs(b) > 1e-10 else a

def safe_pow(a, b):
    try:
        result = abs(a) ** ((b % 3) + 1)
        return result if math.isfinite(result) else a
    except:
        return a

def safe_mod(a, b):
    return a % b if abs(b) > 1e-10 else a

def logistic_map(a, b):
    """ロジスティック写像: b * a * (1 - a)"""
    try:
        result = b * a * (1 - a)
        return result if math.isfinite(result) else a
    except:
        return a

def tent_map(a, b):
    """テント写像: x < 0.5 なら b*a、そうでなければ b*(1-a)"""
    try:
        result = b * a if a < 0.5 else b * (1 - a)
        return result if math.isfinite(result) else a
    except:
        return a

def henon_map(a, b):
    """エノン写像（簡略版）: 1 - b * a^2"""
    try:
        result = 1 - b * (a ** 2)
        return result if math.isfinite(result) else a
    except:
        return a

BINARY_OPS = [
    lambda a, b: a + b,
    lambda a, b: a - b,
    lambda a, b: a * b,
    safe_div,
    safe_pow,
    safe_mod,
    lambda a, b: max(a, b),
    lambda a, b: min(a, b),
    lambda a, b: (a + b) / 2,
    lambda a, b: abs(a - b),
    lambda a, b: float(int(abs(a)) ^ int(abs(b))),        # XOR
    lambda a, b: float(int(abs(a)) & int(abs(b))),        # AND
    lambda a, b: float(int(abs(a)) | int(abs(b))),        # OR
    lambda a, b: float(int(abs(a)) << (int(abs(b)) % 8)), # 左シフト
    lambda a, b: float(int(abs(a)) >> (int(abs(b)) % 8)), # 右シフト
    lambda a, b: math.atan2(a, b),
    lambda a, b: math.hypot(a, b),
    lambda a, b: (a - b) ** 2,
    lambda a, b: a ** 2 + b ** 2,
    lambda a, b: a * (1 - b),
    lambda a, b: (a + b) * (a - b),
    lambda a, b: math.copysign(a, b),
    logistic_map,
    tent_map,
    henon_map,
]


# ── 単項演算子（25個） ──────────────────────────────────

def safe_tan(a):
    try:
        result = math.tan(a)
        return result if math.isfinite(result) else a
    except:
        return a

def safe_sinh(a):
    try:
        result = math.sinh(min(abs(a), 10))
        return result if math.isfinite(result) else a
    except:
        return a

def safe_cosh(a):
    try:
        result = math.cosh(min(abs(a), 10))
        return result if math.isfinite(result) else a
    except:
        return a

def safe_exp(a):
    try:
        result = math.exp(a % 10)
        return result if math.isfinite(result) else a
    except:
        return a

def sigmoid(a):
    try:
        result = 1 / (1 + math.exp(-a))
        return result if math.isfinite(result) else a
    except:
        return a

UNARY_OPS = [
    lambda a: math.sin(a),
    lambda a: math.cos(a),
    safe_tan,
    lambda a: math.asin(math.sin(a)),    # sin で正規化してから asin
    lambda a: math.acos(math.cos(a)),    # cos で正規化してから acos
    lambda a: math.atan(a),
    safe_sinh,
    safe_cosh,
    lambda a: math.tanh(a),
    lambda a: math.log(abs(a) + 1),
    lambda a: math.log2(abs(a) + 1),
    lambda a: math.log10(abs(a) + 1),
    safe_exp,
    lambda a: math.sqrt(abs(a)),
    lambda a: abs(a),
    lambda a: -a,
    lambda a: 1 / a if abs(a) > 1e-10 else a,
    lambda a: a ** 2,
    lambda a: a ** 3,
    lambda a: float(math.floor(a) % 100),
    lambda a: float(math.ceil(a) % 100),
    sigmoid,
    lambda a: a * (1 - a),
    lambda a: math.degrees(a) % 360,
    lambda a: math.sin(a) * abs(a),
]


# ── 4段階パイプライン ───────────────────────────────────

def stage1(*inputs) -> bytes:
    """複数の入力値 + OSエントロピー → SHA256（32バイト）"""
    combined = "|".join(str(n) for n in inputs).encode() + os.urandom(8)
    return hashlib.sha256(combined).digest()


def stage2(h: bytes):
    """ハッシュを自己参照的に3分割
    h[31]が残り30バイトの読み方を決定する"""
    meta = h[31]
    a = meta % 28 + 1
    remaining = 29 - a
    b = a + (meta >> 4) % max(remaining, 1) + 1
    return h[0:a], h[a:b], h[b:30]


def stage3(struct_bytes, param_bytes, map_bytes, inputs):
    """複数入力対応の二分木数式構築・実行

    各入力値は struct_bytes の異なる位置と組み合わせてハッシュされる。
    「どの入力がどのバイト位置と組み合わさるか」はハッシュが決定する。
    → 入力とパラメータの対応関係がランダムに決まる（独自性の核心）

    ① struct_bytes → 深さ・各ノードの演算子（単項 or 二項）
    ② param_bytes  → 定数値（0〜100のスケール）
    ③ map_bytes    → 葉がどの入力値か・定数か
    """
    s_idx = [1]
    p_idx = [0]
    m_idx = [0]

    D = (struct_bytes[0] % 3) + 2  # 深さ2〜4

    # 各入力値を struct_bytes の異なる位置と組み合わせて変換
    input_values = []
    for i, val in enumerate(inputs):
        offset = (i * 4) % len(struct_bytes)
        key = str(val).encode() + bytes(struct_bytes[offset:offset+4])
        digest = hashlib.sha256(key).digest()
        input_values.append(int.from_bytes(digest[:4], 'big') / 0xFFFFFFFF * 100)

    default_val = input_values[0] if input_values else 50.0

    def next_leaf():
        if m_idx[0] < len(map_bytes):
            byte = map_bytes[m_idx[0]]
            m_idx[0] += 1
            n_choices = len(input_values)
            choice = byte % (n_choices + 1)
            if choice < n_choices:
                return input_values[choice]  # いずれかの入力値
            else:
                i = p_idx[0] % len(param_bytes)
                j = (p_idx[0] + 1) % len(param_bytes)
                p_idx[0] += 2
                return (param_bytes[i] * 256 + param_bytes[j]) / 65535.0 * 100
        return default_val

    def build(depth):
        if depth == 0:
            return next_leaf()
        byte = struct_bytes[s_idx[0] % len(struct_bytes)]
        s_idx[0] += 1
        try:
            if byte % 2 == 0:  # 二項演算子
                op = BINARY_OPS[(byte >> 1) % len(BINARY_OPS)]
                left  = build(depth - 1)
                right = build(depth - 1)
                result = op(left, right)
            else:              # 単項演算子
                op = UNARY_OPS[(byte >> 1) % len(UNARY_OPS)]
                child = build(depth - 1)
                result = op(child)
            return result if math.isfinite(result) else default_val
        except:
            return default_val

    return build(D)


def stage4(raw: float, h: bytes) -> float:
    """raw値 + h でハッシュして0.0〜1.0に正規化
    同じrawでもhが違えば異なる出力になる"""
    key = f"{raw:.10f}".encode() + h[:8]
    digest = hashlib.sha256(key).digest()
    return int.from_bytes(digest[:4], 'big') / 0xFFFFFFFF


# ── メインクラス ────────────────────────────────────────

class GachaAlgorithm:
    def __init__(self, *inputs):
        """inputs: 実装者が渡す1つ以上の整数（運命変数）

        例:
            GachaAlgorithm(42)
            GachaAlgorithm(user_id, weather, temperature)
        """
        if not inputs:
            raise ValueError("最低1つの入力が必要です")
        self.inputs = inputs

    def pull(self) -> float:
        """0.0〜1.0の値を返す。同じ入力でも毎回異なる可能性がある。"""
        h = stage1(*self.inputs)
        s, p, m = stage2(h)
        raw = stage3(s, p, m, self.inputs)
        return stage4(raw, h)


# ── 動作確認 ────────────────────────────────────────────

if __name__ == "__main__":
    print("=== 単一入力（同じnで3回）===")
    gacha = GachaAlgorithm(42)
    for _ in range(3):
        print(f"  {gacha.pull():.6f}")

    print("\n=== 複数入力 ===")
    gacha_multi = GachaAlgorithm(42, 5, 23)
    for _ in range(3):
        print(f"  {gacha_multi.pull():.6f}")

    print("\n=== 入力の順番が違えば結果も違う ===")
    print(f"  (42, 5): {GachaAlgorithm(42, 5).pull():.6f}")
    print(f"  (5, 42): {GachaAlgorithm(5, 42).pull():.6f}")

    print("\n=== 1000回の分布（複数入力）===")
    results = [GachaAlgorithm(42, 5, 23).pull() for _ in range(1000)]
    buckets = [0] * 10
    for r in results:
        buckets[int(r * 10)] += 1
    for i, count in enumerate(buckets):
        bar = "█" * (count // 5)
        print(f"  {i/10:.1f}〜{(i+1)/10:.1f}: {bar} ({count})")
    print(f"\n  最小値: {min(results):.4f}")
    print(f"  最大値: {max(results):.4f}")
    print(f"  平均値: {sum(results)/len(results):.4f}")
