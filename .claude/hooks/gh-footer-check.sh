#!/usr/bin/env bash
# Enforce the Claude Code footer on agent-authored GitHub text.
# See AGENTS.md → "Agent-Authored GitHub Activity": gh issue/pr create &
# comment bodies, gh api posts to /comments, /replies, or /reviews, and a PR
# description written with gh api (creating or editing a PR), must end with
# the footer so reviewers can see the text was generated.
#
# Reads the PreToolUse hook JSON on stdin, inspects the Bash command, and
# exits 2 (blocking the tool call) when a matching gh command lacks the footer.
set -uo pipefail

FOOTER_URL="https://claude.com/claude-code"

input=$(cat)
cmd=$(printf '%s' "$input" | jq -r '.tool_input.command // ""' 2>/dev/null)
[ -n "$cmd" ] || exit 0

# Is this one of the gh commands that posts agent-authored text?
is_posting=0
case "$cmd" in
    *"gh issue create"* | *"gh issue comment"* | *"gh pr create"* | *"gh pr comment"*)
        is_posting=1
        ;;
esac
# gh api write (not a read) to a comment/reply/review endpoint. A write
# supplies a body via a field flag (-f/-F/--field/--raw-field/--input) or an
# explicit POST/PUT/PATCH method; a plain GET (e.g. listing comments) must NOT
# be gated. /reviews is included because a review POST carries inline comments
# plus a body, and review-body updates use PUT.
if printf '%s' "$cmd" | grep -q 'gh api' &&
    printf '%s' "$cmd" | grep -qE '/(comments|replies|reviews)([/?[:space:]"'\'']|$)' &&
    printf '%s' "$cmd" | grep -qE '([[:space:]](-f|-F|--field|--raw-field|--input)[ =]|(-X[ ]*|--method[ =])(POST|PUT|PATCH))'; then
    is_posting=1
fi

# gh api write of a pull request's description: creating a PR
# (repos/<o>/<r>/pulls) or editing one (repos/<o>/<r>/pulls/<n>) with a `body`
# field. gh_api_pr_fields.py reads the call as gh does (quoted or clustered
# flags, paths with spaces) and lists its body fields; each must carry the
# footer, inline or in the file `-F body=@<file>` reads.
hook_dir=$(dirname "$0")
if [ "$is_posting" -eq 0 ] &&
    printf '%s' "$cmd" | grep -q 'pulls' &&
    command -v python3 >/dev/null 2>&1 &&
    [ -f "$hook_dir/gh_api_pr_fields.py" ]; then
    fields=$(printf '%s' "$cmd" | python3 "$hook_dir/gh_api_pr_fields.py") || fields=""
    bodies=$(printf '%s\n' "$fields" | jq -c 'select(.key == "body")' 2>/dev/null)
    if [ -n "$bodies" ]; then
        missing=$(printf '%s\n' "$bodies" | while IFS= read -r b; do
            f=$(printf '%s' "$b" | jq -r '.file // empty')
            if [ -z "$f" ]; then
                v=$(printf '%s' "$b" | jq -r '.value')
                case "$v" in
                *"$FOOTER_URL"*) ;;
                *) echo "the inline body" ;;
                esac
            elif [ "$f" = "-" ]; then
                echo "a body read from stdin (it can't be checked; use a file)"
            elif ! grep -qF "$FOOTER_URL" "$f" 2>/dev/null; then
                echo "the file $f"
            fi
        done)
        [ -z "$missing" ] && exit 0
        cat >&2 <<EOF
Blocked: Claude Code footer missing from this pull request description
(missing from: $missing).

AGENTS.md ("Agent-Authored GitHub Activity") requires that a PR description
written with gh api ends with:

🤖 Generated with [Claude Code]($FOOTER_URL)

Write the description to a file that ends with that line and pass it with
-F body=@<file>.
EOF
        exit 2
    fi
fi

[ "$is_posting" -eq 1 ] || exit 0

# 1) Footer present inline (covers --body, -f body=, and heredocs).
case "$cmd" in
*"$FOOTER_URL"*) exit 0 ;;
esac

# 2) Body supplied from a file. For gh issue/pr that's --body-file/-F; for
#    gh api (which sends a JSON payload) it's --input. Inspect the referenced
#    file(s) for the footer. A "-" path (stdin) is not a file, so it is skipped.
if printf '%s' "$cmd" | grep -q 'gh api'; then
    paths=$(printf '%s' "$cmd" |
        grep -oE -- '(--input[ =]|(-F|--field)[ =]body=@)[^[:space:]]+' |
        sed -E 's/^(--input[ =]|(-F|--field)[ =]body=@)//')
else
    paths=$(printf '%s' "$cmd" |
        grep -oE -- '(--body-file[ =]|-F[ =])[^[:space:]]+' |
        sed -E 's/^(--body-file|-F)[ =]//')
fi
for p in $paths; do
    p=${p%\"}
    p=${p#\"}
    p=${p%\'}
    p=${p#\'}
    if [ -f "$p" ] && grep -qF "$FOOTER_URL" "$p" 2>/dev/null; then
        exit 0
    fi
done

cat >&2 <<EOF
Blocked: Claude Code footer missing from this gh command.

AGENTS.md ("Agent-Authored GitHub Activity") requires that gh issue/pr
create & comment bodies, gh api posts to /comments, /replies, or
/reviews, and PR descriptions written with gh api, end with:

🤖 Generated with [Claude Code]($FOOTER_URL)

Add that line to the --body / -f body= / --body-file / -F body=@file
content and re-run.
EOF
exit 2
