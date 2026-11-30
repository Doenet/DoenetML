#!/usr/bin/env bash
# Block an issue/PR number in a pull-request title.
# See AGENTS.md: don't put the issue number in the PR title. Squash-merge
# appends " (#<PR-number>)" automatically, so "fix: ... (#1179)" becomes
# "fix: ... (#1179) (#1182)" after merge. Reference issues from the PR body.
#
# Reads the PreToolUse hook JSON on stdin and inspects the Bash command. Only
# the --title value (or a gh api `title` field) is examined (never the body, which legitimately references
# issues, e.g. "Closes #1179"). Exits 2 (blocking the tool call) on a match.
set -uo pipefail

input=$(cat)
cmd=$(printf '%s' "$input" | jq -r '.tool_input.command // ""' 2>/dev/null)
[ -n "$cmd" ] || exit 0

# pr create / pr edit set a title, and so does gh api creating or editing a
# PR (repos/<o>/<r>/pulls or .../pulls/<n>) with a `title` field.
title=""
case "$cmd" in
*"gh pr create"* | *"gh pr edit"*)
    # Extract the --title / -t / --title= value. A title is always inline on
    # the command line (there is no --title-file).
    title=$(printf '%s' "$cmd" |
        grep -oE -- '(--title[ =]|-t[ =])("[^"]*"|'\''[^'\'']*'\''|[^[:space:]]+)' |
        head -n1 |
        sed -E 's/^(--title|-t)[ =]//')
    ;;
*"gh api"*)
    # gh_api_pr_fields.py reads the call as gh does and lists the `title`
    # fields of a gh api call that creates or edits a PR; a title given with
    # -F title=@<file> is read from that file (stdin can't be checked).
    hook_dir=$(dirname "$0")
    command -v python3 >/dev/null 2>&1 || exit 0
    [ -f "$hook_dir/gh_api_pr_fields.py" ] || exit 0
    fields=$(printf '%s' "$cmd" | python3 "$hook_dir/gh_api_pr_fields.py") || exit 0
    titles=$(printf '%s\n' "$fields" | jq -c 'select(.key == "title")' 2>/dev/null)
    [ -n "$titles" ] || exit 0
    title=$(printf '%s\n' "$titles" | while IFS= read -r t; do
        f=$(printf '%s' "$t" | jq -r '.file // empty')
        if [ -z "$f" ]; then
            printf '%s' "$t" | jq -r '.value'
        elif [ "$f" != "-" ] && [ -f "$f" ]; then
            cat "$f"
        fi
        echo
    done)
    ;;
*) exit 0 ;;
esac
title=${title%\"}
title=${title#\"}
title=${title%\'}
title=${title#\'}
[ -n "$title" ] || exit 0

if printf '%s' "$title" | grep -qE '#[0-9]+'; then
    cat >&2 <<EOF
Blocked: PR title contains an issue/PR number.

AGENTS.md: don't put the issue number in the PR title. Squash-merge appends
" (#<PR-number>)" automatically, so "... (#1179)" becomes "... (#1179) (#1182)"
after merge. Drop the "#<number>" from the title and reference the issue from
the PR body instead (e.g. "Closes #1179.").
EOF
    exit 2
fi
exit 0
