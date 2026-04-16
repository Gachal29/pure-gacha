//! 50 固定演算子（二項 25 + 単項 25）
//!
//! 演算子の順序・インデックスは Python プロトタイプと厳密に一致させる必要がある。
//! 変更するとハッシュから選ばれる演算子の分布が変わり、独自性が崩れる。

pub type BinaryOp = fn(f64, f64) -> f64;
pub type UnaryOp = fn(f64) -> f64;

// ── 二項演算子（25 個） ─────────────────────────────────────────

fn bin_add(a: f64, b: f64) -> f64 {
    a + b
}
fn bin_sub(a: f64, b: f64) -> f64 {
    a - b
}
fn bin_mul(a: f64, b: f64) -> f64 {
    a * b
}

fn safe_div(a: f64, b: f64) -> f64 {
    if b.abs() > 1e-10 {
        a / b
    } else {
        a
    }
}

fn safe_pow(a: f64, b: f64) -> f64 {
    let exp = ((b % 3.0) + 1.0) as i32;
    let result = a.abs().powi(exp);
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn safe_mod(a: f64, b: f64) -> f64 {
    if b.abs() > 1e-10 {
        a % b
    } else {
        a
    }
}

fn bin_max(a: f64, b: f64) -> f64 {
    a.max(b)
}
fn bin_min(a: f64, b: f64) -> f64 {
    a.min(b)
}
fn bin_avg(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}
fn bin_abs_diff(a: f64, b: f64) -> f64 {
    (a - b).abs()
}

fn bin_xor(a: f64, b: f64) -> f64 {
    ((a.abs() as u64) ^ (b.abs() as u64)) as f64
}
fn bin_and(a: f64, b: f64) -> f64 {
    ((a.abs() as u64) & (b.abs() as u64)) as f64
}
fn bin_or(a: f64, b: f64) -> f64 {
    ((a.abs() as u64) | (b.abs() as u64)) as f64
}
fn bin_shl(a: f64, b: f64) -> f64 {
    let shift = ((b.abs() as u64) % 8) as u32;
    ((a.abs() as u64).wrapping_shl(shift)) as f64
}
fn bin_shr(a: f64, b: f64) -> f64 {
    let shift = ((b.abs() as u64) % 8) as u32;
    ((a.abs() as u64).wrapping_shr(shift)) as f64
}

fn bin_atan2(a: f64, b: f64) -> f64 {
    a.atan2(b)
}
fn bin_hypot(a: f64, b: f64) -> f64 {
    a.hypot(b)
}
fn bin_sq_diff(a: f64, b: f64) -> f64 {
    (a - b).powi(2)
}
fn bin_sum_sq(a: f64, b: f64) -> f64 {
    a.powi(2) + b.powi(2)
}
fn bin_a_mul_inv_b(a: f64, b: f64) -> f64 {
    a * (1.0 - b)
}
fn bin_diff_product(a: f64, b: f64) -> f64 {
    (a + b) * (a - b)
}
fn bin_copysign(a: f64, b: f64) -> f64 {
    a.abs() * b.signum()
}

fn logistic_map(a: f64, b: f64) -> f64 {
    let result = b * a * (1.0 - a);
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn tent_map(a: f64, b: f64) -> f64 {
    let result = if a < 0.5 { b * a } else { b * (1.0 - a) };
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn henon_map(a: f64, b: f64) -> f64 {
    let result = 1.0 - b * a.powi(2);
    if result.is_finite() {
        result
    } else {
        a
    }
}

/// 二項演算子テーブル（25 個）— インデックスは不変。
pub const BINARY_OPS: [BinaryOp; 25] = [
    bin_add,
    bin_sub,
    bin_mul,
    safe_div,
    safe_pow,
    safe_mod,
    bin_max,
    bin_min,
    bin_avg,
    bin_abs_diff,
    bin_xor,
    bin_and,
    bin_or,
    bin_shl,
    bin_shr,
    bin_atan2,
    bin_hypot,
    bin_sq_diff,
    bin_sum_sq,
    bin_a_mul_inv_b,
    bin_diff_product,
    bin_copysign,
    logistic_map,
    tent_map,
    henon_map,
];

// ── 単項演算子（25 個） ─────────────────────────────────────────

fn un_sin(a: f64) -> f64 {
    a.sin()
}
fn un_cos(a: f64) -> f64 {
    a.cos()
}

fn safe_tan(a: f64) -> f64 {
    let result = a.tan();
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn un_asin_sin(a: f64) -> f64 {
    a.sin().asin()
}
fn un_acos_cos(a: f64) -> f64 {
    a.cos().acos()
}
fn un_atan(a: f64) -> f64 {
    a.atan()
}

fn safe_sinh(a: f64) -> f64 {
    let result = a.abs().min(10.0).sinh();
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn safe_cosh(a: f64) -> f64 {
    let result = a.abs().min(10.0).cosh();
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn un_tanh(a: f64) -> f64 {
    a.tanh()
}
fn un_log1p_abs(a: f64) -> f64 {
    (a.abs() + 1.0).ln()
}
fn un_log2_abs(a: f64) -> f64 {
    (a.abs() + 1.0).log2()
}
fn un_log10_abs(a: f64) -> f64 {
    (a.abs() + 1.0).log10()
}

fn safe_exp(a: f64) -> f64 {
    let result = (a % 10.0).exp();
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn un_sqrt_abs(a: f64) -> f64 {
    a.abs().sqrt()
}
fn un_abs(a: f64) -> f64 {
    a.abs()
}
fn un_negate(a: f64) -> f64 {
    -a
}

fn un_reciprocal(a: f64) -> f64 {
    if a.abs() > 1e-10 {
        1.0 / a
    } else {
        a
    }
}

fn un_sq(a: f64) -> f64 {
    a.powi(2)
}
fn un_cube(a: f64) -> f64 {
    a.powi(3)
}
fn un_floor_mod100(a: f64) -> f64 {
    a.floor() % 100.0
}
fn un_ceil_mod100(a: f64) -> f64 {
    a.ceil() % 100.0
}

fn sigmoid(a: f64) -> f64 {
    let result = 1.0 / (1.0 + (-a).exp());
    if result.is_finite() {
        result
    } else {
        a
    }
}

fn un_self_inhibit(a: f64) -> f64 {
    a * (1.0 - a)
}
fn un_degrees_mod360(a: f64) -> f64 {
    a.to_degrees() % 360.0
}
fn un_sin_abs_scale(a: f64) -> f64 {
    a.sin() * a.abs()
}

/// 単項演算子テーブル（25 個）— インデックスは不変。
pub const UNARY_OPS: [UnaryOp; 25] = [
    un_sin,
    un_cos,
    safe_tan,
    un_asin_sin,
    un_acos_cos,
    un_atan,
    safe_sinh,
    safe_cosh,
    un_tanh,
    un_log1p_abs,
    un_log2_abs,
    un_log10_abs,
    safe_exp,
    un_sqrt_abs,
    un_abs,
    un_negate,
    un_reciprocal,
    un_sq,
    un_cube,
    un_floor_mod100,
    un_ceil_mod100,
    sigmoid,
    un_self_inhibit,
    un_degrees_mod360,
    un_sin_abs_scale,
];
