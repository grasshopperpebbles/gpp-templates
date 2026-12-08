use std::time::Duration;

/// Application configuration, read from environment variables.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub server_addr: String,
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub log_level: String,
    pub log_format: String,
    /// CORS_ORIGINS (comma-separated); empty allows any origin.
    pub cors_origins: Vec<String>,
    /// DATABASE_URL selects the Postgres item store; None keeps items in memory.
    pub database_url: Option<String>,
    /// DATABASE_QUERY_TIMEOUT bounds each database call.
    pub database_query_timeout: Duration,
    /// REDIS_URL selects the Redis cache backend; None means in-memory.
    pub redis_url: Option<String>,
}

impl Config {
    pub fn from_env() -> Config {
        Config::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup(f: impl Fn(&str) -> Option<String>) -> Config {
        let get = |k: &str| f(k).filter(|v| !v.is_empty());
        let duration =
            |k: &str, default: Duration| get(k).and_then(|v| parse_duration(&v)).unwrap_or(default);
        Config {
            server_addr: get("SERVER_ADDR").unwrap_or_else(|| ":8080".into()),
            read_timeout: duration("SERVER_READ_TIMEOUT", Duration::from_secs(10)),
            write_timeout: duration("SERVER_WRITE_TIMEOUT", Duration::from_secs(30)),
            log_level: get("LOG_LEVEL")
                .filter(|l| matches!(l.as_str(), "debug" | "info" | "warn" | "error"))
                .unwrap_or_else(|| "info".into()),
            log_format: get("LOG_FORMAT").unwrap_or_else(|| "json".into()),
            cors_origins: get("CORS_ORIGINS")
                .map(|v| {
                    v.split(',')
                        .map(str::trim)
                        .filter(|p| !p.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default(),
            database_url: get("DATABASE_URL"),
            database_query_timeout: duration("DATABASE_QUERY_TIMEOUT", Duration::from_secs(5)),
            redis_url: get("REDIS_URL"),
        }
    }
}

/// Parses Go-style durations: one or more `<number><unit>` parts, with units
/// `ms`, `s`, `m` and `h` and optional fractions (`500ms`, `1.5s`, `1m30s`, `1h`).
fn parse_duration(s: &str) -> Option<Duration> {
    let mut rest = s.trim();
    if rest.is_empty() {
        return None;
    }
    let mut total_ms = 0f64;
    while !rest.is_empty() {
        let end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let (num, tail) = rest.split_at(end);
        let n: f64 = num.parse().ok()?;
        let (unit_ms, tail) = if let Some(t) = tail.strip_prefix("ms") {
            (1.0, t)
        } else if let Some(t) = tail.strip_prefix('s') {
            (1000.0, t)
        } else if let Some(t) = tail.strip_prefix('m') {
            (60_000.0, t)
        } else if let Some(t) = tail.strip_prefix('h') {
            (3_600_000.0, t)
        } else {
            return None;
        };
        total_ms += n * unit_ms;
        rest = tail;
    }
    if !total_ms.is_finite() {
        return None;
    }
    Some(Duration::from_millis(total_ms.round() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let m: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| m.get(k).cloned()
    }

    #[test]
    fn defaults() {
        let c = Config::from_lookup(|_| None);
        assert_eq!(c.server_addr, ":8080");
        assert_eq!(c.read_timeout, Duration::from_secs(10));
        assert_eq!(c.write_timeout, Duration::from_secs(30));
        assert_eq!(c.log_level, "info");
        assert_eq!(c.log_format, "json");
        assert!(c.cors_origins.is_empty());
        assert_eq!(c.database_url, None);
        assert_eq!(c.database_query_timeout, Duration::from_secs(5));
        assert_eq!(c.redis_url, None);
    }

    #[test]
    fn parses_values() {
        let c = Config::from_lookup(lookup(&[
            ("SERVER_ADDR", ":9090"),
            ("CORS_ORIGINS", " http://a.test , ,http://b.test "),
            ("DATABASE_QUERY_TIMEOUT", "250ms"),
            ("LOG_LEVEL", "debug"),
            ("DATABASE_URL", "postgres://x"),
            ("SERVER_READ_TIMEOUT", "1m"),
        ]));
        assert_eq!(c.server_addr, ":9090");
        assert_eq!(c.cors_origins, vec!["http://a.test", "http://b.test"]);
        assert_eq!(c.database_query_timeout, Duration::from_millis(250));
        assert_eq!(c.log_level, "debug");
        assert_eq!(c.database_url.as_deref(), Some("postgres://x"));
        assert_eq!(c.read_timeout, Duration::from_secs(60));
    }

    #[test]
    fn parses_go_style_durations() {
        let ms = |v: &str| parse_duration(v).map(|d| d.as_millis());
        assert_eq!(ms("500ms"), Some(500));
        assert_eq!(ms("1.5s"), Some(1500));
        assert_eq!(ms("1m30s"), Some(90_000));
        assert_eq!(ms("1h"), Some(3_600_000));
        assert_eq!(ms("1h2m3s4ms"), Some(3_723_004));
        assert_eq!(ms(" 5s "), Some(5000));
        for bad in ["", "s", "5", "5x", "1m30", "-5s", "1..5s", "soon"] {
            assert_eq!(ms(bad), None, "{bad}");
        }
    }

    #[test]
    fn bad_duration_and_empty_strings_fall_back() {
        let c = Config::from_lookup(lookup(&[
            ("DATABASE_QUERY_TIMEOUT", "soon"),
            ("DATABASE_URL", ""),
            ("LOG_LEVEL", "loud"),
        ]));
        assert_eq!(c.database_query_timeout, Duration::from_secs(5));
        assert_eq!(c.database_url, None);
        assert_eq!(c.log_level, "info");
    }
}
