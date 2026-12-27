use ta_lib::{Core, MAType};

use crate::types::Ohlcv;

use super::series::{closes, highs, last_bars, latest, lows};
use super::types::BollingerBands;

/// Average True Range over `period` bars (default 14).
pub fn atr<T: Ohlcv>(candles: &[T], period: usize) -> Option<f64> {
    let period = i32::try_from(period).ok().filter(|period| *period > 0)?;
    let window = last_bars(candles, period as usize + 1)?;
    let (high, low, close) = (highs(window), lows(window), closes(window));
    let core = Core::new();
    let mut ranges = vec![0.0; window.len()];
    let count = core
        .trange(0, window.len() - 1, &high, &low, &close, &mut ranges)
        .ok()?
        .count;
    latest(count, |end, out| core.sma(0, end, &ranges, period, out))
}

/// Bollinger Bands (20, 2). Returns (middle, upper, lower).
pub fn bollinger<T: Ohlcv>(candles: &[T], period: usize) -> Option<BollingerBands> {
    let close = closes(last_bars(candles, period)?);
    let period = i32::try_from(period).ok()?;
    let mut upper = vec![0.0; close.len()];
    let mut lower = vec![0.0; close.len()];
    let middle = latest(close.len(), |end, out| {
        Core::new().bbands(
            0,
            end,
            &close,
            period,
            2.0,
            2.0,
            MAType::SMA,
            &mut upper,
            out,
            &mut lower,
        )
    })?;
    Some(BollingerBands {
        middle,
        upper: upper[0],
        lower: lower[0],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CandlePoint;

    fn candle(high: f64, low: f64, close: f64) -> CandlePoint {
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
    fn atr_basic() {
        let candles: Vec<_> = (0..20)
            .map(|i| candle(i as f64 + 3.0, i as f64, i as f64 + 1.0))
            .collect();
        let result = atr(&candles, 14).unwrap();
        assert!(result > 0.0);
    }

    #[test]
    fn atr_insufficient() {
        let candles: Vec<_> = (0..5).map(|i| candle(i as f64, 0.0, i as f64)).collect();
        assert!(atr(&candles, 14).is_none());
    }

    #[test]
    fn bollinger_basic() {
        let candles: Vec<_> = (0..25)
            .map(|i| candle(i as f64 + 2.0, i as f64, i as f64 + 1.0))
            .collect();
        let bb = bollinger(&candles, 20).unwrap();
        assert!(bb.upper > bb.middle);
        assert!(bb.middle > bb.lower);
    }

    #[test]
    fn bollinger_insufficient() {
        let candles: Vec<_> = (0..5).map(|i| candle(i as f64, 0.0, i as f64)).collect();
        assert!(bollinger(&candles, 20).is_none());
    }
}
