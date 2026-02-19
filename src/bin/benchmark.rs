use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn create_market(id: &str, title: &str) -> Market {
    Market {
        id: id.to_string(),
        title: title.to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..10)
            .map(|i| Condition {
                name: format!("Condition {}", i),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: format!("{}_{}", id, i),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    }
}

fn main() {
    let mut markets = Vec::new();

    // Create some related markets (Winner/Margin)
    for i in 0..50 {
        markets.push(create_market(
            &format!("m_win_{}", i),
            "donald_trump_win_presidential_election",
        ));
        markets.push(create_market(
            &format!("m_margin_{}", i),
            "trump_margin_victory",
        ));
        markets.push(create_market(
            &format!("m_random_{}", i),
            "something_completely_different",
        ));
    }

    println!("Created {} markets.", markets.len());
    println!("Running benchmark...");

    let start = Instant::now();
    let mut count = 0;

    // Check every pair
    for i in 0..markets.len() {
        for j in 0..markets.len() {
            if i == j {
                continue;
            }
            let ops = check_combinatorial_pair(&markets[i], &markets[j]);
            count += ops.len();
        }
    }

    let duration = start.elapsed();
    println!(
        "Processed {} pairs in {:?}",
        markets.len() * markets.len(),
        duration
    );
    println!("Found {} opportunities.", count);
}
