//! Open FSOT class cards, read from the stamp diary. The globe does not recompute the pin.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::geo;

#[derive(Clone)]
pub struct PlaceLink {
    pub title: String,
    pub detail: String,
    pub lat: f32,
    pub lon: f32,
}

#[derive(Clone)]
pub struct Board {
    pub headline: String,
    pub lines: Vec<String>,
    pub places: Vec<PlaceLink>,
}

struct Cache {
    at: Instant,
    board: Board,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

pub fn current() -> Board {
    let mut guard = CACHE.lock().unwrap_or_else(|err| err.into_inner());
    let fresh = guard
        .as_ref()
        .map(|cache| cache.at.elapsed() < Duration::from_secs(20))
        .unwrap_or(false);
    if !fresh {
        let board = load_live(geo::unix_now());
        *guard = Some(Cache {
            at: Instant::now(),
            board: board.clone(),
        });
    }
    guard.as_ref().unwrap().board.clone()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn load_live(now_unix: f64) -> Board {
    let base = root().join("FSOT");
    load_from(&base.join("side"), &base.join("stamps").join("outcomes.jsonl"), now_unix)
}

pub fn load_from(side: &Path, outcomes: &Path, now_unix: f64) -> Board {
    let done = scored_ids(outcomes);
    let mut open = Vec::new();
    let mut hits = 0u32;
    let mut misses = 0u32;
    if let Ok(text) = fs::read_to_string(outcomes) {
        for line in text.lines() {
            let Ok(row) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            match row.get("result").and_then(Value::as_str) {
                Some("hit") => hits += 1,
                Some("miss") => misses += 1,
                _ => {}
            }
        }
    }
    let mut files = fs::read_dir(side)
        .map(|dir| {
            dir.filter_map(|item| item.ok())
                .map(|item| item.path())
                .filter(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("issuance-") && name.ends_with(".json"))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    files.sort();
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(doc) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        for key in ["weather", "solar", "earthquakes", "volcanic"] {
            let Some(cards) = doc.get(key).and_then(Value::as_array) else {
                continue;
            };
            for card in cards {
                if let Some(call) = open_call(card, &done, now_unix) {
                    open.push(call);
                }
            }
        }
    }
    open.sort_by(|left, right| left.sort.cmp(&right.sort));
    let mut lines = Vec::new();
    let mut places = Vec::new();
    let mut quiet_holds = 0u32;
    for call in &open {
        if call.quiet_hold {
            quiet_holds += 1;
            lines.push(call.line.clone());
            continue;
        }
        lines.push(call.line.clone());
        if let (Some(lat), Some(lon)) = (call.lat, call.lon) {
            places.push(PlaceLink {
                title: call.title.clone(),
                detail: call.line.clone(),
                lat,
                lon,
            });
        }
    }
    let headline = if hits == 0 && misses == 0 && open.is_empty() {
        "No FSOT card has been written yet.".to_string()
    } else {
        format!(
            "{hits} hits, {misses} misses. {open} open class calls, including {quiet} quake quiet holds.",
            open = open.len(),
            quiet = quiet_holds,
        )
    };
    Board {
        headline,
        lines,
        places,
    }
}

struct OpenCall {
    sort: String,
    line: String,
    title: String,
    lat: Option<f32>,
    lon: Option<f32>,
    quiet_hold: bool,
}

fn open_call(card: &Value, done: &std::collections::HashSet<String>, now_unix: f64) -> Option<OpenCall> {
    let id = card.get("id").and_then(Value::as_str)?.to_string();
    if done.contains(&id) {
        return None;
    }
    let valid_raw = card.get("valid_to").and_then(Value::as_str)?;
    let valid = parse_utc(valid_raw)?;
    if valid <= now_unix {
        return None;
    }
    let kind = card.get("kind").and_then(Value::as_str).unwrap_or("call");
    let loc = card.get("location");
    let pred = card.get("predicted");
    let name = loc
        .and_then(|loc| loc.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("unnamed");
    let class = pred
        .and_then(|pred| pred.get("class"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let (lat, lon) = match kind {
        "solar" => (None, None),
        _ => (
            loc.and_then(|loc| loc.get("lat")).and_then(Value::as_f64).map(|v| v as f32),
            loc.and_then(|loc| loc.get("lon")).and_then(Value::as_f64).map(|v| v as f32),
        ),
    };
    let quiet_hold = kind == "earthquake"
        && pred.and_then(|pred| pred.get("expect_event")).and_then(Value::as_bool) == Some(false);
    let claim = claim_line(kind, class, pred);
    let until = valid_raw.trim_end_matches("+00:00").trim_end_matches('Z');
    let line = format!("{id} {claim} {name} through {until} UTC.");
    let title = format!("{claim} {name}");
    Some(OpenCall {
        sort: format!("{until} {id}"),
        line,
        title,
        lat,
        lon,
        quiet_hold,
    })
}

fn claim_line(kind: &str, class: &str, pred: Option<&Value>) -> String {
    match kind {
        "weather" if class.contains("storm") => {
            let pres = num(pred, "pres_now");
            let wind = num(pred, "gst_now");
            format!("storm {pres} hPa, {wind} m/s")
        }
        "weather" => {
            let pres = num(pred, "pres_now");
            let wind = num(pred, "gst_now");
            format!("quiet {pres} hPa, {wind} m/s")
        }
        "solar" if pred.and_then(|p| p.get("expect_kp_ge_5")).and_then(Value::as_bool) == Some(true) => {
            format!("Kp reaches 5, now {}", num(pred, "kp_now"))
        }
        "solar" => format!("Kp stays under 5, now {}", num(pred, "kp_now")),
        "earthquake" if pred.and_then(|p| p.get("expect_event")).and_then(Value::as_bool) == Some(true) => {
            let floor = num(pred, "mag_min");
            format!("one M≥{floor}")
        }
        "earthquake" => {
            let floor = num(pred, "mag_min");
            format!("quiet hold, kill on M≥{floor}")
        }
        _ => class.to_string(),
    }
}

fn num(pred: Option<&Value>, key: &str) -> String {
    pred.and_then(|pred| pred.get(key))
        .and_then(Value::as_f64)
        .map(|value| format!("{value:.1}"))
        .unwrap_or_else(|| "—".to_string())
}

fn scored_ids(path: &Path) -> std::collections::HashSet<String> {
    let mut ids = std::collections::HashSet::new();
    let Ok(text) = fs::read_to_string(path) else {
        return ids;
    };
    for line in text.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let result = row.get("result").and_then(Value::as_str).unwrap_or("");
        if matches!(result, "hit" | "miss" | "unmeasured" | "duplicate") {
            if let Some(id) = row.get("card_id").and_then(Value::as_str) {
                ids.insert(id.to_string());
            }
        }
    }
    ids
}

fn parse_utc(raw: &str) -> Option<f64> {
    let trimmed = raw.trim().trim_end_matches('Z').trim_end_matches("+00:00");
    let (date, time) = trimmed.split_once('T')?;
    let mut date_parts = date.split('-');
    let year: i32 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;
    let mut time_parts = time.split(':');
    let hour: u32 = time_parts.next()?.parse().ok()?;
    let minute: u32 = time_parts.next()?.parse().ok()?;
    let second: f64 = time_parts.next().unwrap_or("0").parse().ok()?;
    Some(geo::unix_utc(
        year,
        month,
        day,
        f64::from(hour) + f64::from(minute) / 60.0 + second / 3600.0,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_card_stays_and_a_hit_drops_out() {
        let dir = std::env::temp_dir().join(format!("fsot-board-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("side")).unwrap();
        let card = r#"{
            "weather": [{
                "id": "FCAST-WX-TEST",
                "kind": "weather",
                "valid_to": "2026-11-12T00:00:00Z",
                "location": {"name": "NDBC 0,0 (tropics)", "lat": 0.0, "lon": 0.0},
                "predicted": {"class": "quiet_sector", "pres_now": 1012.0, "gst_now": 4.0}
            }],
            "solar": [],
            "earthquakes": [{
                "id": "FCAST-EQ-TEST",
                "kind": "earthquake",
                "valid_to": "2026-11-12T00:00:00Z",
                "location": {"name": "Test Ridge", "lat": 1.0, "lon": 2.0},
                "predicted": {"class": "M_ge_threshold_in_window", "expect_event": false, "mag_min": 5.0}
            }]
        }"#;
        fs::write(dir.join("side").join("issuance-test.json"), card).unwrap();
        fs::write(
            dir.join("outcomes.jsonl"),
            "{\"card_id\":\"FCAST-EQ-TEST\",\"result\":\"hit\"}\n",
        )
        .unwrap();
        let now = parse_utc("2026-11-09T00:00:00Z").unwrap();
        let board = load_from(&dir.join("side"), &dir.join("outcomes.jsonl"), now);
        assert!(board.headline.contains("1 hits, 0 misses"));
        assert!(board.lines.iter().any(|line| line.contains("FCAST-WX-TEST")));
        assert!(board.lines.iter().all(|line| !line.contains("FCAST-EQ-TEST")));
        assert_eq!(board.places.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
