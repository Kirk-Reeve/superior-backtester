/// Relative Strength Index (RSI) indicator.
///
/// Uses the Wilder smoothing method (exponential moving average of gains/losses).
/// RSI = 100 - 100 / (1 + RS), where RS = avg_gain / avg_loss.
pub struct Rsi {
    period: usize,
}

impl Rsi {
    /// Create a new RSI with the given lookback period (commonly 14).
    ///
    /// # Panics
    /// Panics if `period` is zero.
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "RSI period must be > 0");
        Self { period }
    }

    /// Compute RSI values for an entire price series.
    ///
    /// Returns a `Vec<Option<f64>>` where the first `period` entries are `None`.
    pub fn calculate(&self, data: &[f64]) -> Vec<Option<f64>> {
        let len = data.len();
        let mut result = Vec::with_capacity(len);

        if len <= self.period {
            result.resize(len, None);
            return result;
        }

        // First entry has no change
        result.push(None);

        // Compute initial average gain and average loss
        let mut avg_gain = 0.0;
        let mut avg_loss = 0.0;

        for i in 1..=self.period {
            let change = data[i] - data[i - 1];
            if change > 0.0 {
                avg_gain += change;
            } else {
                avg_loss += change.abs();
            }
            result.push(None);
        }

        avg_gain /= self.period as f64;
        avg_loss /= self.period as f64;

        // Replace the last None with the first RSI value
        let first_rsi = if avg_loss < 1e-14 {
            100.0
        } else {
            100.0 - 100.0 / (1.0 + avg_gain / avg_loss)
        };
        if let Some(last) = result.last_mut() {
            *last = Some(first_rsi);
        }

        // Wilder smoothing for remaining values
        let period_f = self.period as f64;
        for i in (self.period + 1)..len {
            let change = data[i] - data[i - 1];
            let (gain, loss) = if change > 0.0 {
                (change, 0.0)
            } else {
                (0.0, change.abs())
            };

            avg_gain = (avg_gain * (period_f - 1.0) + gain) / period_f;
            avg_loss = (avg_loss * (period_f - 1.0) + loss) / period_f;

            let rsi = if avg_loss < 1e-14 {
                100.0
            } else {
                100.0 - 100.0 / (1.0 + avg_gain / avg_loss)
            };
            result.push(Some(rsi));
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rsi_range() {
        let prices: Vec<f64> = (0..50).map(|i| 100.0 + (i as f64 * 0.5).sin() * 10.0).collect();
        let rsi = Rsi::new(14);
        let result = rsi.calculate(&prices);

        for val in result.iter().flatten() {
            assert!(*val >= 0.0 && *val <= 100.0, "RSI out of range: {}", val);
        }
    }

    #[test]
    fn test_rsi_all_gains() {
        let prices: Vec<f64> = (0..20).map(|i| 100.0 + i as f64).collect();
        let rsi = Rsi::new(14);
        let result = rsi.calculate(&prices);

        // With all positive changes, RSI should be 100
        for val in result.iter().skip(14).flatten() {
            assert!((*val - 100.0).abs() < 1e-6, "Expected RSI=100, got {}", val);
        }
    }

    #[test]
    fn test_rsi_all_losses() {
        let prices: Vec<f64> = (0..20).map(|i| 200.0 - i as f64).collect();
        let rsi = Rsi::new(14);
        let result = rsi.calculate(&prices);

        // With all negative changes, RSI should be 0
        for val in result.iter().skip(14).flatten() {
            assert!(val.abs() < 1e-6, "Expected RSI=0, got {}", val);
        }
    }

    #[test]
    fn test_rsi_insufficient_data() {
        let prices = vec![10.0, 11.0, 12.0];
        let rsi = Rsi::new(14);
        let result = rsi.calculate(&prices);
        assert!(result.iter().all(|v| v.is_none()));
    }
}
