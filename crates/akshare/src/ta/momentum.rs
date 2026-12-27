use ta_lib::Core;

use crate::types::Ohlcv;

use super::series::{closes, highs, last_bars, latest, lows, typical_prices};
use super::types::KdjValues;

/// Relative Strength Index over `period` bars (default 14).
pub fn rsi<T: Ohlcv>(candles: &[T], period: usize) -> Option<f64> {
    let period = i32::try_from(period).ok()?;
    let close = closes(candles);
    // A missing price would leave every later RSI at 50, which reads as a real value.
    if close.iter().any(|price| !price.is_finite()) {
        return None;
    }
    latest(close.len(), |end, out| {
        Core::new().rsi(0, end, &close, period, out)
    })
}

/// Stochastic KDJ over `period` bars (default 9).
pub fn kdj<T: Ohlcv>(candles: &[T], period: usize) -> Option<KdjValues> {
    if candles.len() < period {
        return None;
    }
    let mut k = 50.0;
    let mut d = 50.0;
    for index in period - 1..candles.len() {
        let slice = &candles[index + 1 - period..=index];
        let high = slice
            .iter()
            .map(|c| c.high())
            .fold(f64::NEG_INFINITY, f64::max);
        let low = slice.iter().map(|c| c.low()).fold(f64::INFINITY, f64::min);
        let close = candles[index].close();
        let rsv = if high > low {
            ((close - low) / (high - low)) * 100.0
        } else {
            50.0
        };
        k = (2.0 / 3.0) * k + (1.0 / 3.0) * rsv;
        d = (2.0 / 3.0) * d + (1.0 / 3.0) * k;
    }
    let j = 3.0 * k - 2.0 * d;
    Some(KdjValues { k, d, j })
}

/// Commodity Channel Index over `period` bars (default 20).
pub fn cci<T: Ohlcv>(candles: &[T], period: usize) -> Option<f64> {
    let window = last_bars(candles, period)?;
    let typical = typical_prices(window)?;
    if typical.iter().all(|value| *value == typical[0]) {
        return None;
    }
    let (high, low, close) = (highs(window), lows(window), closes(window));
    let period = i32::try_from(period).ok()?;
    latest(window.len(), |end, out| {
        Core::new().cci(0, end, &high, &low, &close, period, out)
    })
}

/// Williams %R over `period` bars (default 14).
pub fn wr<T: Ohlcv>(candles: &[T], period: usize) -> Option<f64> {
    let window = last_bars(candles, period)?;
    let (high, low, close) = (highs(window), lows(window), closes(window));
    if high.iter().chain(&low).all(|price| *price == high[0]) {
        return None;
    }
    let period = i32::try_from(period).ok()?;
    latest(window.len(), |end, out| {
        Core::new().willr(0, end, &high, &low, &close, period, out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CandlePoint;

    fn make_candle(high: f64, low: f64, close: f64) -> CandlePoint {
        CandlePoint {
            trade_date: String::new(),
            open: close,
            close,
            high,
            low,
            volume: 0,
            amount: 0.0,
            amplitude_pct: 0.0,
            change_pct: 0.0,
            change_amount: 0.0,
            turnover_pct: 0.0,
        }
    }

    #[test]
    fn rsi_all_gains() {
        let candles: Vec<_> = (0..20)
            .map(|i| make_candle(i as f64 + 1.0, i as f64, i as f64 + 1.0))
            .collect();
        let r = rsi(&candles, 14).unwrap();
        assert_eq!(r, 100.0);
    }

    #[test]
    fn rsi_insufficient() {
        let candles: Vec<_> = (0..5)
            .map(|i| make_candle(i as f64, 0.0, i as f64))
            .collect();
        assert!(rsi(&candles, 14).is_none());
    }

    #[test]
    fn kdj_basic() {
        let candles: Vec<_> = (0..20)
            .map(|i| make_candle(i as f64 + 2.0, i as f64, i as f64 + 1.0))
            .collect();
        let result = kdj(&candles, 9).unwrap();
        assert!(result.k >= 0.0 && result.k <= 100.0);
    }

    #[test]
    fn kdj_insufficient() {
        let candles: Vec<_> = (0..3)
            .map(|i| make_candle(i as f64, 0.0, i as f64))
            .collect();
        assert!(kdj(&candles, 9).is_none());
    }

    #[test]
    fn cci_basic() {
        let candles: Vec<_> = (0..25)
            .map(|i| make_candle(i as f64 + 2.0, i as f64, i as f64 + 1.0))
            .collect();
        assert!(cci(&candles, 20).is_some());
    }

    #[test]
    fn wr_basic() {
        let candles: Vec<_> = (0..20)
            .map(|i| make_candle(i as f64 + 5.0, i as f64, i as f64 + 2.0))
            .collect();
        let r = wr(&candles, 14).unwrap();
        assert!((-100.0..=0.0).contains(&r));
    }

    #[test]
    fn wr_flat() {
        let candles: Vec<_> = (0..20).map(|_| make_candle(10.0, 10.0, 10.0)).collect();
        assert!(wr(&candles, 14).is_none());
    }
}
