use super::ema::Ema;

/// MACD (Moving Average Convergence Divergence) output for a single bar.
#[derive(Debug, Clone, Copy)]
pub struct MacdOutput {
    /// MACD line: fast EMA - slow EMA.
    pub macd_line: f64,
    /// Signal line: EMA of the MACD line.
    pub signal_line: f64,
    /// Histogram: MACD line - signal line.
    pub histogram: f64,
}

/// MACD indicator with configurable fast, slow, and signal periods.
///
/// Default parameters: fast=12, slow=26, signal=9.
pub struct Macd {
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
}

impl Macd {
    /// Create a new MACD with the given periods.
    ///
    /// # Panics
    /// Panics if `fast_period >= slow_period` or any period is zero.
    pub fn new(fast_period: usize, slow_period: usize, signal_period: usize) -> Self {
        assert!(fast_period > 0, "MACD fast period must be > 0");
        assert!(slow_period > 0, "MACD slow period must be > 0");
        assert!(signal_period > 0, "MACD signal period must be > 0");
        assert!(
            fast_period < slow_period,
            "MACD fast period ({}) must be < slow period ({})",
            fast_period,
            slow_period
        );
        Self {
            fast_period,
            slow_period,
            signal_period,
        }
    }

    /// Create a MACD with standard parameters (12, 26, 9).
    pub fn default_params() -> Self {
        Self::new(12, 26, 9)
    }

    /// Compute MACD values for an entire price series.
    ///
    /// Returns `Vec<Option<MacdOutput>>`. Values are `None` until enough
    /// data exists for both the slow EMA and the signal EMA.
    pub fn calculate(&self, data: &[f64]) -> Vec<Option<MacdOutput>> {
        let fast_ema = Ema::new(self.fast_period).calculate(data);
        let slow_ema = Ema::new(self.slow_period).calculate(data);

        // Compute raw MACD line where both EMAs are available
        let macd_line: Vec<Option<f64>> = fast_ema
            .iter()
            .zip(slow_ema.iter())
            .map(|(f, s)| match (f, s) {
                (Some(fv), Some(sv)) => Some(fv - sv),
                _ => None,
            })
            .collect();

        // Collect non-None MACD values for signal line calculation
        let macd_values: Vec<f64> = macd_line.iter().filter_map(|v| *v).collect();

        // Compute signal line as EMA of MACD values
        let signal_ema = Ema::new(self.signal_period).calculate(&macd_values);

        // Map signal values back to the full-length output
        let mut result = Vec::with_capacity(data.len());
        let mut macd_idx = 0;

        for macd_val in &macd_line {
            match macd_val {
                Some(ml) => {
                    let output = signal_ema.get(macd_idx).and_then(|s| {
                        s.map(|sl| MacdOutput {
                            macd_line: *ml,
                            signal_line: sl,
                            histogram: *ml - sl,
                        })
                    });
                    result.push(output);
                    macd_idx += 1;
                }
                None => result.push(None),
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macd_output_length() {
        let prices: Vec<f64> = (0..50).map(|i| 100.0 + i as f64 * 0.5).collect();
        let macd = Macd::default_params();
        let result = macd.calculate(&prices);
        assert_eq!(result.len(), 50);
    }

    #[test]
    fn test_macd_initial_none() {
        let prices: Vec<f64> = (0..50).map(|i| 100.0 + i as f64 * 0.5).collect();
        let macd = Macd::default_params();
        let result = macd.calculate(&prices);

        // The first slow_period-1 values should be None
        for val in result.iter().take(25) {
            assert!(val.is_none());
        }
    }

    #[test]
    fn test_macd_histogram_consistency() {
        let prices: Vec<f64> = (0..100).map(|i| 100.0 + (i as f64 * 0.1).sin() * 20.0).collect();
        let macd = Macd::default_params();
        let result = macd.calculate(&prices);

        for output in result.iter().flatten() {
            let expected_hist = output.macd_line - output.signal_line;
            assert!(
                (output.histogram - expected_hist).abs() < 1e-10,
                "Histogram mismatch"
            );
        }
    }

    #[test]
    #[should_panic]
    fn test_macd_invalid_periods() {
        Macd::new(26, 12, 9); // fast > slow should panic
    }
}
