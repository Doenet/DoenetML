#!/usr/bin/env bash
# Opens an issue for a fuzz target's crash, or comments on the one still
# open, so a crash left unfixed adds a comment a night, not an issue. Run by
# .github/workflows/cells-core-fuzz.yml from packages/cells-core, after it
# uploads fuzz/artifacts/$TARGET/.
#
# Needs GH_TOKEN, GITHUB_REPOSITORY, TARGET, ARTIFACT, ARTIFACT_URL,
# RUN_URL and README_URL. With DRY_RUN=1 it looks for the open issue but
# only prints what it would post.
set -euo pipefail

title="Cells core fuzz: $TARGET crash"
found=$(cd "fuzz/artifacts/$TARGET" && ls | sed 's/.*/- `&`/')
body="The nightly fuzz run $RUN_URL found:

$found

They are in the artifact [\`$ARTIFACT\`]($ARTIFACT_URL), kept 90 days."

# Exact title, among the issues this workflow opened.
number=$(gh api "repos/$GITHUB_REPOSITORY/issues?state=open&creator=github-actions%5Bbot%5D&per_page=100" \
    --jq "[.[] | select(.pull_request == null and .title == \"$title\") | .number][0] // empty")

if [ -n "$number" ]; then
    path="repos/$GITHUB_REPOSITORY/issues/$number/comments"
    args=(-f "body=$body")
else
    body="$body Reproduce it as [the fuzz README]($README_URL) says, and once it is fixed keep the minimized input in \`packages/cells-core/fuzz/regressions/$TARGET/\`."
    path="repos/$GITHUB_REPOSITORY/issues"
    args=(-f "title=$title" -f "body=$body")
fi

if [ "${DRY_RUN:-}" = 1 ]; then
    printf 'POST %s\n' "$path"
    printf '%s\n' "${args[@]}"
else
    gh api "$path" "${args[@]}" --jq .html_url
fi
