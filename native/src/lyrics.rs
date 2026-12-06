use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct LyricLine {
    pub time_sec: f32,
    #[allow(dead_code)]
    pub text: String,
    pub norm: String,
    /// True if there was an explicit blank line in the LRC right before this line.
    pub after_blank: bool,
}

#[derive(Clone, Debug)]
pub struct LyricSection {
    pub start_sec: f32,
    pub label: String,
}

#[derive(Deserialize)]
struct LrcLibItem {
    #[serde(rename = "trackName")]
    track_name: Option<String>,
    #[serde(rename = "artistName")]
    artist_name: Option<String>,
    duration: Option<f32>,
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
}

fn normalize_lyric(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parse standard `[mm:ss.xx] line` LRC text into sorted timed lyric lines.
pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    let mut saw_blank = false;
    for raw_line in lrc.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            saw_blank = true;
            continue;
        }
        // Support one or more [mm:ss.xx] tags at the start of a line
        let mut rest = trimmed;
        let mut times = Vec::new();
        while rest.starts_with('[') {
            let Some(close) = rest.find(']') else { break };
            let tag = &rest[1..close];
            if let Some(t) = parse_lrc_timestamp(tag) {
                times.push(t);
            }
            rest = &rest[close + 1..];
        }
        let text = rest.trim();
        if times.is_empty() {
            continue;
        }
        if text.is_empty() {
            saw_blank = true;
            continue;
        }
        let norm = normalize_lyric(text);
        if norm.is_empty() {
            continue;
        }
        for t in times {
            out.push(LyricLine {
                time_sec: t,
                text: text.to_string(),
                norm: norm.clone(),
                after_blank: saw_blank,
            });
            saw_blank = false;
        }
    }
    out.sort_by(|a, b| a.time_sec.partial_cmp(&b.time_sec).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn parse_lrc_timestamp(tag: &str) -> Option<f32> {
    let (m_str, s_str) = tag.split_once(':')?;
    let mins: f32 = m_str.trim().parse().ok()?;
    let secs: f32 = s_str.trim().parse().ok()?;
    if mins.is_finite() && secs.is_finite() && mins >= 0.0 && secs >= 0.0 {
        Some(mins * 60.0 + secs)
    } else {
        None
    }
}

/// Group timed lyric lines into musical sections (Intro, Verse, Pre-Chorus, Chorus, Bridge, Outro)
/// using median line spacing, repeated-chorus hook detection, and stanza transitions.
pub fn group_lyrics_into_sections(lines: &[LyricLine], duration_sec: f32, bar_sec: f32) -> Vec<LyricSection> {
    if lines.len() < 4 {
        return Vec::new();
    }

    // 1. Compute median inter-line spacing so normal 2-bar lyric lines never trigger false breaks.
    let mut gaps: Vec<f32> = lines
        .windows(2)
        .map(|w| (w[1].time_sec - w[0].time_sec).max(0.1))
        .collect();
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let med_gap = gaps[gaps.len() / 2].clamp(1.2, 6.0);
    let break_gap = (med_gap * 1.85).max(bar_sec * 3.0);

    // 2. Count distinct occurrences (>= 10s apart) of every normalized lyric line.
    let mut occ: HashMap<&str, Vec<f32>> = HashMap::new();
    for ln in lines {
        let entry = occ.entry(ln.norm.as_str()).or_default();
        if entry.last().map(|&prev| ln.time_sec - prev >= 10.0).unwrap_or(true) {
            entry.push(ln.time_sec);
        }
    }
    let freq_of = |norm: &str| -> usize { occ.get(norm).map(|v| v.len()).unwrap_or(1) };
    let max_freq = lines.iter().map(|l| freq_of(&l.norm)).max().unwrap_or(1);
    // Chorus lines are the highest-repetition tier (>= 3 repeats when available, else >= 2)
    let chorus_thresh = if max_freq >= 3 { 3 } else { 2 };

    // Assign each line a role class: 2 = Chorus, 1 = Secondary Repeated (Pre-Chorus/Refrain), 0 = Unique (Verse/Bridge)
    let mut roles: Vec<u8> = lines
        .iter()
        .map(|l| {
            let f = freq_of(&l.norm);
            if max_freq >= 2 && f >= chorus_thresh {
                2u8
            } else if f >= 2 {
                1u8
            } else {
                0u8
            }
        })
        .collect();

    // Smooth isolated 1-line role blips inside a contiguous stanza
    for i in 1..roles.len().saturating_sub(1) {
        if roles[i - 1] == roles[i + 1] && roles[i] != roles[i - 1] {
            roles[i] = roles[i - 1];
        }
    }

    // 3. Split into stanzas on: role-class changes, explicit blank lines, or true instrumental breaks.
    let mut stanzas: Vec<(usize, usize, u8)> = Vec::new(); // (start_idx, end_idx_excl, role)
    let mut st_start = 0usize;
    for i in 1..lines.len() {
        let gap = lines[i].time_sec - lines[i - 1].time_sec;
        let role_changed = roles[i] != roles[i - 1];
        let is_break = gap >= break_gap || lines[i].after_blank;
        if role_changed || is_break {
            stanzas.push((st_start, i, roles[st_start]));
            st_start = i;
        }
    }
    stanzas.push((st_start, lines.len(), roles[st_start]));

    // Merge consecutive identical Chorus stanzas (e.g. double/triple final chorus with no gap)
    let mut merged: Vec<(usize, usize, u8)> = Vec::new();
    for st in stanzas {
        if let Some(prev) = merged.last_mut() {
            let gap = lines[st.0].time_sec - lines[prev.1 - 1].time_sec;
            if prev.2 == 2 && st.2 == 2 && gap < break_gap {
                prev.1 = st.1;
                continue;
            }
            // Merge tiny 1-line orphan into previous non-chorus stanza if very short
            if st.1 - st.0 == 1 && st.2 != 2 && prev.2 != 2 && gap < break_gap {
                prev.1 = st.1;
                continue;
            }
        }
        merged.push(st);
    }

    // 4. Label each stanza cleanly: Intro, Verse N, Pre-Chorus, Chorus N, Bridge, Outro
    let mut sections: Vec<LyricSection> = Vec::new();
    let first_t = lines[merged[0].0].time_sec;
    if first_t >= (bar_sec * 3.0).max(6.0) {
        sections.push(LyricSection {
            start_sec: 0.0,
            label: "Intro".to_string(),
        });
    }

    let mut verse_n = 0u32;
    let mut chorus_n = 0u32;

    for (si, &(i0, i1, role)) in merged.iter().enumerate() {
        let start_sec = if si == 0 && sections.is_empty() { 0.0 } else { lines[i0].time_sec };
        let next_start = merged
            .get(si + 1)
            .map(|&(ni0, _, _)| lines[ni0].time_sec)
            .unwrap_or(duration_sec);
        let dur = (next_start - start_sec).max(1.0);
        let n_lines = i1 - i0;
        let next_is_chorus = merged.get(si + 1).map(|s| s.2 == 2).unwrap_or(false);
        let prev_is_non_chorus = si > 0 && merged[si - 1].2 != 2;

        let label = if role == 2 {
            chorus_n += 1;
            format!("Chorus {chorus_n}")
        } else if next_is_chorus && prev_is_non_chorus && n_lines <= 3 && dur <= bar_sec * 6.5 {
            "Pre-Chorus".to_string()
        } else if chorus_n >= 2 && role == 0 && si + 1 < merged.len() && dur <= bar_sec * 10.0 {
            "Bridge".to_string()
        } else {
            verse_n += 1;
            format!("Verse {verse_n}")
        };

        sections.push(LyricSection { start_sec, label });
    }

    // Add Outro if there's a substantial instrumental tail after the final lyric line
    if let Some(last_ln) = lines.last() {
        let tail = duration_sec - last_ln.time_sec;
        if tail >= (bar_sec * 4.5).max(10.0) {
            sections.push(LyricSection {
                start_sec: (last_ln.time_sec + bar_sec * 1.5).min(duration_sec - 2.0),
                label: "Outro".to_string(),
            });
        }
    }

    sections
}

/// Try loading a sidecar `.lrc` file next to the audio file (e.g. `song.wav` -> `song.lrc`).
pub fn load_sidecar_lrc(audio_path: &str) -> Option<String> {
    let p = Path::new(audio_path).with_extension("lrc");
    std::fs::read_to_string(p).ok().filter(|s| !s.trim().is_empty())
}

/// Read artist & title tags from an audio file via `ffprobe` (if available).
pub fn probe_track_query(audio_path: &str) -> Option<String> {
    let ffprobe = ["/opt/homebrew/bin/ffprobe", "/usr/local/bin/ffprobe", "ffprobe"]
        .into_iter()
        .find(|p| *p == "ffprobe" || Path::new(p).exists())?;
    let out = Command::new(ffprobe)
        .args(["-v", "quiet", "-print_format", "json", "-show_format", audio_path])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let tags = val.get("format")?.get("tags")?;
    let title = tags.get("title").or_else(|| tags.get("TITLE")).and_then(|v| v.as_str()).unwrap_or("").trim();
    let artist = tags.get("artist").or_else(|| tags.get("ARTIST")).and_then(|v| v.as_str()).unwrap_or("").trim();
    if !title.is_empty() && !artist.is_empty() {
        Some(format!("{artist} {title}"))
    } else if !title.is_empty() {
        Some(title.to_string())
    } else {
        None
    }
}

fn url_encode_query(q: &str) -> String {
    let mut out = String::with_capacity(q.len() * 2);
    for b in q.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Fetch synced `.lrc` lyrics from LRCLIB (free, public, no API key) using macOS `curl`.
/// Picks the match whose duration is closest to `duration_sec`.
pub fn fetch_lrclib_synced(query: &str, duration_sec: f32) -> Result<(String, String), String> {
    let q = query.trim();
    if q.is_empty() {
        return Err("Enter artist & track name to look up lyrics".into());
    }
    let url = format!("https://lrclib.net/api/search?q={}", url_encode_query(q));
    let out = Command::new("/usr/bin/curl")
        .args(["-fsSL", "--max-time", "6", "-A", "DithrStudio/0.3", &url])
        .output()
        .map_err(|e| format!("curl error: {e}"))?;
    if !out.status.success() {
        return Err("LRCLIB lookup failed (offline or network error)".into());
    }
    let items: Vec<LrcLibItem> = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Invalid LRCLIB JSON: {e}"))?;

    let best = items
        .into_iter()
        .filter_map(|it| {
            let lrc = it.synced_lyrics.filter(|s| !s.trim().is_empty())?;
            let dur = it.duration.unwrap_or(duration_sec);
            let diff = (dur - duration_sec).abs();
            let title = format!(
                "{} – {}",
                it.artist_name.unwrap_or_default(),
                it.track_name.unwrap_or_default()
            );
            Some((diff, title, lrc))
        })
        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    match best {
        Some((diff, title, lrc)) if diff < 25.0 || duration_sec < 1.0 => Ok((title, lrc)),
        Some((_, title, lrc)) => Ok((title, lrc)),
        None => Err(format!("No synced lyrics found for \"{q}\"")),
    }
}

/// Lightweight deterministic lyric sentiment scorer returning `(valence in [-1, 1], mood_tag)`.
/// Blends with harmonic major/minor detection to steer taste-ranked palette selection.
pub fn score_lyric_sentiment(lines: &[LyricLine]) -> (f32, &'static str) {
    const POS: &[&str] = &[
        "love", "light", "bright", "sun", "shine", "happy", "smile", "dance", "joy", "free",
        "dream", "gold", "golden", "sweet", "warm", "heart", "alive", "high", "fly", "magic",
        "good", "best", "forever", "together", "kiss", "star", "stars", "hope", "glow", "heaven",
        "paradise", "celebrate", "beautiful", "fire", "rise", "up", "yeah", "hey",
    ];
    const NEG: &[&str] = &[
        "dark", "night", "cold", "alone", "lonely", "cry", "crying", "tears", "pain", "hurt",
        "broken", "dead", "die", "death", "shadow", "shadows", "ghost", "black", "grey", "gray",
        "rain", "storm", "lost", "empty", "fade", "fall", "falling", "fear", "hate", "bleed",
        "blood", "scar", "burn", "ash", "ashes", "void", "coldest", "goodbye", "never", "leave",
        "gone", "silence", "drown", "sink", "heavy", "winter", "midnight", "hell", "sad",
    ];
    let mut pos = 0.0f32;
    let mut neg = 0.0f32;
    let mut words = 0.0f32;
    for l in lines {
        for w in l.norm.split_whitespace() {
            words += 1.0;
            if POS.contains(&w) {
                pos += 1.0;
            } else if NEG.contains(&w) {
                neg += 1.0;
            }
        }
    }
    if words < 4.0 || (pos + neg) < 1.0 {
        return (0.0, "Neutral");
    }
    let raw = (pos - neg) / (pos + neg + 3.0);
    let val = (raw * 1.35).clamp(-1.0, 1.0);
    let tag = if val >= 0.42 {
        "Euphoric"
    } else if val >= 0.14 {
        "Warm"
    } else if val <= -0.42 {
        "Nocturnal"
    } else if val <= -0.14 {
        "Melancholic"
    } else {
        "Stark"
    };
    (val, tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_and_groups_verse_chorus_stanzas() {
        let sample = "\
[00:18.20] We're no strangers to love
[00:22.40] You know the rules and so do I
[00:26.60] A full commitment's what I'm thinking of
[00:30.80] You wouldn't get this from any other guy

[00:43.20] Never gonna give you up
[00:45.30] Never gonna let you down
[00:47.50] Never gonna run around and desert you

[01:00.50] We've known each other for so long
[01:04.70] Your heart's been aching but you're too shy to say it

[01:25.40] Never gonna give you up
[01:27.50] Never gonna let you down
[01:29.70] Never gonna run around and desert you
";
        let lines = parse_lrc(sample);
        assert_eq!(lines.len(), 12);
        let secs = group_lyrics_into_sections(&lines, 180.0, 2.11);
        assert!(secs.iter().any(|s| s.label == "Intro"), "secs: {:?}", secs);
        assert!(secs.iter().any(|s| s.label.starts_with("Verse")), "secs: {:?}", secs);
        assert!(secs.iter().any(|s| s.label.starts_with("Chorus")), "secs: {:?}", secs);
    }
}
