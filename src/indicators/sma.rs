/// Simple Moving Average (SMA) indicator.
///
/// Computes the arithmetic mean of the last `period` data points.
/// Returns `None` for indices where insufficient data exists.
pub struct Sma {
    period: usize,
}

impl Sma {
    /// Create a new SMA with the given lookback period.
    ///
    /// # Panics
    /// Panics if `period` is zero.
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "SMA period must be > 0");
        Self { period }
    }

    /// Compute SMA values for an entire price series.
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

        // Compute initial window sum
        let mut window_sum: f64 = data[..self.period].iter().sum();
        result.push(Some(window_sum / self.period as f64));

        // Slide the window forward, adding and subtracting one element at a time
        for i in self.period..data.len() {
            window_sum += data[i] - data[i - self.period];
            result.push(Some(window_sum / self.period as f64));
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sma_basic() {
        let prices = vec![10.0, 11.0, 12.0, 13.0, 14.0];
        let sma = Sma::new(3);
        let result = sma.calculate(&prices);

        assert_eq!(result.len(), 5);
        assert!(result[0].is_none());
        assert!(result[1].is_none());
        assert!((result[2].unwrap() - 11.0).abs() < 1e-10);
        assert!((result[3].unwrap() - 12.0).abs() < 1e-10);
        assert!((result[4].unwrap() - 13.0).abs() < 1e-10);
    }

    #[test]
    fn test_sma_insufficient_data() {
        let prices = vec![10.0, 11.0];
        let sma = Sma::new(5);
        let result = sma.calculate(&prices);
        assert!(result.iter().all(|v| v.is_none()));
    }

    #[test]
    fn test_sma_period_one() {
        let prices = vec![5.0, 10.0, 15.0];
        let sma = Sma::new(1);
        let result = sma.calculate(&prices);
        assert!((result[0].unwrap() - 5.0).abs() < 1e-10);
        assert!((result[1].unwrap() - 10.0).abs() < 1e-10);
        assert!((result[2].unwrap() - 15.0).abs() < 1e-10);
    }

    #[test]
    #[should_panic]
    fn test_sma_zero_period() {
        Sma::new(0);
    }
}
