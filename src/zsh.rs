pub const ZSH_INIT_SCRIPT: &str = r#"# kagekey - Zero-bloat predictive inline autosuggestions for Zsh
# Load with: eval "$(kagekey init zsh)"

(( $+functions[_kagekey_preexec] )) && return 0

typeset -g KAGEKEY_HIGHLIGHT_STYLE="${KAGEKEY_HIGHLIGHT_STYLE:-fg=8}"
typeset -g KAGEKEY_BUFFER_MAX_SIZE="${KAGEKEY_BUFFER_MAX_SIZE:-256}"
typeset -g KAGEKEY_FUZZY_PREFIX="${KAGEKEY_FUZZY_PREFIX:-  → }"
typeset -g KAGEKEY_IGNORE_FAILED="${KAGEKEY_IGNORE_FAILED:-1}"
typeset -g _KAGEKEY_BIN="${KAGEKEY_BIN:-kagekey}"
typeset -g _KAGEKEY_LAST_CMD=""
typeset -g _KAGEKEY_SUGGESTION=""
typeset -ga _KAGEKEY_ALTERNATIVES=()
typeset -gi _KAGEKEY_ALT_IDX=1
typeset -g _KAGEKEY_HIGHLIGHT_TAG=""

_kagekey_clear() {
    if [[ -n "$_KAGEKEY_HIGHLIGHT_TAG" ]]; then
        region_highlight=("${(@)region_highlight:#$_KAGEKEY_HIGHLIGHT_TAG}")
        _KAGEKEY_HIGHLIGHT_TAG=""
    fi
    POSTDISPLAY=""
    _KAGEKEY_SUGGESTION=""
    _KAGEKEY_ALTERNATIVES=()
    _KAGEKEY_ALT_IDX=1
}

_kagekey_render() {
    if [[ -n "$_KAGEKEY_HIGHLIGHT_TAG" ]]; then
        region_highlight=("${(@)region_highlight:#$_KAGEKEY_HIGHLIGHT_TAG}")
        _KAGEKEY_HIGHLIGHT_TAG=""
    fi

    if [[ -z "$_KAGEKEY_SUGGESTION" ]] || (( CURSOR != $#BUFFER )); then
        POSTDISPLAY=""
        return
    fi

    local suffix=""
    if [[ "$_KAGEKEY_SUGGESTION" == "$BUFFER"* ]]; then
        suffix="${_KAGEKEY_SUGGESTION#$BUFFER}"
    else
        suffix="${KAGEKEY_FUZZY_PREFIX}${_KAGEKEY_SUGGESTION}"
    fi

    POSTDISPLAY="$suffix"
    _KAGEKEY_LAST_BUFFER="$BUFFER"
    if [[ -n "$POSTDISPLAY" ]]; then
        local start=$#BUFFER
        local end=$(( start + $#POSTDISPLAY ))
        _KAGEKEY_HIGHLIGHT_TAG="$start $end $KAGEKEY_HIGHLIGHT_STYLE"
        region_highlight+=("$_KAGEKEY_HIGHLIGHT_TAG")
    fi
}

_kagekey_fetch() {
    if (( $#BUFFER > KAGEKEY_BUFFER_MAX_SIZE )); then
        _kagekey_clear
        return
    fi

    # Fast in-RAM cache hit: reuse current suggestion if it still prefix-matches BUFFER
    if [[ -n "$BUFFER" ]] && [[ -n "$_KAGEKEY_SUGGESTION" ]] && [[ "$_KAGEKEY_SUGGESTION" == "$BUFFER"* ]] && [[ "$_KAGEKEY_SUGGESTION" != "$BUFFER" ]]; then
        _kagekey_render
        return
    fi

    local out
    out="$("$_KAGEKEY_BIN" suggest --cwd "$PWD" --prev "$_KAGEKEY_LAST_CMD" --limit 5 -- "$BUFFER" 2>/dev/null)"
    if [[ -z "$out" ]]; then
        _kagekey_clear
        return
    fi

    local sep=$'\x1e'
    _KAGEKEY_ALTERNATIVES=("${(@ps:$sep:)out}")
    # Drop trailing empty element from trailing separator
    if [[ -z "${_KAGEKEY_ALTERNATIVES[-1]}" ]]; then
        _KAGEKEY_ALTERNATIVES=("${(@)_KAGEKEY_ALTERNATIVES[1,-2]}")
    fi
    if (( ${#_KAGEKEY_ALTERNATIVES[@]} == 0 )); then
        _kagekey_clear
        return
    fi
    _KAGEKEY_ALT_IDX=1
    _KAGEKEY_SUGGESTION="${_KAGEKEY_ALTERNATIVES[1]}"
    _kagekey_render
}

_kagekey_accept() {
    if [[ -n "$_KAGEKEY_SUGGESTION" ]] && (( CURSOR == $#BUFFER )); then
        BUFFER="$_KAGEKEY_SUGGESTION"
        CURSOR=$#BUFFER
        _kagekey_clear
    else
        zle .$WIDGET
    fi
}

_kagekey_accept_eol() {
    if [[ -n "$_KAGEKEY_SUGGESTION" ]] && (( CURSOR == $#BUFFER )); then
        BUFFER="$_KAGEKEY_SUGGESTION"
        CURSOR=$#BUFFER
        _kagekey_clear
    else
        zle .$WIDGET
    fi
}

_kagekey_partial_accept() {
    if [[ -n "$_KAGEKEY_SUGGESTION" ]] && (( CURSOR == $#BUFFER )) && [[ "$_KAGEKEY_SUGGESTION" == "$BUFFER"* ]]; then
        local rest="${_KAGEKEY_SUGGESTION#$BUFFER}"
        local next_word="${rest%%[[:space:]]*}"
        if [[ -z "$next_word" ]]; then
            local spaces="${rest%%[^[:space:]]*}"
            local after="${rest#$spaces}"
            next_word="${spaces}${after%%[[:space:]]*}"
        fi
        BUFFER="${BUFFER}${next_word}"
        CURSOR=$#BUFFER
        _kagekey_render
    else
        zle .$WIDGET
    fi
}

_kagekey_cycle_next() {
    if (( ${#_KAGEKEY_ALTERNATIVES[@]} > 1 )); then
        _KAGEKEY_ALT_IDX=$(( (_KAGEKEY_ALT_IDX % ${#_KAGEKEY_ALTERNATIVES[@]}) + 1 ))
        _KAGEKEY_SUGGESTION="${_KAGEKEY_ALTERNATIVES[$_KAGEKEY_ALT_IDX]}"
        _kagekey_render
    fi
}

_kagekey_delete_suggestion() {
    if [[ -n "$_KAGEKEY_SUGGESTION" ]]; then
        local target="$_KAGEKEY_SUGGESTION"
        "$_KAGEKEY_BIN" delete -- "$target" >/dev/null 2>&1 &!
        _KAGEKEY_ALTERNATIVES=("${(@)_KAGEKEY_ALTERNATIVES:#$target}")
        if (( ${#_KAGEKEY_ALTERNATIVES[@]} > 0 )); then
            _KAGEKEY_ALT_IDX=1
            _KAGEKEY_SUGGESTION="${_KAGEKEY_ALTERNATIVES[1]}"
            _kagekey_render
        else
            _kagekey_clear
        fi
    fi
}

_kagekey_self_insert() {
    zle .self-insert
    _kagekey_fetch
}

_kagekey_backward_delete_char() {
    zle .backward-delete-char
    _kagekey_fetch
}

_kagekey_accept_line() {
    _kagekey_clear
    zle .accept-line
}

_kagekey_clear_widget() {
    _kagekey_clear
    zle .$WIDGET
}

_kagekey_bracketed_paste() {
    _kagekey_clear
    zle .bracketed-paste
    _kagekey_fetch
}

_kagekey_preexec() {
    local cmd="$1"
    if [[ -o histignorespace ]] && [[ "$cmd" == " "* ]]; then
        return
    fi
    if [[ -n "${HISTORY_IGNORE:-}" ]] && [[ "$cmd" == ${~HISTORY_IGNORE} ]]; then
        return
    fi
    if [[ "$KAGEKEY_IGNORE_FAILED" == "0" ]] || [[ "$cmd" == exec\ * ]]; then
        "$_KAGEKEY_BIN" record --cwd "$PWD" --prev "$_KAGEKEY_LAST_CMD" -- "$cmd" >/dev/null 2>&1 &!
        _KAGEKEY_LAST_CMD="$cmd"
    else
        typeset -g _KAGEKEY_PENDING_CMD="$cmd"
        typeset -g _KAGEKEY_PENDING_CWD="$PWD"
    fi
}

_kagekey_precmd() {
    local last_status=$?
    if [[ -n "${_KAGEKEY_PENDING_CMD:-}" ]]; then
        if (( last_status == 0 )); then
            "$_KAGEKEY_BIN" record --cwd "$_KAGEKEY_PENDING_CWD" --prev "$_KAGEKEY_LAST_CMD" -- "$_KAGEKEY_PENDING_CMD" >/dev/null 2>&1 &!
            _KAGEKEY_LAST_CMD="$_KAGEKEY_PENDING_CMD"
        fi
        _KAGEKEY_PENDING_CMD=""
        _KAGEKEY_PENDING_CWD=""
    fi
}

_kagekey_bind_widgets() {
    zle -N self-insert _kagekey_self_insert
    zle -N backward-delete-char _kagekey_backward_delete_char
    zle -N forward-char _kagekey_accept
    zle -N vi-forward-char _kagekey_accept
    zle -N end-of-line _kagekey_accept_eol
    zle -N vi-end-of-line _kagekey_accept_eol
    zle -N forward-word _kagekey_partial_accept
    zle -N vi-forward-word _kagekey_partial_accept
    zle -N accept-line _kagekey_accept_line
    zle -N send-break _kagekey_clear_widget
    zle -N vi-cmd-mode _kagekey_clear_widget
    zle -N up-line-or-history _kagekey_clear_widget
    zle -N down-line-or-history _kagekey_clear_widget
    zle -N up-line-or-beginning-search _kagekey_clear_widget
    zle -N down-line-or-beginning-search _kagekey_clear_widget
    zle -N history-beginning-search-backward _kagekey_clear_widget
    zle -N history-beginning-search-forward _kagekey_clear_widget
    zle -N bracketed-paste _kagekey_bracketed_paste
    zle -N _kagekey_cycle_next
    zle -N _kagekey_delete_suggestion

    bindkey '^N' _kagekey_cycle_next
    bindkey '\e\t' _kagekey_cycle_next
    bindkey '^X' _kagekey_delete_suggestion
}

_kagekey_reapply_highlight() {
    if [[ -n "$POSTDISPLAY" ]] && [[ "$BUFFER" != "${_KAGEKEY_LAST_BUFFER:-}" ]]; then
        _kagekey_clear
        return
    fi
    if [[ -n "$_KAGEKEY_HIGHLIGHT_TAG" ]] && [[ -n "$POSTDISPLAY" ]]; then
        region_highlight=("${(@)region_highlight:#$_KAGEKEY_HIGHLIGHT_TAG}" "$_KAGEKEY_HIGHLIGHT_TAG")
    fi
}

autoload -Uz add-zsh-hook
add-zsh-hook preexec _kagekey_preexec
add-zsh-hook precmd _kagekey_precmd

autoload -Uz add-zle-hook-widget 2>/dev/null && \
    add-zle-hook-widget line-pre-redraw _kagekey_reapply_highlight

_kagekey_bind_widgets

if (( $+functions[zvm_init] )) || [[ -n "${ZVM_VERSION:-}" ]]; then
    zvm_after_init_commands+=(_kagekey_bind_widgets)
fi
"#;
