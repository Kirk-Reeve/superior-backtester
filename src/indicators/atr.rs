use crate::data::bar::Bar;

/// Average True Range (ATR) indicator.
///
/// Measures market volatility using the Wilder smoothing method.
pub struct Atr {
    period: usize,
}

impl Atr {
    /// Create a new ATR with the given lookback period (commonly 14).
    ///
    /// # Panics
    /// Panics if `period` is zero.
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "ATR period must be > 0");
        Self { period }
    }

    /// Compute ATR values for a bar series.
    ///
    /// Returns `Vec<Option<f64>>` where the first `period` entries are `None`.
    pub fn calculate(&self, bars: &[Bar]) -> Vec<Option<f64>> {
        let len = bars.len();
        let mut result = Vec::with_capacity(len);

        if len <= self.period {
            result.resize(len, None);
            return result;
        }

        // First bar has no true range reference
        result.push(None);

        // Compute initial ATR as SMA of first `period` true ranges
        let mut tr_sum = 0.0;
        for i in 1..=self.period {
            tr_sum += bars[i].true_range(bars[i - 1].close);
            result.push(None);
        }

        let mut atr = tr_sum / self.period as f64;

        // Replace last None with first ATR value
        if let Some(last) = result.last_mut() {
            *last = Some(atr);
        }

        // Wilder smoothing for remaining values
        let period_f = self.period as f64;
        for i in (self.period + 1)..len {
            let tr = bars[i].true_range(bars[i - 1].close);
            atr = (atr * (period_f - 1.0) + tr) / period_f;
            result.push(Some(atr));
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::bar::parse_datetime;

    fn make_bar(close: f64, high: f64, low: f64) -> Bar {
        Bar::new(
            parse_datetime("2024-01-01").unwrap(),
            close, high, low, close, 1000.0,
        )
    }

    #[test]
    fn test_atr_positive() {
        let bars: Vec<Bar> = (0..20)
            .map(|i| {
                let base = 100.0 + i as f64;
                make_bar(base, base + 2.0, base - 1.0)
            })
            .collect();
        let atr = Atr::new(14);
        let result = atr.calculate(&bars);

        for val in result.iter().skip(14).flatten() {
            assert!(*val > 0.0, "ATR should be positive, got {}", val);
        }
    }

    #[test]
    fn test_atr_length() {
        let bars: Vec<Bar> = (0..30)
            .map(|i| make_bar(100.0 + i as f64, 102.0 + i as f64, 98.0 + i as f64))
            .collect();
        let atr = Atr::new(14);
        let result = atr.calculate(&bars);
        assert_eq!(result.len(), 30);
    }
}
