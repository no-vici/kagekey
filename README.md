<p align="center">
  <img src="assets/kagekey.svg" width="96" alt="kagekey logo">
</p>

<h1 align="center">kagekey</h1>

<p align="center">
  <strong>Zero-bloat, predictive inline autosuggestions for Zsh.</strong><br>
  <em>Shadow-fast, pure Rust, keyboard-first.</em>
</p>

---

**kagekey** (*kage* = shadow) distills the predictive intelligence of [deja](https://github.com/Giammarco-Ferranti/deja) and the crisp ZLE ghost-text UX of [zsh-autosuggestions](https://github.com/zsh-users/zsh-autosuggestions) into a **single zero-dependency Rust binary**.

## Features

- **Zero-Bloat Pure Rust**: Single static binary, zero runtime dependencies, no background daemon required.
- **Prefix & Fuzzy Matching**: Type `gco` to match `git checkout -b feat` while preserving character order.
- **Frecency Scoring**: Combines frequency and exponential time decay so your most relevant commands surface first.
- **Directory Awareness**: Commands run in the current working directory rank higher when you return.
- **Sequence Prediction**: Learns command sequences (e.g., `make test` after `make build`).
- **Standard Zsh UX**: Keeps `Tab` untouched for native Zsh completion; use `→` / `End` to accept, `forward-word` (`Alt+→` / `Ctrl+→`) for partial accept, and `Ctrl+N` / `Alt+Tab` to cycle ranked alternatives.
- **History Exclusions**: Respects `HIST_IGNORE_SPACE` and `HISTORY_IGNORE`.

## Installation

### macOS (Homebrew)

Using the Homebrew Formula (builds from source):

```sh
brew tap no-vici/kagekey https://github.com/no-vici/kagekey
brew install kagekey
```

Or using the Homebrew Cask (pre-built universal macOS binary `.dmg`):

```sh
brew tap no-vici/kagekey https://github.com/no-vici/kagekey
brew install --cask kagekey
```

### From Source (Cargo)

```sh
cargo install --path .
```

### Zsh Setup

1. Import your existing Zsh history:

   ```sh
   kagekey import
   ```

2. Add to `~/.zshrc`:

   ```sh
   eval "$(kagekey init zsh)"
   ```

3. Restart Zsh:

   ```sh
   exec zsh
   ```

## Configuration

Set these environment variables in `~/.zshrc` before or after `eval "$(kagekey init zsh)"`:

| Variable | Default | Description |
| :--- | :--- | :--- |
| `KAGEKEY_HIGHLIGHT_STYLE` | `fg=8` | Zsh `zle_highlight` (`suffix:`) style for ghost text |
| `KAGEKEY_BUFFER_MAX_SIZE` | `256` | Disable suggestions when buffer exceeds this length |
| `KAGEKEY_FUZZY_PREFIX` | `"  → "` | Separator shown before fuzzy-matched suggestions |
| `KAGEKEY_IGNORE_FAILED` | `1` | Skip recording commands that exit with non-zero status (`0` to record all) |
| `KAGEKEY_HISTORY_LIMIT` | *(unset)* | Auto-prune `history.tsv` to this many recent entries when exceeded |

### Example (`~/.zshrc`)

```zsh
eval "$(kagekey init zsh)"

export KAGEKEY_HIGHLIGHT_STYLE="fg=#828699"
export KAGEKEY_BUFFER_MAX_SIZE=256
export KAGEKEY_FUZZY_PREFIX="  » "
export KAGEKEY_IGNORE_FAILED=1
export KAGEKEY_HISTORY_LIMIT=10000
```

## License

GPL-3.0
