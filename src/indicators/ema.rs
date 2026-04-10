/// Exponential Moving Average (EMA) indicator.
///
/// Uses the standard smoothing multiplier: `k = 2 / (period + 1)`.
/// The first EMA value is seeded with the SMA of the initial `period` data points.
pub struct Ema {
    period: usize,
    multiplier: f64,
}

impl Ema {
    /// Create a new EMA with the given lookback period.
    ///
    /// # Panics
    /// Panics if `period` is zero.
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "EMA period must be > 0");
        let multiplier = 2.0 / (period as f64 + 1.0);
        Self { period, multiplier }
    }

    /// Compute EMA values for an entire price series.
    ///
    /// Returns a `Vec<Option<f64>>` where the first `period - 1` entries are `None`.
    pub fn calculate(&self, data: &[f64]) -> Vec<Option<f64>> {
        let mut result = Vec::with_capacity(data.len());

        if data.len() < self.period {
            result.resize(data.len(), None);
            return result;
        }

        // Fill initial None entries
        for _ in 0..(self.period - 1) {
            result.push(None);
        }

        // Seed with SMA of first `period` data points
        let sma_seed: f64 = data[..self.period].iter().sum::<f64>() / self.period as f64;
        result.push(Some(sma_seed));

        let mut prev_ema = sma_seed;

        // EMA formula: EMA_t = close * k + EMA_(t-1) * (1 - k)
        for &price in &data[self.period..] {
            let ema = price * self.multiplier + prev_ema * (1.0 - self.multiplier);
            result.push(Some(ema));
            prev_ema = ema;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ema_basic() {
        let prices = vec![22.27, 22.19, 22.08, 22.17, 22.18, 22.13, 22.23, 22.43, 22.24, 22.29];
        let ema = Ema::new(5);
        let result = ema.calculate(&prices);

        assert_eq!(result.len(), 10);
        // First 4 should be None
        for i in 0..4 {
            assert!(result[i].is_none(), "index {} should be None", i);
        }
        // Index 4 = SMA seed
        let sma_seed = (22.27 + 22.19 + 22.08 + 22.17 + 22.18) / 5.0;
        assert!((result[4].unwrap() - sma_seed).abs() < 1e-10);
        // Remaining values should exist
        for i in 5..10 {
            assert!(result[i].is_some(), "index {} should be Some", i);
        }
    }

    #[test]
    fn test_ema_multiplier() {
        let ema = Ema::new(10);
        let expected = 2.0 / 11.0;
        assert!((ema.multiplier - expected).abs() < 1e-10);
    }

    #[test]
    fn test_ema_insufficient_data() {
        let prices = vec![10.0, 11.0];
        let ema = Ema::new(5);
        let result = ema.calculate(&prices);
        assert!(result.iter().all(|v| v.is_none()));
    }
}
