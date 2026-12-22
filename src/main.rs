mod engine;
mod store;
mod zsh;

use std::env;
use std::path::PathBuf;
use std::process;

use store::{
    default_store_path, default_zsh_history_path, delete_command, import_zsh_history,
    load_entries, now_secs, prune_history, record_entry, HistoryEntry,
};

fn print_help() {
    println!(
        "kagekey {} - Zero-bloat, predictive inline autosuggestions for Zsh

USAGE:
    kagekey <COMMAND> [OPTIONS]

COMMANDS:
    init zsh                      Print Zsh ZLE integration script
    suggest [OPTIONS] [--] <BUF>  Return ranked suggestions for buffer
    record  [OPTIONS] [--] <CMD>  Record a command into local history
    import  [--file <PATH>]       Import existing zsh history
    prune   [--keep <N>]          Keep only the most recent N entries (default: 10000)
    delete  [--] <CMD>            Remove all occurrences of CMD from history
    stats                         Show local history statistics
    doctor                        Diagnose local setup and history store
    help                          Show this help message
    version                       Show version",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return;
    }

    match args[0].as_str() {
        "help" | "-h" | "--help" => print_help(),
        "version" | "-V" | "--version" => println!("kagekey {}", env!("CARGO_PKG_VERSION")),
        "init" => {
            if args.get(1).map(|s| s.as_str()) == Some("zsh") {
                print!("{}", zsh::ZSH_INIT_SCRIPT);
            } else {
                eprintln!("Usage: kagekey init zsh");
                process::exit(1);
            }
        }
        "suggest" => cmd_suggest(&args[1..]),
        "record" => cmd_record(&args[1..]),
        "import" => cmd_import(&args[1..]),
        "prune" => cmd_prune(&args[1..]),
        "delete" | "clean" => cmd_delete(&args[1..]),
        "stats" => cmd_stats(),
        "doctor" => cmd_doctor(),
        other => {
            eprintln!("Unknown command: {other}");
            process::exit(1);
        }
    }
}

fn cmd_suggest(args: &[String]) {
    let mut cwd = String::new();
    let mut prev = String::new();
    let mut limit = 5usize;
    let mut buffer = String::new();
    let mut i = 0;
    let mut after_dash = false;

    while i < args.len() {
        if !after_dash && args[i] == "--" {
            after_dash = true;
            i += 1;
            continue;
        }
        if !after_dash {
            match args[i].as_str() {
                "--cwd" if i + 1 < args.len() => {
                    cwd = args[i + 1].clone();
                    i += 2;
                    continue;
                }
                "--prev" if i + 1 < args.len() => {
                    prev = args[i + 1].clone();
                    i += 2;
                    continue;
                }
                "--limit" if i + 1 < args.len() => {
                    limit = args[i + 1].parse().unwrap_or(5);
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        buffer = args[i].clone();
        i += 1;
    }

    let path = default_store_path();
    let entries = load_entries(&path).unwrap_or_default();
    let suggestions = engine::suggest(&entries, &buffer, &cwd, &prev, now_secs(), limit);
    for s in suggestions {
        print!("{}\x1e", s.cmd);
    }
}

fn cmd_record(args: &[String]) {
    let mut cwd = String::new();
    let mut prev = String::new();
    let mut cmd = String::new();
    let mut i = 0;
    let mut after_dash = false;

    while i < args.len() {
        if !after_dash && args[i] == "--" {
            after_dash = true;
            i += 1;
            continue;
        }
        if !after_dash {
            match args[i].as_str() {
                "--cwd" if i + 1 < args.len() => {
                    cwd = args[i + 1].clone();
                    i += 2;
                    continue;
                }
                "--prev" if i + 1 < args.len() => {
                    prev = args[i + 1].clone();
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        cmd = args[i].clone();
        i += 1;
    }

    // ignorespace: skip recording commands starting with a space (may contain secrets)
    if cmd.starts_with(' ') || cmd.trim().is_empty() {
        return;
    }

    let entry = HistoryEntry {
        timestamp: now_secs(),
        cwd,
        prev_cmd: prev,
        cmd,
    };
    if let Err(e) = record_entry(&default_store_path(), &entry) {
        eprintln!("kagekey record error: {e}");
        process::exit(1);
    }
    let limit = env::var("KAGEKEY_HISTORY_LIMIT")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(10_000);
    if limit > 0 {
        let path = default_store_path();
        if let Ok(entries) = load_entries(&path) {
            if entries.len() > limit + (limit / 10).max(1) {
                let _ = prune_history(&path, limit);
            }
        }
    }
}

fn cmd_doctor() {
    let store = default_store_path();
    let exe = env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let limit = env::var("KAGEKEY_HISTORY_LIMIT").unwrap_or_else(|_| "10000 (default)".to_string());
    let delete_key = env::var("KAGEKEY_DELETE_KEY").unwrap_or_else(|_| "^X^D (default)".to_string());

    println!("kagekey {} doctor", env!("CARGO_PKG_VERSION"));
    println!("  binary:      {exe}");
    println!("  store:       {}", store.display());
    if store.exists() {
        match load_entries(&store) {
            Ok(entries) => println!("  entries:     {} (readable)", entries.len()),
            Err(e) => println!("  entries:     ERROR reading store: {e}"),
        }
    } else {
        println!("  entries:     store not created yet (run `kagekey import` or execute a command)");
    }
    println!("  limit:       {limit}");
    println!("  delete_key:  {delete_key}");
    println!("  shell hint:  eval \"$(kagekey init zsh)\" in ~/.zshrc");
}

fn cmd_import(args: &[String]) {
    let mut hist_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--file" && i + 1 < args.len() {
            hist_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
            continue;
        }
        i += 1;
    }
    let hist = hist_path.unwrap_or_else(default_zsh_history_path);
    let store = default_store_path();
    match import_zsh_history(&hist, &store) {
        Ok(count) => println!("Imported {count} commands from {}", hist.display()),
        Err(e) => {
            eprintln!("kagekey import error: {e}");
            process::exit(1);
        }
    }
}

fn cmd_prune(args: &[String]) {
    let mut keep = 10_000usize;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--keep" && i + 1 < args.len() {
            keep = args[i + 1].parse().unwrap_or(10_000);
            i += 2;
            continue;
        }
        i += 1;
    }
    match prune_history(&default_store_path(), keep) {
        Ok((before, after)) => println!("Pruned history: {before} -> {after} entries"),
        Err(e) => {
            eprintln!("kagekey prune error: {e}");
            process::exit(1);
        }
    }
}

fn cmd_delete(args: &[String]) {
    let mut target: Option<&str> = None;
    let mut after_dash = false;
    for arg in args {
        if !after_dash && arg == "--" {
            after_dash = true;
            continue;
        }
        if !after_dash && arg.starts_with('-') {
            eprintln!("Unknown option: {arg}");
            eprintln!("Usage: kagekey delete [--] <CMD>");
            process::exit(1);
        }
        target = Some(arg.as_str());
    }
    let Some(cmd) = target else {
        eprintln!("Usage: kagekey delete [--] <CMD>");
        process::exit(1);
    };
    match delete_command(&default_store_path(), cmd) {
        Ok(removed) => println!("Removed {removed} matching entries"),
        Err(e) => {
            eprintln!("kagekey delete error: {e}");
            process::exit(1);
        }
    }
}

fn cmd_stats() {
    let store = default_store_path();
    let entries = load_entries(&store).unwrap_or_default();
    let size_bytes = std::fs::metadata(&store).map(|m| m.len()).unwrap_or(0);
    let mut counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for e in &entries {
        *counts.entry(e.cmd.as_str()).or_insert(0) += 1;
    }
    let mut top: Vec<(&str, usize)> = counts.iter().map(|(&k, &v)| (k, v)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    top.truncate(5);

    println!("Store: {}", store.display());
    println!("File size: {} bytes", size_bytes);
    println!("Total recorded commands: {}", entries.len());
    println!("Unique commands: {}", counts.len());
    if !top.is_empty() {
        println!("Top 5 commands:");
        for (i, (cmd, count)) in top.iter().enumerate() {
            println!("  {}. {} ({})", i + 1, cmd, count);
        }
    }
}
