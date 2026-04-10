use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// A single OHLCV bar representing one time period of market data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bar {
    pub timestamp: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl Bar {
    pub fn new(
        timestamp: DateTime<Utc>,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
        volume: f64,
    ) -> Self {
        Self {
            timestamp,
            open,
            high,
            low,
            close,
            volume,
        }
    }

    /// True Range: max(high-low, |high-prev_close|, |low-prev_close|)
    pub fn true_range(&self, prev_close: f64) -> f64 {
        let hl = self.high - self.low;
        let hc = (self.high - prev_close).abs();
        let lc = (self.low - prev_close).abs();
        hl.max(hc).max(lc)
    }

    /// Typical price: (high + low + close) / 3
    pub fn typical_price(&self) -> f64 {
        (self.high + self.low + self.close) / 3.0
    }
}

impl fmt::Display for Bar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} O:{:.2} H:{:.2} L:{:.2} C:{:.2} V:{:.0}",
            self.timestamp.format("%Y-%m-%d"),
            self.open,
            self.high,
            self.low,
            self.close,
            self.volume
        )
    }
}

/// Parse a datetime string that may be date-only ("2024-01-02") or
/// full datetime ("2024-01-02 09:30:00").
pub fn parse_datetime(s: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    // Try full datetime first, then date-only
    if let Ok(ndt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
        return Ok(ndt.and_utc());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S") {
        return Ok(ndt.and_utc());
    }
    let nd = NaiveDate::parse_from_str(s, "%Y-%m-%d")?;
    Ok(nd
        .and_hms_opt(0, 0, 0)
        .expect("valid HMS")
        .and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_date_only() {
        let dt = parse_datetime("2024-06-15").unwrap();
        assert_eq!(dt.format("%Y-%m-%d").to_string(), "2024-06-15");
    }

    #[test]
    fn test_parse_full_datetime() {
        let dt = parse_datetime("2024-06-15 14:30:00").unwrap();
        assert_eq!(dt.format("%Y-%m-%d %H:%M:%S").to_string(), "2024-06-15 14:30:00");
    }

    #[test]
    fn test_true_range() {
        let bar = Bar::new(
            parse_datetime("2024-01-01").unwrap(),
            100.0, 110.0, 90.0, 105.0, 1000.0,
        );
        // TR = max(110-90, |110-95|, |90-95|) = max(20, 15, 5) = 20
        assert!((bar.true_range(95.0) - 20.0).abs() < 1e-10);
    }

    #[test]
    fn test_typical_price() {
        let bar = Bar::new(
            parse_datetime("2024-01-01").unwrap(),
            100.0, 110.0, 90.0, 105.0, 1000.0,
        );
        let expected = (110.0 + 90.0 + 105.0) / 3.0;
        assert!((bar.typical_price() - expected).abs() < 1e-10);
    }
}
