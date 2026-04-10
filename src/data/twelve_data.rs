use anyhow::{bail, Context, Result};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::bar::Bar;
use super::loader;

const BASE_URL: &str = "https://api.twelvedata.com/time_series";
/// Basic 8 plan: 8 req/min → minimum 7.5s between requests
const MIN_REQUEST_INTERVAL: Duration = Duration::from_millis(7500);
const MAX_OUTPUT_SIZE: u32 = 5000;

/// Response from the Twelve Data `/time_series` endpoint.
#[derive(Debug, Deserialize)]
struct TimeSeriesResponse {
    #[serde(default)]
    meta: Option<Meta>,
    #[serde(default)]
    values: Option<Vec<DataPoint>>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Meta {
    #[allow(dead_code)]
    symbol: String,
}

#[derive(Debug, Deserialize)]
struct DataPoint {
    datetime: String,
    open: String,
    high: String,
    low: String,
    close: String,
    volume: String,
}

/// Client for the Twelve Data API with rate limiting and local CSV caching.
pub struct TwelveDataClient {
    api_key: String,
    cache_dir: PathBuf,
    client: reqwest::Client,
}

impl TwelveDataClient {
    /// Create a new client. Reads `TWELVE_DATA_API_KEY` from the environment.
    pub fn from_env(cache_dir: &Path) -> Result<Self> {
        let api_key = std::env::var("TWELVE_DATA_API_KEY")
            .context("TWELVE_DATA_API_KEY environment variable not set. Copy .env.example to .env and add your key.")?;

        if api_key.is_empty() || api_key == "your_api_key_here" {
            bail!("TWELVE_DATA_API_KEY is not configured. Set it in your .env file.");
        }

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            api_key,
            cache_dir: cache_dir.to_path_buf(),
            client,
        })
    }

    /// Fetch OHLCV bars for a symbol. Returns cached data if available,
    /// otherwise fetches from the API and caches locally.
    pub async fn fetch(
        &self,
        symbol: &str,
        interval: &str,
        force_refresh: bool,
    ) -> Result<Vec<Bar>> {
        let cache_path = self.cache_path(symbol, interval);

        // Use cache if available and not forcing refresh
        if !force_refresh && cache_path.exists() {
            eprintln!(
                "  Using cached data: {}",
                cache_path.display()
            );
            return loader::load_csv(&cache_path);
        }

        eprintln!(
            "  Fetching {} ({}) from Twelve Data API...",
            symbol, interval
        );

        let bars = self.fetch_from_api(symbol, interval).await?;

        // Cache to local CSV for future runs
        loader::write_csv(&cache_path, &bars)
            .with_context(|| format!("Failed to cache data to {}", cache_path.display()))?;

        eprintln!(
            "  Cached {} bars to {}",
            bars.len(),
            cache_path.display()
        );

        Ok(bars)
    }

    /// Fetch multiple symbols with rate limiting between requests.
    pub async fn fetch_many(
        &self,
        symbols: &[String],
        interval: &str,
        force_refresh: bool,
    ) -> Result<Vec<(String, Vec<Bar>)>> {
        let mut results = Vec::with_capacity(symbols.len());

        for (i, symbol) in symbols.iter().enumerate() {
            // Rate-limit between API calls (skip for cached results)
            if i > 0 {
                let cache_path = self.cache_path(symbol, interval);
                if force_refresh || !cache_path.exists() {
                    eprintln!(
                        "  Rate limiting: waiting {:.1}s...",
                        MIN_REQUEST_INTERVAL.as_secs_f64()
                    );
                    tokio::time::sleep(MIN_REQUEST_INTERVAL).await;
                }
            }

            let bars = self.fetch(symbol, interval, force_refresh).await?;
            results.push((symbol.clone(), bars));
        }

        Ok(results)
    }

    /// Build the local cache file path for a symbol+interval combination.
    fn cache_path(&self, symbol: &str, interval: &str) -> PathBuf {
        // Sanitize symbol for filesystem (e.g., "BTC/USD" → "BTC_USD")
        let safe_symbol = symbol.replace('/', "_");
        self.cache_dir
            .join(format!("{}_{}.csv", safe_symbol, interval))
    }

    /// Perform the actual HTTP request to the Twelve Data API.
    async fn fetch_from_api(&self, symbol: &str, interval: &str) -> Result<Vec<Bar>> {
        let response = self
            .client
            .get(BASE_URL)
            .query(&[
                ("symbol", symbol),
                ("interval", interval),
                ("outputsize", &MAX_OUTPUT_SIZE.to_string()),
                ("apikey", &self.api_key),
                ("format", "JSON"),
                ("timezone", "UTC"),
            ])
            .send()
            .await
            .with_context(|| format!("HTTP request failed for symbol '{}'", symbol))?;

        let status = response.status();
        if !status.is_success() {
            bail!(
                "Twelve Data API returned HTTP {}: {}",
                status,
                response.text().await.unwrap_or_default()
            );
        }

        let body: TimeSeriesResponse = response
            .json()
            .await
            .context("Failed to parse Twelve Data API response")?;

        // Check for API-level errors (returned as 200 with error status in body)
        if let Some(ref api_status) = body.status {
            if api_status == "error" {
                bail!(
                    "Twelve Data API error: {}",
                    body.message
                        .unwrap_or_else(|| "Unknown error".to_string())
                );
            }
        }

        let data_points = body.values.unwrap_or_default();
        if data_points.is_empty() {
            bail!("No data returned for symbol '{}' at interval '{}'", symbol, interval);
        }

        let mut bars = Vec::with_capacity(data_points.len());
        for dp in &data_points {
            let timestamp = parse_twelve_data_datetime(&dp.datetime)?;
            let open: f64 = dp.open.parse().with_context(|| {
                format!("Invalid open value '{}' for {}", dp.open, symbol)
            })?;
            let high: f64 = dp.high.parse().with_context(|| {
                format!("Invalid high value '{}' for {}", dp.high, symbol)
            })?;
            let low: f64 = dp.low.parse().with_context(|| {
                format!("Invalid low value '{}' for {}", dp.low, symbol)
            })?;
            let close: f64 = dp.close.parse().with_context(|| {
                format!("Invalid close value '{}' for {}", dp.close, symbol)
            })?;
            let volume: f64 = dp.volume.parse().unwrap_or(0.0);

            bars.push(Bar::new(timestamp, open, high, low, close, volume));
        }

        // API returns newest first; sort chronologically (oldest first)
        bars.sort_by_key(|b| b.timestamp);

        Ok(bars)
    }
}

/// Parse datetime strings from Twelve Data (either "2024-01-02" or "2024-01-02 09:30:00").
fn parse_twelve_data_datetime(s: &str) -> Result<DateTime<Utc>> {
    super::bar::parse_datetime(s)
        .map_err(|e| anyhow::anyhow!("Failed to parse Twelve Data datetime '{}': {}", s, e))
}

/// Check if the Twelve Data API key is configured (without revealing it).
pub fn is_api_configured() -> bool {
    std::env::var("TWELVE_DATA_API_KEY")
        .map(|k| !k.is_empty() && k != "your_api_key_here")
        .unwrap_or(false)
}

/// Supported intervals for the Twelve Data API.
pub const SUPPORTED_INTERVALS: &[&str] = &[
    "1min", "5min", "15min", "30min", "45min",
    "1h", "2h", "4h",
    "1day", "1week", "1month",
];

/// Validate that an interval string is supported.
pub fn validate_interval(interval: &str) -> Result<()> {
    if SUPPORTED_INTERVALS.contains(&interval) {
        Ok(())
    } else {
        bail!(
            "Unsupported interval '{}'. Supported: {}",
            interval,
            SUPPORTED_INTERVALS.join(", ")
        );
    }
}
