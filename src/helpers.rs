use chrono::{Datelike, Duration, Local, NaiveDate};
use sha2::{Digest, Sha256};

pub fn app_id_hash(app_id: &str, app_secret: &str) -> String {
    let input = format!("{}:{}", app_id, app_secret);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    hex::encode(digest)
}

pub fn previous_trading_day() -> NaiveDate {
    let today = Local::now().date_naive();
    let mut prev = today - Duration::days(1);

    match prev.weekday() {
        chrono::Weekday::Sat => prev = prev - Duration::days(1),
        chrono::Weekday::Sun => prev = prev - Duration::days(2),
        _ => {}
    }
    prev
}
