use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut markets = Vec::new();
    let num_markets = 100;

    for i in 0..num_markets {
        let title = if i % 2 == 0 {
            format!("trump_margin_victory_{}", i)
        } else {
            format!("trump_win_presidential_election_{}", i)
        };

        let mut conditions = Vec::new();
        for j in 0..10 {
            conditions.push(Condition {
                name: format!("{}%", j),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: format!("{}_{}", i, j),
            });
        }

        markets.push(Market {
            id: format!("m{}", i),
            title,
            end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
            conditions,
            neg_risk_market_id: None,
            tags: vec![],
        });
    }

    let start = Instant::now();
    for i in 0..num_markets {
        for j in 0..num_markets {
            if i != j {
                check_combinatorial_pair(&markets[i], &markets[j]);
            }
        }
    }
    let duration = start.elapsed();
    println!(
        "Time taken for {}x{} market dependencies: {:?}",
        num_markets, num_markets, duration
    );
}
