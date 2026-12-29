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
# PR (repos/<o>/<r>/pulls or .../pulls/<n>) with a `title` field. Editing
# .../issues/<n> is checked too: a pull request is also an issue, so that
# endpoint can retitle a PR, and the hook cannot tell which one <n> is.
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
    printf '%s' "$cmd" | grep -qE '/(pulls(/[0-9]+)?|issues/[0-9]+)([?[:space:]"'\'']|$)' || exit 0
    field=$(printf '%s' "$cmd" |
        grep -oE -- '(-f|-F|--field|--raw-field)[ =]title=("[^"]*"|'\''[^'\'']*'\''|[^[:space:]]+)' |
        head -n1 |
        sed -E 's/^(-f|-F|--field|--raw-field)[ =]title=//')
    field=${field%\"}
    field=${field#\"}
    field=${field%\'}
    field=${field#\'}
    case "$field" in
    @*)
        # -F title=@file reads the title from a file
        f=${field#@}
        [ -f "$f" ] && title=$(cat "$f")
        ;;
    *) title=$field ;;
    esac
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
the PR body instead (e.g. "Closes #1179."). A gh api edit of
repos/<owner>/<repo>/issues/<number> is checked as well, since <number> may be
a pull request.
EOF
    exit 2
fi
exit 0
