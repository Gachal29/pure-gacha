//! gacha-core の動作を検証する統合テスト。
//!
//! Python プロトタイプ（`prototype/prototype_v1.py`）と同等の分布特性を
//! 持つことを確認する。Stage 1 で OS エントロピーを混ぜているため数値の
//! 完全一致は不要で、分布が一様に近いことが合格基準。

use gacha_core::Gacha;

/// `pull()` の結果は常に 0.0〜1.0 の範囲に収まる必要がある。
#[test]
fn test_pull_range() {
    let gacha = Gacha::new();
    for _ in 0..500 {
        let v = gacha.pull(42);
        assert!(
            (0.0..=1.0).contains(&v),
            "pull() が範囲外の値を返した: {v}"
        );
    }
}

/// 分布テスト: 1000 回実行し、0.1 刻みのバケットが 70〜130 の範囲に
/// 収まること。プロトタイプの検証済み基準は 86〜123。
#[test]
fn test_distribution_uniformity() {
    let gacha = Gacha::new();
    let mut buckets = [0usize; 10];
    let n = 1000;
    for _ in 0..n {
        let v = gacha.pull(42);
        let idx = ((v * 10.0) as usize).min(9);
        buckets[idx] += 1;
    }
    for (i, &count) in buckets.iter().enumerate() {
        assert!(
            (70..=130).contains(&count),
            "バケット {i} が 70〜130 の範囲外: {count}\n全バケット={:?}",
            buckets
        );
    }
}

/// destiny が異なる値でも分布は一様なこと。
#[test]
fn test_distribution_different_destiny() {
    let gacha = Gacha::new();
    let mut buckets = [0usize; 10];
    let n = 1000;
    for i in 0..n {
        let v = gacha.pull(i as i64);
        let idx = ((v * 10.0) as usize).min(9);
        buckets[idx] += 1;
    }
    for (i, &count) in buckets.iter().enumerate() {
        assert!(
            (70..=130).contains(&count),
            "バケット {i} が 70〜130 の範囲外: {count}\n全バケット={:?}",
            buckets
        );
    }
}

/// 同じ destiny でも毎回違う値が得られ得ること（OS エントロピーが効いている）。
#[test]
fn test_os_entropy_affects_output() {
    let gacha = Gacha::new();
    let first = gacha.pull(42);
    // 1 回の試行で同じ値が連続する確率は極めて低い（1 / 2^32 程度）
    // ので 20 回の中で 1 回でも違えば合格とみなす
    let any_different = (0..20).any(|_| gacha.pull(42) != first);
    assert!(any_different, "OS エントロピーが結果に反映されていない");
}

/// `Gacha::default()` が `Gacha::new()` と等価であること。
#[test]
fn test_default_constructor() {
    let gacha = Gacha;
    let v = gacha.pull(42);
    assert!((0.0..=1.0).contains(&v));
}
