//! ISO 8601 Duration parsing and formatting for Recipe prep/cook/total times.

use crate::MiseError;

/// Parses a strictly formatted ISO 8601 duration (e.g. `PT15M`, `PT1H30M`, `P1DT2H`) into seconds.
///
/// Rejects empty designators (`P`, `PT`), negative values, zero-second durations, and unknown units.
pub fn parse_iso8601_duration_secs(raw: &str) -> Result<u32, MiseError> {
    let s = raw.trim();
    let Some(rest) = s.strip_prefix('P') else {
        return Err(MiseError::InvalidInput(format!(
            "invalid ISO 8601 duration `{raw}`: must start with `P`"
        )));
    };
    if rest.is_empty() {
        return Err(MiseError::InvalidInput(format!(
            "invalid ISO 8601 duration `{raw}`: missing components"
        )));
    }

    let (date_part, time_part) = match rest.split_once('T') {
        Some((d, t)) => {
            if t.is_empty() {
                return Err(MiseError::InvalidInput(format!(
                    "invalid ISO 8601 duration `{raw}`: empty time section after `T`"
                )));
            }
            (d, Some(t))
        }
        None => (rest, None),
    };

    let mut total_secs: u64 = 0;
    let mut saw_component = false;

    if !date_part.is_empty() {
        let (days, seen) = parse_date_section(date_part, raw)?;
        saw_component |= seen;
        total_secs = total_secs.saturating_add(days.saturating_mul(86_400));
    }

    if let Some(tp) = time_part {
        let (secs, seen) = parse_time_section(tp, raw)?;
        saw_component |= seen;
        total_secs = total_secs.saturating_add(secs);
    }

    if !saw_component || total_secs == 0 {
        return Err(MiseError::InvalidInput(format!(
            "invalid ISO 8601 duration `{raw}`: duration must be greater than zero"
        )));
    }

    u32::try_from(total_secs).map_err(|_| {
        MiseError::InvalidInput(format!(
            "ISO 8601 duration `{raw}` exceeds maximum supported seconds"
        ))
    })
}

/// Formats a positive duration in seconds into canonical ISO 8601 Duration (`PT...` / `P...D...`).
pub fn format_iso8601_duration_secs(secs: u32) -> String {
    if secs == 0 {
        return "PT0S".to_string();
    }
    let days = secs / 86_400;
    let rem_d = secs % 86_400;
    let hours = rem_d / 3_600;
    let rem_h = rem_d % 3_600;
    let mins = rem_h / 60;
    let s = rem_h % 60;

    let mut out = String::from("P");
    if days > 0 {
        out.push_str(&format!("{days}D"));
    }
    if hours > 0 || mins > 0 || s > 0 {
        out.push('T');
        if hours > 0 {
            out.push_str(&format!("{hours}H"));
        }
        if mins > 0 {
            out.push_str(&format!("{mins}M"));
        }
        if s > 0 {
            out.push_str(&format!("{s}S"));
        }
    }
    out
}

fn parse_date_section(section: &str, raw: &str) -> Result<(u64, bool), MiseError> {
    let mut num_buf = String::new();
    let mut days = 0u64;
    let mut seen_d = false;
    for ch in section.chars() {
        if ch.is_ascii_digit() {
            num_buf.push(ch);
        } else if ch == 'D' && !seen_d && !num_buf.is_empty() {
            days = num_buf.parse::<u64>().map_err(|_| {
                MiseError::InvalidInput(format!("invalid ISO 8601 duration `{raw}`"))
            })?;
            num_buf.clear();
            seen_d = true;
        } else {
            return Err(MiseError::InvalidInput(format!(
                "invalid ISO 8601 duration `{raw}`: unsupported date token `{ch}`"
            )));
        }
    }
    if !num_buf.is_empty() {
        return Err(MiseError::InvalidInput(format!(
            "invalid ISO 8601 duration `{raw}`: trailing digits"
        )));
    }
    Ok((days, seen_d))
}

fn parse_time_section(section: &str, raw: &str) -> Result<(u64, bool), MiseError> {
    let mut num_buf = String::new();
    let mut secs = 0u64;
    let mut stage = 0u8; // 0: start, 1: after H, 2: after M, 3: after S
    let mut seen = false;

    for ch in section.chars() {
        if ch.is_ascii_digit() {
            num_buf.push(ch);
            continue;
        }
        if num_buf.is_empty() {
            return Err(MiseError::InvalidInput(format!(
                "invalid ISO 8601 duration `{raw}`: missing value before `{ch}`"
            )));
        }
        let value = num_buf
            .parse::<u64>()
            .map_err(|_| MiseError::InvalidInput(format!("invalid ISO 8601 duration `{raw}`")))?;
        num_buf.clear();
        match ch {
            'H' if stage < 1 => {
                secs = secs.saturating_add(value.saturating_mul(3_600));
                stage = 1;
                seen = true;
            }
            'M' if stage < 2 => {
                secs = secs.saturating_add(value.saturating_mul(60));
                stage = 2;
                seen = true;
            }
            'S' if stage < 3 => {
                secs = secs.saturating_add(value);
                stage = 3;
                seen = true;
            }
            _ => {
                return Err(MiseError::InvalidInput(format!(
                    "invalid ISO 8601 duration `{raw}`: unexpected time designator `{ch}`"
                )));
            }
        }
    }
    if !num_buf.is_empty() {
        return Err(MiseError::InvalidInput(format!(
            "invalid ISO 8601 duration `{raw}`: trailing digits"
        )));
    }
    Ok((secs, seen))
}
