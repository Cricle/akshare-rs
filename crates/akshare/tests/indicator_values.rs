//! Indicator values against the definitions, written out here in plain loops.

use akshare::ta::{self, momentum, moving_average, volatility, volume};
use akshare::types::CandlePoint;

const TOLERANCE: f64 = 1e-9;

fn candles(count: usize) -> Vec<CandlePoint> {
    let mut seed = 20_261_227_u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    let cents = |price: f64| (price * 100.0).round() / 100.0;
    let mut close = 50.0;
    (0..count)
        .map(|day| {
            let open = close;
            close = cents(open * (1.0 + (next() - 0.5) * 0.06));
            CandlePoint {
                trade_date: format!("day-{day:04}"),
                open,
                close,
                high: cents(open.max(close) * (1.0 + next() * 0.02)),
                low: cents(open.min(close) * (1.0 - next() * 0.02)),
                volume: 1_000 + (next() * 90_000.0) as i64,
                amount: 0.0,
                amplitude_pct: 0.0,
                change_pct: 0.0,
                change_amount: 0.0,
                turnover_pct: 0.0,
            }
        })
        .collect()
}

fn assert_close(name: &str, actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TOLERANCE * expected.abs().max(1.0),
        "{name}: got {actual}, expected {expected}"
    );
}

/// Average of the first `period` values, then `previous + (value - previous) * weight`.
fn smooth(values: &[f64], period: usize, weight: f64) -> Vec<f64> {
    let mut last = values[..period].iter().sum::<f64>() / period as f64;
    let mut out = vec![last];
    for value in &values[period..] {
        last += (value - last) * weight;
        out.push(last);
    }
    out
}

/// Every value `compute_indicator` can return, by name.
fn expected(bars: &[CandlePoint]) -> Vec<(&'static str, f64)> {
    let close: Vec<f64> = bars.iter().map(|bar| bar.close).collect();
    let last = |values: Vec<f64>| values[values.len() - 1];
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    let tail = |count: usize| &bars[bars.len() - count..];
    let close_mean = |count: usize| mean(&close[close.len() - count..]);

    let fast = smooth(&close, 12, 2.0 / 13.0);
    let slow = smooth(&close, 26, 2.0 / 27.0);
    let line: Vec<f64> = fast[14..].iter().zip(&slow).map(|(f, s)| f - s).collect();
    let macd = line[line.len() - 1];
    let signal = last(smooth(&line, 9, 0.2));

    let changes: Vec<f64> = close.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let gains: Vec<f64> = changes.iter().map(|change| change.max(0.0)).collect();
    let losses: Vec<f64> = changes.iter().map(|change| (-change).max(0.0)).collect();
    let gain = last(smooth(&gains, 14, 1.0 / 14.0));
    let loss = last(smooth(&losses, 14, 1.0 / 14.0));

    let ranges: Vec<f64> = tail(15)
        .windows(2)
        .map(|pair| pair[1].high.max(pair[0].close) - pair[1].low.min(pair[0].close))
        .collect();

    let window = tail(20);
    let middle = close_mean(20);
    let squares: Vec<f64> = window.iter().map(|b| (b.close - middle).powi(2)).collect();
    let spread = mean(&squares).sqrt();
    let typical: Vec<f64> = window
        .iter()
        .map(|bar| (bar.high + bar.low + bar.close) / 3.0)
        .collect();
    let center = mean(&typical);
    let distances: Vec<f64> = typical.iter().map(|t| (t - center).abs()).collect();
    let traded: f64 = window.iter().map(|bar| bar.volume as f64).sum();
    let weighted = |prices: &[f64]| {
        let turnover = prices.iter().zip(window).map(|(p, b)| p * b.volume as f64);
        turnover.sum::<f64>() / traded
    };

    let highest = |bars: &[CandlePoint]| bars.iter().map(|b| b.high).fold(f64::MIN, f64::max);
    let lowest = |bars: &[CandlePoint]| bars.iter().map(|b| b.low).fold(f64::MAX, f64::min);
    let (high, low) = (highest(tail(14)), lowest(tail(14)));
    let (mut k, mut d) = (50.0, 50.0);
    for nine in bars.windows(9) {
        let rsv = (nine[8].close - lowest(nine)) / (highest(nine) - lowest(nine)) * 100.0;
        k = (2.0 * k + rsv) / 3.0;
        d = (2.0 * d + k) / 3.0;
    }

    let obv = bars.windows(2).fold(0.0, |total, pair| {
        let volume = pair[1].volume as f64;
        match pair[1].close.total_cmp(&pair[0].close) {
            std::cmp::Ordering::Greater => total + volume,
            std::cmp::Ordering::Less => total - volume,
            std::cmp::Ordering::Equal => total,
        }
    });

    vec![
        ("close_50_sma", close_mean(50)),
        ("close_200_sma", close_mean(200)),
        ("close_10_ema", last(smooth(&close, 10, 2.0 / 11.0))),
        ("rsi", 100.0 * gain / (gain + loss)),
        ("atr", mean(&ranges)),
        ("vwma", weighted(&close[close.len() - 20..])),
        ("vwap", weighted(&typical)),
        ("boll", middle),
        ("boll_ub", middle + 2.0 * spread),
        ("boll_lb", middle - 2.0 * spread),
        ("macd", macd),
        ("macds", signal),
        ("macdh", macd - signal),
        ("kdj_k", k),
        ("kdj_d", d),
        ("kdj_j", 3.0 * k - 2.0 * d),
        ("cci", (typical[19] - center) / (0.015 * mean(&distances))),
        (
            "wr",
            -100.0 * (high - close[close.len() - 1]) / (high - low),
        ),
        ("obv", obv),
    ]
}

#[test]
fn indicators_match_their_definitions() {
    for count in [201, 320] {
        let bars = candles(count);
        for (name, value) in expected(&bars) {
            assert_close(name, ta::compute_indicator(name, &bars).unwrap(), value);
        }
        let earlier = expected(&bars[..count - 1]);
        if let (Some(before), Some(now)) = (earlier.last(), expected(&bars).last()) {
            let change = volume::obv(&bars).unwrap().change;
            assert_close("obv change", change, now.1 - before.1);
        }
    }
}

#[test]
fn unmoved_prices_and_missing_volume() {
    let mut bars = candles(60);
    for bar in &mut bars {
        (bar.open, bar.high, bar.low, bar.close) = (10.1, 10.1, 10.1, 10.1);
        bar.volume = 0;
    }
    assert_eq!(momentum::rsi(&bars, 14), Some(50.0));
    assert_eq!(volatility::atr(&bars, 14), Some(0.0));
    for name in ["cci", "wr", "vwma", "vwap"] {
        assert_eq!(ta::compute_indicator(name, &bars), None, "{name}");
    }
}

#[test]
fn too_few_candles_or_period_zero_give_none() {
    let bars = candles(60);
    let names = [
        ("close_50_sma", 50),
        ("close_10_ema", 10),
        ("rsi", 15),
        ("atr", 15),
        ("vwma", 20),
        ("vwap", 20),
        ("boll_ub", 20),
        ("macd", 35),
        ("adx", 16),
        ("kdj_k", 9),
        ("cci", 20),
        ("wr", 14),
        ("obv", 2),
    ];
    for (name, needed) in names {
        let short = &bars[..needed - 1];
        assert_eq!(ta::compute_indicator(name, short), None, "{name}");
        let enough = &bars[..needed];
        assert!(ta::compute_indicator(name, enough).is_some(), "{name}");
    }
    assert_eq!(moving_average::sma(&bars, 0), None);
    assert_eq!(moving_average::ema(&bars, 0), None);
    assert_eq!(momentum::rsi(&bars, 0), None);
    assert_eq!(volume::vwma(&bars, 0), None);
}

#[test]
fn rsi_of_a_missing_price_is_none() {
    let mut bars = candles(60);
    bars[3].close = f64::NAN;
    assert_eq!(momentum::rsi(&bars, 14), None);
}

#[cfg(feature = "market-client")]
#[tokio::test]
async fn trading_tool_values_match_the_definitions() {
    use akshare::MarketDataClient;
    use akshare::provider::market_client::tools::{PendingToolCall, ScenarioData, TradingToolbox};
    use serde_json::{Value, json};

    let scenario = ScenarioData {
        candles: candles(320),
        ..Default::default()
    };
    let values = expected(&scenario.candles);
    let names: Vec<&str> = values.iter().map(|(name, _)| *name).collect();
    let call = PendingToolCall {
        tool_name: "get_indicators".to_string(),
        arguments: json!({ "indicators": names }),
        reason: String::new(),
    };
    let toolbox = TradingToolbox::new(MarketDataClient::new().await.unwrap());
    let seen = toolbox
        .execute("600519", "CN", Some(&scenario), &call)
        .await;
    let output: Value = serde_json::from_str(&seen.output).unwrap();
    let items = output["indicators"].as_array().unwrap();
    assert_eq!(items.len(), values.len());
    for (item, (name, value)) in items.iter().zip(values) {
        assert_eq!(item["key"], name);
        assert_close(name, item["value"].as_f64().unwrap(), value);
    }
}
