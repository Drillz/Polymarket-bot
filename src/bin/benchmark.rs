use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut markets = Vec::new();

    // Generate some mock markets with lots of conditions
    for i in 0..20 {
        let mut conditions = Vec::new();
        for j in 0..100 {
            conditions.push(Condition {
                name: format!("5-{}%", j + 10),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: format!("{}-{}", i, j),
            });
        }
        markets.push(Market {
            id: format!("m{}", i),
            title: format!("trump_margin_victory_{}", i), // Match production normalization
            end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
            conditions,
            neg_risk_market_id: None,
            tags: vec![],
        });
    }

    let start = Instant::now();
    let mut count = 0;

    // Check pairs
    for i in 0..markets.len() {
        for j in i + 1..markets.len() {
            let opps = check_combinatorial_pair(&markets[i], &markets[j]);
            count += opps.len();
        }
    }

    let duration = start.elapsed();
    println!("Found {} opportunities in {:?}", count, duration);
}
