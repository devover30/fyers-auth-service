#![allow(dead_code)]

use chrono::{DateTime, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ValidateAuthResp {
    pub s: String,
    pub access_token: Option<String>, // some responses use snake_case
    pub message: Option<String>,
    pub code: u64,
}

#[derive(Debug, Deserialize)]
pub struct HistoryResp {
    pub s: String,                                    // "ok" or "error"
    pub candles: Option<Vec<Vec<serde_json::Value>>>, // [ts, o, h, l, c, v]
    pub message: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StockBuyDTO {
    pub stock_name: String,
    pub symbol: String,
    pub buy_price: f32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StockBuy {
    pub id: i32,
    pub stock_name: String,
    pub symbol: String,
    pub buy_price: f32,
}

#[derive(Debug, Clone)]
pub struct Candle {
    pub stock_symbol: String,
    pub time: NaiveDateTime,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl Candle {
    pub fn from_array(v: &[serde_json::Value], symbol: String) -> Option<Self> {
        if v.len() != 6 {
            return None;
        }
        Some(Self {
            stock_symbol: symbol,
            time: {
                let ts = v[0].as_i64()?;
                let naive = DateTime::from_timestamp(ts, 0).unwrap().naive_local();
                naive
            },
            open: v[1].as_f64()?,
            high: v[2].as_f64()?,
            low: v[3].as_f64()?,
            close: v[4].as_f64()?,
            volume: v[5].as_f64()?,
        })
    }
}
