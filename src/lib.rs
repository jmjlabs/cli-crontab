use chrono::{DateTime, Datelike, Duration, Timelike, Utc};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronSchedule {
    pub minutes: Vec<u32>,
    pub hours: Vec<u32>,
    pub days_of_month: Vec<u32>,
    pub months: Vec<u32>,
    pub days_of_week: Vec<u32>,
}

/// Parses a standard 5-field cron expression (`min hour dom month dow`) or `@` macro.
pub fn parse_cron(expr: &str) -> Result<CronSchedule, String> {
    let expanded = match expr.trim() {
        "@yearly" | "@annually" => "0 0 1 1 *",
        "@monthly" => "0 0 1 * *",
        "@weekly" => "0 0 * * 0",
        "@daily" | "@midnight" => "0 0 * * *",
        "@hourly" => "0 * * * *",
        other => other,
    };

    let fields: Vec<&str> = expanded.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(format!("expected 5 cron fields, got {}", fields.len()));
    }

    Ok(CronSchedule {
        minutes: parse_field(fields[0], 0, 59)?,
        hours: parse_field(fields[1], 0, 23)?,
        days_of_month: parse_field(fields[2], 1, 31)?,
        months: parse_field(fields[3], 1, 12)?,
        days_of_week: parse_field(fields[4], 0, 6)?,
    })
}

fn parse_field(spec: &str, min: u32, max: u32) -> Result<Vec<u32>, String> {
    let mut values = Vec::new();

    for part in spec.split(',') {
        let (range_part, step) = match part.split_once('/') {
            Some((lhs, rhs)) => {
                let s = rhs
                    .parse::<u32>()
                    .map_err(|_| format!("invalid step '{rhs}'"))?;
                if s == 0 {
                    return Err("cron step cannot be 0".to_string());
                }
                (lhs, s)
            }
            None => (part, 1),
        };

        let (start, end) = if range_part == "*" {
            (min, max)
        } else if let Some((a, b)) = range_part.split_once('-') {
            let s = a
                .parse::<u32>()
                .map_err(|_| format!("invalid range start '{a}'"))?;
            let e = b
                .parse::<u32>()
                .map_err(|_| format!("invalid range end '{b}'"))?;
            (s, e)
        } else {
            let v = range_part
                .parse::<u32>()
                .map_err(|_| format!("invalid value '{range_part}'"))?;
            if part.contains('/') { (v, max) } else { (v, v) }
        };

        if start < min || end > max || start > end {
            return Err(format!("value out of bounds [{min}..={max}] in '{part}'"));
        }

        let mut cur = start;
        while cur <= end {
            if !values.contains(&cur) {
                values.push(cur);
            }
            cur += step;
        }
    }

    values.sort_unstable();
    Ok(values)
}

impl CronSchedule {
    pub fn matches(&self, dt: DateTime<Utc>) -> bool {
        let dow = dt.weekday().num_days_from_sunday();
        self.minutes.contains(&dt.minute())
            && self.hours.contains(&dt.hour())
            && self.days_of_month.contains(&dt.day())
            && self.months.contains(&dt.month())
            && self.days_of_week.contains(&dow)
    }

    /// Computes the next `count` UTC timestamps strictly after `from`.
    pub fn next_runs(&self, from: DateTime<Utc>, count: usize) -> Vec<DateTime<Utc>> {
        let mut out = Vec::with_capacity(count);
        let mut cursor = from
            .with_second(0)
            .and_then(|d| d.with_nanosecond(0))
            .unwrap_or(from)
            + Duration::minutes(1);

        // Bound search to 4 years of minutes (~2.1M steps max) to avoid infinite loops on Feb 31.
        let max_limit = cursor + Duration::days(366 * 4);
        while out.len() < count && cursor <= max_limit {
            if !self.months.contains(&cursor.month()) {
                cursor += Duration::days(1);
                cursor = cursor
                    .with_hour(0)
                    .and_then(|d| d.with_minute(0))
                    .unwrap_or(cursor);
                continue;
            }
            if !self.days_of_month.contains(&cursor.day())
                || !self
                    .days_of_week
                    .contains(&cursor.weekday().num_days_from_sunday())
            {
                cursor += Duration::days(1);
                cursor = cursor
                    .with_hour(0)
                    .and_then(|d| d.with_minute(0))
                    .unwrap_or(cursor);
                continue;
            }
            if !self.hours.contains(&cursor.hour()) {
                cursor += Duration::hours(1);
                cursor = cursor.with_minute(0).unwrap_or(cursor);
                continue;
            }
            if self.minutes.contains(&cursor.minute()) {
                out.push(cursor);
            }
            cursor += Duration::minutes(1);
        }
        out
    }

    pub fn describe(&self) -> String {
        format!(
            "minutes={:?}, hours={:?}, dom={:?}, months={:?}, dow={:?}",
            self.minutes, self.hours, self.days_of_month, self.months, self.days_of_week
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn parses_steps_ranges_and_macros() {
        let sched = parse_cron("*/15 9-17 * * 1-5").unwrap();
        assert_eq!(sched.minutes, vec![0, 15, 30, 45]);
        assert_eq!(sched.hours, (9..=17).collect::<Vec<_>>());
        assert_eq!(sched.days_of_week, vec![1, 2, 3, 4, 5]);

        let daily = parse_cron("@daily").unwrap();
        assert_eq!(daily.minutes, vec![0]);
        assert_eq!(daily.hours, vec![0]);
    }

    #[test]
    fn computes_next_scheduled_runs() {
        let sched = parse_cron("30 14 * * *").unwrap();
        let base = Utc.with_ymd_and_hms(2026, 12, 14, 14, 0, 0).unwrap();
        let runs = sched.next_runs(base, 2);
        assert_eq!(runs.len(), 2);
        assert_eq!(
            runs[0],
            Utc.with_ymd_and_hms(2026, 12, 14, 14, 30, 0).unwrap()
        );
        assert_eq!(
            runs[1],
            Utc.with_ymd_and_hms(2026, 12, 15, 14, 30, 0).unwrap()
        );
    }
}
