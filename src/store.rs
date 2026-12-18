use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub timestamp: u64,
    pub cwd: String,
    pub prev_cmd: String,
    pub cmd: String,
}

pub fn default_store_path() -> PathBuf {
    if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("kagekey").join("history.tsv");
        }
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("kagekey")
        .join("history.tsv")
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn record_entry(path: &Path, entry: &HistoryEntry) -> std::io::Result<()> {
    if entry.cmd.trim().is_empty() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new().create(true).append(true).open(path)?;
    let mut writer = BufWriter::new(file);
    writeln!(
        writer,
        "{}\t{}\t{}\t{}",
        entry.timestamp,
        escape_field(&entry.cwd),
        escape_field(&entry.prev_cmd),
        escape_field(&entry.cmd)
    )?;
    writer.flush()
}

pub fn load_entries(path: &Path) -> std::io::Result<Vec<HistoryEntry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut entries = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(4, '\t');
        let Some(ts_str) = parts.next() else { continue };
        let Some(cwd_str) = parts.next() else { continue };
        let Some(prev_str) = parts.next() else { continue };
        let Some(cmd_str) = parts.next() else { continue };
        let timestamp = ts_str.parse::<u64>().unwrap_or(0);
        entries.push(HistoryEntry {
            timestamp,
            cwd: unescape_field(cwd_str),
            prev_cmd: unescape_field(prev_str),
            cmd: unescape_field(cmd_str),
        });
    }
    Ok(entries)
}

pub fn default_zsh_history_path() -> PathBuf {
    if let Ok(histfile) = env::var("HISTFILE") {
        if !histfile.is_empty() {
            return PathBuf::from(histfile);
        }
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".zsh_history")
}

pub fn import_zsh_history(hist_path: &Path, store_path: &Path) -> std::io::Result<usize> {
    if !hist_path.exists() {
        return Ok(0);
    }
    let existing = load_entries(store_path).unwrap_or_default();
    let max_ts = existing.iter().map(|e| e.timestamp).max().unwrap_or(0);

    let bytes = fs::read(hist_path)?;
    let content = String::from_utf8_lossy(&bytes);
    let mut imported = 0usize;
    let mut prev_cmd = String::new();
    let mut pending_ts: Option<u64> = None;
    let mut pending_cmd = String::new();

    if let Some(parent) = store_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new().create(true).append(true).open(store_path)?;
    let mut writer = BufWriter::new(file);

    for raw_line in content.lines() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if !pending_cmd.is_empty() {
            pending_cmd.push('\n');
            if let Some(stripped) = line.strip_suffix('\\') {
                pending_cmd.push_str(stripped);
                continue;
            } else {
                pending_cmd.push_str(line);
                let cmd = pending_cmd.trim().to_string();
                let ts = pending_ts.unwrap_or_else(now_secs);
                if !cmd.is_empty() && ts > max_ts {
                    writeln!(
                        writer,
                        "{}\t\t{}\t{}",
                        ts,
                        escape_field(&prev_cmd),
                        escape_field(&cmd)
                    )?;
                    prev_cmd = cmd;
                    imported += 1;
                } else if !cmd.is_empty() {
                    prev_cmd = cmd;
                }
                pending_cmd.clear();
                pending_ts = None;
                continue;
            }
        }

        let (ts, cmd_part) = if let Some(rest) = line.strip_prefix(": ") {
            if let Some(semi_idx) = rest.find(';') {
                let meta = &rest[..semi_idx];
                let ts = meta
                    .split(':')
                    .next()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or_else(now_secs);
                (ts, &rest[semi_idx + 1..])
            } else {
                (now_secs(), line)
            }
        } else {
            (now_secs(), line)
        };

        if let Some(stripped) = cmd_part.strip_suffix('\\') {
            pending_ts = Some(ts);
            pending_cmd.push_str(stripped);
        } else {
            let cmd = cmd_part.trim().to_string();
            if !cmd.is_empty() && ts > max_ts {
                writeln!(
                    writer,
                    "{}\t\t{}\t{}",
                    ts,
                    escape_field(&prev_cmd),
                    escape_field(&cmd)
                )?;
                prev_cmd = cmd;
                imported += 1;
            } else if !cmd.is_empty() {
                prev_cmd = cmd;
            }
        }
    }

    if !pending_cmd.is_empty() {
        let cmd = pending_cmd.trim().to_string();
        let ts = pending_ts.unwrap_or_else(now_secs);
        if !cmd.is_empty() && ts > max_ts {
            writeln!(
                writer,
                "{}\t\t{}\t{}",
                ts,
                escape_field(&prev_cmd),
                escape_field(&cmd)
            )?;
            imported += 1;
        }
    }

    writer.flush()?;
    Ok(imported)
}

pub fn prune_history(store_path: &Path, keep: usize) -> std::io::Result<(usize, usize)> {
    let entries = load_entries(store_path)?;
    let total = entries.len();
    if total <= keep {
        return Ok((total, total));
    }
    let kept = &entries[total - keep..];
    if let Some(parent) = store_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = store_path.with_extension(format!("tsv.tmp.{}", std::process::id()));
    {
        let file = File::create(&tmp)?;
        let mut writer = BufWriter::new(file);
        for e in kept {
            writeln!(
                writer,
                "{}\t{}\t{}\t{}",
                e.timestamp,
                escape_field(&e.cwd),
                escape_field(&e.prev_cmd),
                escape_field(&e.cmd)
            )?;
        }
        writer.flush()?;
    }
    fs::rename(&tmp, store_path)?;
    Ok((total, kept.len()))
}

pub fn delete_command(store_path: &Path, target: &str) -> std::io::Result<usize> {
    let entries = load_entries(store_path)?;
    let before = entries.len();
    let filtered: Vec<&HistoryEntry> = entries.iter().filter(|e| e.cmd != target).collect();
    let removed = before - filtered.len();
    if removed == 0 {
        return Ok(0);
    }
    let tmp = store_path.with_extension(format!("tsv.tmp.{}", std::process::id()));
    {
        let file = File::create(&tmp)?;
        let mut writer = BufWriter::new(file);
        for e in filtered {
            writeln!(
                writer,
                "{}\t{}\t{}\t{}",
                e.timestamp,
                escape_field(&e.cwd),
                escape_field(&e.prev_cmd),
                escape_field(&e.cmd)
            )?;
        }
        writer.flush()?;
    }
    fs::rename(&tmp, store_path)?;
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_escape() {
        let original = "echo \"a\tb\"\necho \\done";
        let escaped = escape_field(original);
        assert_eq!(unescape_field(&escaped), original);
    }
}
