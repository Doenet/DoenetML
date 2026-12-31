#!/usr/bin/env bash
# Enforce the Claude Code footer on agent-authored GitHub text.
# See AGENTS.md → "Agent-Authored GitHub Activity": gh issue/pr create &
# comment bodies, gh api posts to /comments, /replies, or /reviews, and a PR
# or issue description written with gh api (creating or editing one), must end
# with the footer so reviewers can see the text was generated.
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

# gh api write of a pull request's or issue's description: creating one
# (POST repos/<o>/<r>/pulls or /issues) or editing one (PATCH .../<n>) with a
# `body` field (also when the field is quoted, `-f "body=..."`) or a JSON
# payload from --input. Cloud sessions refuse gh porcelain such as
# `gh issue create`, so agents there open issues this way, and it must be
# gated too.
if printf '%s' "$cmd" | grep -q 'gh api' &&
    printf '%s' "$cmd" | grep -qE '/(pulls|issues)(/[0-9]+)?([?[:space:]"'\'']|$)' &&
    printf '%s' "$cmd" | grep -qE '[[:space:]]((-f|-F|--field|--raw-field)[ =]["'\'']?body=|--input[ =])'; then
    is_posting=1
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
        grep -oE -- '(--input[ =]|(-F|--field)[ =]["'\'']?body=@)[^[:space:]]+' |
        sed -E 's/^(--input[ =]|(-F|--field)[ =]["'\'']?body=@)//')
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
/reviews, and PR or issue descriptions written with gh api, end with:

🤖 Generated with [Claude Code]($FOOTER_URL)

Add that line to the --body / -f body= / --body-file / -F body=@file /
--input file content and re-run.
EOF
exit 2
