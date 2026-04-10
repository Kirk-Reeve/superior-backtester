use super::sma::Sma;

/// Bollinger Bands output for a single bar.
#[derive(Debug, Clone, Copy)]
pub struct BollingerOutput {
    /// Middle band (SMA).
    pub middle: f64,
    /// Upper band: middle + num_std_dev * stdev.
    pub upper: f64,
    /// Lower band: middle - num_std_dev * stdev.
    pub lower: f64,
    /// Bandwidth: (upper - lower) / middle.
    pub bandwidth: f64,
    /// %B: (price - lower) / (upper - lower).
    pub percent_b: f64,
}

/// Bollinger Bands indicator.
///
/// Plots bands at a specified number of standard deviations above and below the SMA.
pub struct Bollinger {
    period: usize,
    num_std_dev: f64,
}

impl Bollinger {
    /// Create new Bollinger Bands with the given period and standard deviation multiplier.
    ///
    /// # Panics
    /// Panics if `period` is zero or `num_std_dev` is non-positive.
    pub fn new(period: usize, num_std_dev: f64) -> Self {
        assert!(period > 0, "Bollinger period must be > 0");
        assert!(num_std_dev > 0.0, "num_std_dev must be > 0");
        Self {
            period,
            num_std_dev,
        }
    }

    /// Create Bollinger Bands with standard parameters (20, 2.0).
    pub fn default_params() -> Self {
        Self::new(20, 2.0)
    }

    /// Compute Bollinger Bands for an entire price series.
    ///
    /// Returns `Vec<Option<BollingerOutput>>` where the first `period - 1` entries are `None`.
    pub fn calculate(&self, data: &[f64]) -> Vec<Option<BollingerOutput>> {
        let sma_values = Sma::new(self.period).calculate(data);
        let mut result = Vec::with_capacity(data.len());

        for (i, sma_opt) in sma_values.iter().enumerate() {
            match sma_opt {
                None => result.push(None),
                Some(middle) => {
                    // Compute population standard deviation over the window
                    let start = i + 1 - self.period;
                    let window = &data[start..=i];
                    let variance: f64 = window
                        .iter()
                        .map(|x| (x - middle).powi(2))
                        .sum::<f64>()
                        / self.period as f64;
                    let stdev = variance.sqrt();

                    let upper = middle + self.num_std_dev * stdev;
                    let lower = middle - self.num_std_dev * stdev;
                    let bandwidth = if middle.abs() > 1e-14 {
                        (upper - lower) / middle
                    } else {
                        0.0
                    };
                    let band_width = upper - lower;
                    let percent_b = if band_width.abs() > 1e-14 {
                        (data[i] - lower) / band_width
                    } else {
                        0.5
                    };

                    result.push(Some(BollingerOutput {
                        middle: *middle,
                        upper,
                        lower,
                        bandwidth,
                        percent_b,
                    }));
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bollinger_band_ordering() {
        let prices: Vec<f64> = (0..30).map(|i| 100.0 + (i as f64 * 0.3).sin() * 5.0).collect();
        let bb = Bollinger::default_params();
        let result = bb.calculate(&prices);

        for output in result.iter().flatten() {
            assert!(
                output.lower <= output.middle && output.middle <= output.upper,
                "Bands out of order: L={}, M={}, U={}",
                output.lower,
                output.middle,
                output.upper
            );
        }
    }

    #[test]
    fn test_bollinger_constant_price() {
        let prices = vec![50.0; 25];
        let bb = Bollinger::new(20, 2.0);
        let result = bb.calculate(&prices);

        for output in result.iter().flatten() {
            // With constant price, stdev=0, so upper==middle==lower
            assert!((output.upper - output.middle).abs() < 1e-10);
            assert!((output.lower - output.middle).abs() < 1e-10);
        }
    }

    #[test]
    fn test_bollinger_percent_b_range() {
        let prices: Vec<f64> = (0..40).map(|i| 100.0 + (i as f64 * 0.2).sin() * 10.0).collect();
        let bb = Bollinger::default_params();
        let result = bb.calculate(&prices);

        // %B can be outside [0,1] but should be finite
        for output in result.iter().flatten() {
            assert!(output.percent_b.is_finite());
        }
    }
}
