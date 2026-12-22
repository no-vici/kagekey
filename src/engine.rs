use std::collections::HashMap;

use crate::store::HistoryEntry;

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub cmd: String,
    pub score: f64,
}

#[derive(Default)]
struct CommandStats {
    count: u64,
    last_ts: u64,
    cwd_hits: u64,
    seq_hits: u64,
}

/// Fuzzy subsequence match: returns Some(bonus) if all chars of `query` appear in `target` in order.
fn fuzzy_match_score(query: &str, target: &str) -> Option<f64> {
    if query.is_empty() {
        return Some(0.0);
    }
    let smart_case_insensitive = !query.chars().any(|c| c.is_uppercase());
    let q_chars: Vec<char> = if smart_case_insensitive {
        query.chars().flat_map(|c| c.to_lowercase()).collect()
    } else {
        query.chars().collect()
    };
    let t_chars: Vec<char> = if smart_case_insensitive {
        target.chars().flat_map(|c| c.to_lowercase()).collect()
    } else {
        target.chars().collect()
    };
    if q_chars.len() > t_chars.len() {
        return None;
    }

    let mut qi = 0usize;
    let mut consecutive = 0usize;
    let mut bonus = 0.0f64;
    let mut prev_matched = false;

    for (ti, &tc) in t_chars.iter().enumerate() {
        if qi < q_chars.len() && tc == q_chars[qi] {
            if prev_matched {
                consecutive += 1;
                bonus += 4.0 * (consecutive as f64);
            } else {
                consecutive = 0;
            }
            if ti == 0 || matches!(t_chars[ti - 1], ' ' | '-' | '_' | '/' | '.') {
                bonus += 6.0;
            }
            prev_matched = true;
            qi += 1;
        } else {
            prev_matched = false;
        }
    }

    if qi == q_chars.len() {
        // Prefer shorter targets for the same query
        let len_penalty = t_chars.len().saturating_sub(q_chars.len()) as f64 * 0.1;
        Some((bonus - len_penalty).max(1.0))
    } else {
        None
    }
}

const MAX_SUGGEST_LEN: usize = 120;

pub fn suggest(
    entries: &[HistoryEntry],
    buffer: &str,
    cwd: &str,
    prev_cmd: &str,
    now: u64,
    limit: usize,
) -> Vec<Suggestion> {
    if entries.is_empty() || limit == 0 {
        return Vec::new();
    }

    let mut stats_map: HashMap<&str, CommandStats> = HashMap::new();
    for entry in entries {
        let st = stats_map.entry(entry.cmd.as_str()).or_default();
        st.count += 1;
        if entry.timestamp > st.last_ts {
            st.last_ts = entry.timestamp;
        }
        if !cwd.is_empty() && entry.cwd == cwd {
            st.cwd_hits += 1;
        }
        if !prev_cmd.is_empty() && entry.prev_cmd == prev_cmd {
            st.seq_hits += 1;
        }
    }

    let exact_known = !buffer.is_empty() && stats_map.contains_key(buffer);
    let mut ranked: Vec<Suggestion> = Vec::new();

    for (cmd, st) in stats_map {
        if cmd == buffer
            || cmd.contains('\n')
            || cmd.contains('\r')
            || cmd.chars().count() > MAX_SUGGEST_LEN
        {
            continue;
        }

        let match_score = if buffer.is_empty() {
            // When buffer is empty, only suggest strong sequence predictions
            if st.seq_hits > 0 {
                20.0
            } else {
                continue;
            }
        } else if cmd.starts_with(buffer) {
            100.0
        } else if !exact_known && buffer.chars().count() >= 2 {
            if let Some(fuzzy) = fuzzy_match_score(buffer, cmd) {
                30.0 + fuzzy
            } else {
                continue;
            }
        } else {
            continue;
        };

        let age_hours = now.saturating_sub(st.last_ts) as f64 / 3600.0;
        let recency = 1.0 / (1.0 + age_hours / 24.0);
        let frecency = (st.count as f64).ln_1p() * 12.0 + recency * 25.0;
        let dir_boost = (st.cwd_hits as f64).ln_1p() * 18.0;
        let seq_boost = (st.seq_hits as f64).ln_1p() * 35.0;

        let total = match_score + frecency + dir_boost + seq_boost;
        ranked.push(Suggestion {
            cmd: cmd.to_string(),
            score: total,
        });
    }

    ranked.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmd.cmp(&b.cmd))
    });
    ranked.truncate(limit);
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ts: u64, cwd: &str, prev: &str, cmd: &str) -> HistoryEntry {
        HistoryEntry {
            timestamp: ts,
            cwd: cwd.to_string(),
            prev_cmd: prev.to_string(),
            cmd: cmd.to_string(),
        }
    }

    #[test]
    fn prefix_ranks_above_fuzzy() {
        let entries = vec![
            entry(100, "/repo", "", "git checkout main"),
            entry(100, "/repo", "", "git commit -m fix"),
        ];
        let res = suggest(&entries, "git ch", "/repo", "", 100, 5);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].cmd, "git checkout main");
    }

    #[test]
    fn fuzzy_matches_subsequence() {
        let entries = vec![entry(100, "/repo", "", "git checkout -b feat")];
        let res = suggest(&entries, "gco", "/repo", "", 100, 5);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].cmd, "git checkout -b feat");
    }

    #[test]
    fn directory_and_sequence_boost() {
        let entries = vec![
            entry(100, "/other", "", "make lint"),
            entry(100, "/app", "make build", "make test"),
        ];
        let res = suggest(&entries, "make ", "/app", "make build", 100, 5);
        assert_eq!(res[0].cmd, "make test");
    }
}
