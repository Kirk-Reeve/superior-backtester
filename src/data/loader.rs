use anyhow::{Context, Result};
use std::path::Path;

use super::bar::{parse_datetime, Bar};

/// Load OHLCV bars from a CSV file.
///
/// Expects columns: Date/datetime, Open, High, Low, Close, Volume.
/// Header row is required. The first column is treated as the timestamp,
/// regardless of its header name.
pub fn load_csv(path: &Path) -> Result<Vec<Bar>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(path)
        .with_context(|| format!("Failed to open CSV file: {}", path.display()))?;

    let mut bars = Vec::new();

    for (i, result) in reader.records().enumerate() {
        let record = result.with_context(|| format!("Failed to parse CSV row {}", i + 1))?;

        if record.len() < 6 {
            anyhow::bail!(
                "Row {} has {} columns, expected at least 6 (Date,Open,High,Low,Close,Volume)",
                i + 1,
                record.len()
            );
        }

        let timestamp = parse_datetime(record[0].trim())
            .with_context(|| format!("Row {}: invalid date '{}'", i + 1, &record[0]))?;

        let open: f64 = record[1]
            .trim()
            .parse()
            .with_context(|| format!("Row {}: invalid open '{}'", i + 1, &record[1]))?;
        let high: f64 = record[2]
            .trim()
            .parse()
            .with_context(|| format!("Row {}: invalid high '{}'", i + 1, &record[2]))?;
        let low: f64 = record[3]
            .trim()
            .parse()
            .with_context(|| format!("Row {}: invalid low '{}'", i + 1, &record[3]))?;
        let close: f64 = record[4]
            .trim()
            .parse()
            .with_context(|| format!("Row {}: invalid close '{}'", i + 1, &record[4]))?;
        let volume: f64 = record[5]
            .trim()
            .parse()
            .with_context(|| format!("Row {}: invalid volume '{}'", i + 1, &record[5]))?;

        bars.push(Bar::new(timestamp, open, high, low, close, volume));
    }

    // Sort chronologically (oldest first) for the engine
    bars.sort_by_key(|b| b.timestamp);

    Ok(bars)
}

/// Write bars to a CSV file (used for caching API responses).
pub fn write_csv(path: &Path, bars: &[Bar]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }

    let mut writer = csv::Writer::from_path(path)
        .with_context(|| format!("Failed to create CSV file: {}", path.display()))?;

    writer.write_record(["Date", "Open", "High", "Low", "Close", "Volume"])?;

    for bar in bars {
        writer.write_record(&[
            bar.timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
            format!("{:.4}", bar.open),
            format!("{:.4}", bar.high),
            format!("{:.4}", bar.low),
            format!("{:.4}", bar.close),
            format!("{:.0}", bar.volume),
        ])?;
    }

    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn create_temp_csv(content: &str) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file.flush().unwrap();
        file
    }

    #[test]
    fn test_load_csv_basic() {
        let csv_content = "Date,Open,High,Low,Close,Volume\n\
                           2024-01-02,185.33,186.10,184.35,185.64,45231000\n\
                           2024-01-03,184.22,185.88,183.10,184.25,38100000\n";
        let file = create_temp_csv(csv_content);
        let bars = load_csv(file.path()).unwrap();
        assert_eq!(bars.len(), 2);
        assert!((bars[0].open - 185.33).abs() < 1e-4);
        assert!((bars[1].close - 184.25).abs() < 1e-4);
    }

    #[test]
    fn test_load_csv_sorts_chronologically() {
        let csv_content = "Date,Open,High,Low,Close,Volume\n\
                           2024-01-05,190.00,191.00,189.00,190.50,30000\n\
                           2024-01-02,185.00,186.00,184.00,185.50,40000\n";
        let file = create_temp_csv(csv_content);
        let bars = load_csv(file.path()).unwrap();
        assert!(bars[0].timestamp < bars[1].timestamp);
    }
}
