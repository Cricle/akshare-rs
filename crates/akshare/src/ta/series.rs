//! Price columns in the form TA-Lib takes, and the last value it returns.

use ta_lib::{Core, OutRange, RetCode};

use crate::types::Ohlcv;

pub(super) fn highs<T: Ohlcv>(candles: &[T]) -> Vec<f64> {
    candles.iter().map(Ohlcv::high).collect()
}

pub(super) fn lows<T: Ohlcv>(candles: &[T]) -> Vec<f64> {
    candles.iter().map(Ohlcv::low).collect()
}

pub(super) fn closes<T: Ohlcv>(candles: &[T]) -> Vec<f64> {
    candles.iter().map(Ohlcv::close).collect()
}

pub(super) fn volumes<T: Ohlcv>(candles: &[T]) -> Vec<f64> {
    candles.iter().map(Ohlcv::volume).collect()
}

pub(super) fn typical_prices<T: Ohlcv>(candles: &[T]) -> Option<Vec<f64>> {
    let mut out = vec![0.0; candles.len()];
    Core::new()
        .typprice(
            0,
            candles.len().checked_sub(1)?,
            &highs(candles),
            &lows(candles),
            &closes(candles),
            &mut out,
        )
        .ok()?;
    Some(out)
}

/// The last `period` candles, for indicators that depend on nothing earlier.
/// EMA and RSI need the whole history instead.
pub(super) fn last_bars<T>(candles: &[T], period: usize) -> Option<&[T]> {
    let window = &candles[candles.len().checked_sub(period)?..];
    (!window.is_empty()).then_some(window)
}

/// Calls a TA-Lib function over bars `0..len` and returns its last value.
/// `None` when there are too few bars or TA-Lib refuses the period.
pub(super) fn latest(
    len: usize,
    call: impl FnOnce(usize, &mut [f64]) -> Result<OutRange, RetCode>,
) -> Option<f64> {
    let mut out = vec![0.0; len];
    let range = call(len.checked_sub(1)?, &mut out).ok()?;
    out[..range.count].last().copied()
}
