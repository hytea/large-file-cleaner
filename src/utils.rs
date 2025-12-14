use std::time::SystemTime;
use chrono::{DateTime, Local};

pub fn system_time_to_datetime(system_time: SystemTime) -> DateTime<Local> {
    DateTime::from(system_time)
}

pub fn format_count(count: usize) -> String {
    if count >= 1_000_000 {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    } else if count >= 1_000 {
        format!("{:.1}K", count as f64 / 1_000.0)
    } else {
        count.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_count() {
        assert_eq!(format_count(500), "500");
        assert_eq!(format_count(1_500), "1.5K");
        assert_eq!(format_count(1_500_000), "1.5M");
    }
}
