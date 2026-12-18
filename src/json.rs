//! Minimal JSON helpers (no external crates).
use crate::nucleo::Match;

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"group":4,"matches":[{...}]} (also accepts a bare array).
pub fn parse_input(input: &str) -> Result<(Vec<Match>, i64), String> {
    let group = field_num(input, "group").unwrap_or(1.0) as i64;
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(opponent) = field_str(obj, "opponent") {
                            out.push(Match {
                                opponent,
                                city: field_str(obj, "city").unwrap_or_default(),
                                date: field_str(obj, "date").unwrap_or_default(),
                                kickoff: field_str(obj, "kickoff").ok_or("missing kickoff")?,
                                distance_km: field_num(obj, "distance_km").ok_or("missing distance_km")?,
                                ticket: field_num(obj, "ticket").ok_or("missing ticket")?,
                                transport: field_num(obj, "transport").ok_or("missing transport")?,
                                away_capacity: field_num(obj, "away_capacity").unwrap_or(0.0),
                                demand_pct: field_num(obj, "demand_pct").unwrap_or(0.0),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no matches found".into());
    }
    Ok((out, group))
}
