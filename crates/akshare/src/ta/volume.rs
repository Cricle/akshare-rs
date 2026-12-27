use ta_lib::Core;

use crate::types::Ohlcv;

use super::series::{closes, last_bars, latest, typical_prices, volumes};
use super::types::ObvValues;

/// On-Balance Volume. Returns (current_obv, obv_change).
pub fn obv<T: Ohlcv>(candles: &[T]) -> Option<ObvValues> {
    if candles.len() < 2 {
        return None;
    }
    let close = closes(candles);
    let mut volume = volumes(candles);
    // TA-Lib starts at the first bar's volume; here OBV starts at zero.
    volume[0] = 0.0;
    let mut out = vec![0.0; close.len()];
    Core::new()
        .obv(0, close.len() - 1, &close, &volume, &mut out)
        .ok()?;
    let current = out[out.len() - 1];
    Some(ObvValues {
        obv: current,
        change: current - out[out.len() - 2],
    })
}

/// Volume Weighted Moving Average over `period` bars.
pub fn vwma<T: Ohlcv>(candles: &[T], period: usize) -> Option<f64> {
    let window = last_bars(candles, period)?;
    volume_weighted(&closes(window), &volumes(window))
}

/// Volume Weighted Average Price over `period` bars.
pub fn vwap<T: Ohlcv>(candles: &[T], period: usize) -> Option<f64> {
    let window = last_bars(candles, period)?;
    volume_weighted(&typical_prices(window)?, &volumes(window))
}

/// Volume weighted average over all of `prices`. `None` without any volume.
fn volume_weighted(prices: &[f64], volume: &[f64]) -> Option<f64> {
    if volume.iter().sum::<f64>() <= 0.0 {
        return None;
    }
    let period = i32::try_from(prices.len()).ok()?;
    latest(prices.len(), |end, out| {
        Core::new().vwma(0, end, prices, volume, period, out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CandlePoint;

    fn make_candle(high: f64, low: f64, close: f64, volume: i64) -> CandlePoint {
        CandlePoint {
            trade_date: String::new(),
            open: close,
            close,
            high,
            low,
            volume,
            amount: 0.0,
            amplitude_pct: 0.0,
            change_pct: 0.0,
            change_amount: 0.0,
            turnover_pct: 0.0,
        }
    }

    #[test]
    fn obv_basic() {
        let candles = vec![
            make_candle(10.0, 8.0, 9.0, 1000),
            make_candle(11.0, 9.0, 10.5, 1500),
            make_candle(10.0, 8.0, 9.0, 800),
        ];
        let result = obv(&candles).unwrap();
        assert_eq!(result.obv, 1500.0 - 800.0);
    }

    #[test]
    fn obv_insufficient() {
        let candles = vec![make_candle(10.0, 8.0, 9.0, 1000)];
        assert!(obv(&candles).is_none());
    }

    #[test]
    fn vwma_basic() {
        let candles = vec![
            make_candle(10.0, 8.0, 10.0, 100),
            make_candle(10.0, 8.0, 20.0, 200),
        ];
        let result = vwma(&candles, 2).unwrap();
        // (10*100 + 20*200) / (100+200) = 5000/300
        assert!((result - 5000.0 / 300.0).abs() < 1e-10);
    }

    #[test]
    fn vwma_zero_volume() {
        let candles = vec![
            make_candle(10.0, 8.0, 10.0, 0),
            make_candle(10.0, 8.0, 20.0, 0),
        ];
        assert!(vwma(&candles, 2).is_none());
    }

    #[test]
    fn vwap_basic() {
        let candles = vec![
            make_candle(12.0, 8.0, 10.0, 100),
            make_candle(22.0, 18.0, 20.0, 200),
        ];
        let result = vwap(&candles, 2).unwrap();
        let tp1 = (12.0 + 8.0 + 10.0) / 3.0;
        let tp2 = (22.0 + 18.0 + 20.0) / 3.0;
        let expected = (tp1 * 100.0 + tp2 * 200.0) / 300.0;
        assert!((result - expected).abs() < 1e-10);
    }
}
