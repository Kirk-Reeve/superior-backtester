/// Simple Moving Average.
pub mod sma;
/// Exponential Moving Average.
pub mod ema;
/// Relative Strength Index.
pub mod rsi;
/// MACD (Moving Average Convergence Divergence).
pub mod macd;
/// Average True Range.
pub mod atr;
/// Bollinger Bands.
pub mod bollinger;

pub use sma::Sma;
pub use ema::Ema;
pub use rsi::Rsi;
pub use macd::{Macd, MacdOutput};
pub use atr::Atr;
pub use bollinger::{Bollinger, BollingerOutput};
