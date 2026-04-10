use anyhow::Result;
use std::path::{Path, PathBuf};

use super::bar::Bar;
use super::loader;
use super::twelve_data::TwelveDataClient;

/// Abstraction over data sources — CSV files or the Twelve Data API.
pub enum DataSource {
    /// Load from a local CSV file.
    Csv(PathBuf),
    /// Fetch from Twelve Data API (with automatic caching).
    TwelveData {
        symbols: Vec<String>,
        interval: String,
        force_refresh: bool,
        cache_dir: PathBuf,
    },
}

impl DataSource {
    /// Create a CSV data source from a file path.
    pub fn csv(path: impl Into<PathBuf>) -> Self {
        Self::Csv(path.into())
    }

    /// Create a Twelve Data API data source.
    pub fn twelve_data(
        symbols: Vec<String>,
        interval: String,
        force_refresh: bool,
        cache_dir: impl Into<PathBuf>,
    ) -> Self {
        Self::TwelveData {
            symbols,
            interval,
            force_refresh,
            cache_dir: cache_dir.into(),
        }
    }

    /// Load bars from this data source. Returns (symbol_name, bars) pairs.
    pub async fn load(&self) -> Result<Vec<(String, Vec<Bar>)>> {
        match self {
            Self::Csv(path) => {
                let symbol = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                let bars = loader::load_csv(path)?;
                Ok(vec![(symbol, bars)])
            }
            Self::TwelveData {
                symbols,
                interval,
                force_refresh,
                cache_dir,
            } => {
                let client = TwelveDataClient::from_env(cache_dir)?;
                client
                    .fetch_many(symbols, interval, *force_refresh)
                    .await
            }
        }
    }
}
