//! PyO3 バインディング — `pure_gacha` Python モジュールを提供する。
//!
//! ```python
//! from pure_gacha import Gacha
//!
//! gacha = Gacha()
//! gacha.pull(destiny=42)
//! ```

use gacha_core::Gacha as CoreGacha;
use pyo3::prelude::*;

/// Python 側の `Gacha` クラス。
#[pyclass(name = "Gacha", module = "pure_gacha")]
struct Gacha {
    inner: CoreGacha,
}

#[pymethods]
impl Gacha {
    #[new]
    fn new() -> Self {
        Self {
            inner: CoreGacha::new(),
        }
    }

    /// `destiny` を元に 0.0〜1.0 の浮動小数値を 1 つ引く。
    #[pyo3(signature = (destiny))]
    fn pull(&self, destiny: i64) -> f64 {
        self.inner.pull(destiny)
    }

    fn __repr__(&self) -> &'static str {
        "Gacha()"
    }
}

#[pymodule]
fn pure_gacha(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Gacha>()?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
