#!/usr/bin/env python3
"""Tests for the gh-related PreToolUse hooks in this directory.

Run: python3 .claude/hooks/test_hooks.py

Each case feeds a hook the JSON a Bash tool call gives it and checks whether
the hook lets the command through (exit 0) or blocks it (exit 2). The commands
are never run.
"""

import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
FOOTER = "🤖 Generated with [Claude Code](https://claude.com/claude-code)"


def run_hook(hook: str, command: str) -> int:
    path = os.path.join(HERE, hook)
    argv = ["python3", path] if hook.endswith(".py") else ["bash", path]
    payload = json.dumps({"tool_input": {"command": command}, "cwd": HERE})
    return subprocess.run(
        argv, input=payload, capture_output=True, text=True
    ).returncode


def main() -> int:
    tmp = tempfile.mkdtemp()
    with_footer = os.path.join(tmp, "with-footer.md")
    without_footer = os.path.join(tmp, "without-footer.md")
    title_with_number = os.path.join(tmp, "title-number.txt")
    title_plain = os.path.join(tmp, "title-plain.txt")
    with open(with_footer, "w") as f:
        f.write(f"Description.\n\n{FOOTER}\n")
    with open(without_footer, "w") as f:
        f.write("Description.\n")
    with open(title_with_number, "w") as f:
        f.write("Fix lists (#12)")
    with open(title_plain, "w") as f:
        f.write("Fix lists")
    payload_with_footer = os.path.join(tmp, "payload-footer.json")
    payload_without_footer = os.path.join(tmp, "payload.json")
    with open(payload_with_footer, "w") as f:
        json.dump({"title": "x", "body": f"Description.\n\n{FOOTER}\n"}, f)
    with open(payload_without_footer, "w") as f:
        json.dump({"title": "x", "body": "Description."}, f)

    pr = "repos/Doenet/DoenetML/pulls/2714"
    issue = "repos/o/r/issues/1 -f state=closed"
    issue_n = "repos/Doenet/DoenetML/issues/3278"
    B = "block-dangerous-commands.py"
    ALLOW, BLOCK = 0, 2
    cases = [
        # block-dangerous-commands.py: the one PATCH allowed, as a whole
        # command in exactly this form
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer}", ALLOW),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer}\n", ALLOW),
        (B, f"gh api --method PATCH {pr} -F title=@{title_plain} -F body=@{with_footer}", ALLOW),
        (B, f"gh api --method=PATCH {pr} --field title=@{title_plain}", ALLOW),
        (B, f"gh api -XPATCH {pr} -F body=@{with_footer} --jq .html_url", ALLOW),
        # single spaces, absolute plain paths, each field once
        (B, f"gh api -X PATCH repos/o/r/pulls/5 -F body=@~/desc.md", BLOCK),
        # the same exception covers an issue's title and description
        (B, f"gh api -X PATCH {issue_n} -F body=@{with_footer}", ALLOW),
        (B, f"gh api -X PATCH {issue_n} -F title=@{title_plain} -F body=@{with_footer}", ALLOW),
        (B, f"gh api -X PATCH {issue_n} -F body=@{with_footer} -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {issue_n} -F state=@{with_footer}", BLOCK),
        (B, f"gh api -X PATCH {issue_n} -F body=@{with_footer} -F body=@{without_footer}", BLOCK),
        (B, f"gh api -X PATCH {issue_n} -F body=@desc.md", BLOCK),
        (B, f"gh api -X PATCH repos/o/r/issues/5/lock -F body=@{with_footer}", BLOCK),
        (B, f"gh api -X PATCH repos/o/r/issues/comments/5 -F body=@{with_footer}", BLOCK),
        (B, f"gh api -X DELETE {issue_n}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH {issue_n} -F body=@{with_footer}", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {issue_n} -F body=@{without_footer}", BLOCK),
        (B, f"gh api -X PATCH repos/o/r/pulls/5 -F body=@desc.md", BLOCK),
        (B, f"gh api -X PATCH repos/o/r/pulls/5 -F body=@-", BLOCK),
        (B, f"gh  api -X PATCH {pr} -F body=@{with_footer}", BLOCK),
        (B, f"gh\tapi -X PATCH {pr} -F body=@{with_footer}", BLOCK),
        (B, f"gh api -X PATCH {pr} -F\tbody=@{with_footer}", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer} -F body=@{without_footer}", BLOCK),
        (B, f"gh api -X PATCH {pr} -F title=@{title_plain} --field=title=@{title_with_number}", BLOCK),
        # unchanged: reads, POSTs, and text that only mentions a call
        (B, f"gh api {pr}", ALLOW),
        (B, "gh api repos/o/r/pulls --paginate", ALLOW),
        (B, "gh api -X POST repos/o/r/issues/5/comments -F body=@f", ALLOW),
        (B, 'git commit -m "gh api -X PATCH repos/o/r/pulls/5 -f state=closed"', ALLOW),
        (B, "git commit -F - <<'EOF'\nSubject\n\ngh api -X PATCH repos/o/r/pulls/5 -f state=closed\nEOF", ALLOW),
        (B, "git commit -m \"$(cat <<'EOF'\nSubject\n\ngh api -X PATCH repos/o/r/pulls/5 -f state=closed\nEOF\n)\"", ALLOW),
        # what the PR edit may not do
        (B, f"gh api -X PATCH {pr} -F state=@{with_footer}", BLOCK),
        (B, f"gh api -X PATCH {pr} -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer} -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {pr} -f base=main", BLOCK),
        (B, f"gh api -X PATCH {pr} --input payload.json", BLOCK),
        (B, f"gh api -X PATCH {pr}", BLOCK),
        (B, "gh api -X PATCH repos/o/r/issues/5 -F body=@f", BLOCK),
        (B, "gh api -X PATCH repos/o/r -F body=@f", BLOCK),
        (B, "gh api -X PATCH repos/o/r/pulls/5/merge -F body=@f", BLOCK),
        (B, "gh api -X PATCH repos/o/r/releases/1 -F body=@f", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer} --hostname example.com", BLOCK),
        # any form other than the exact one falls back to the old rule
        (B, f"gh api -X PATCH {pr} -f title=New", BLOCK),
        (B, f"gh api -X PATCH {pr} -F 'body=@{with_footer}'", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@- <<'EOF'\nText.\nEOF", BLOCK),
        (B, f"gh api -X PATCH {pr} \\\n  -F body=@{with_footer}", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer} 2>/dev/null", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer}; gh api -X PATCH {issue}", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@{with_footer}\ngh api -X PATCH {issue}", BLOCK),
        (B, f"gh pr view 1 && gh api -X PATCH {pr} -F body=@{with_footer}", BLOCK),
        # ways a PATCH was hidden from an earlier version of this change
        (B, f"gh api -X PATCH {pr} -f body='A & B' -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {pr} -f body='a | b' -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {pr} -f body=\"line1\nline2\" -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {pr} -f body=a#b -f state=closed", BLOCK),
        (B, f"gh api -X PATCH {pr} -F body=@a#b -f state=closed", BLOCK),
        (B, f"T=$(gh pr view 1 --json title -q .title)\ngh api -X PATCH {issue}", BLOCK),
        (B, f"(gh pr view 1); gh api -X PATCH {issue}", BLOCK),
        (B, f"gh pr view 1  # look first\ngh api -X PATCH {issue}", BLOCK),
        (B, f"/usr/bin/gh api -X PATCH {issue}", BLOCK),
        (B, f"echo `gh api -X PATCH {issue}`", BLOCK),
        (B, f"cat <<EOF; gh api -X PATCH {issue}\nhi\nEOF", BLOCK),
        (B, "cat <<'EOF' # it's\nbody\nEOF\ngit push upstream main\necho 'x'", BLOCK),
        # other spellings of the method gh accepts, and flags before `api`
        (B, f"gh api -X=PATCH {issue}", BLOCK),
        (B, f"gh api -iX PATCH {issue}", BLOCK),
        (B, f"gh api -iXPATCH {issue}", BLOCK),
        (B, f"gh -X PATCH api {issue}", BLOCK),
        (B, "gh -X DELETE api repos/o/r/git/refs/heads/x", BLOCK),
        (B, "gh api -X=PUT repos/o/r/pulls/5/merge", BLOCK),
        (B, "gh api -X PUT repos/o/r/pulls/5/merge", BLOCK),
        (B, "gh api --method DELETE repos/o/r/git/refs/heads/x", BLOCK),
        # other gh commands with a word ending in x before such a word
        (B, "gh run list --workflow ci -x delete", ALLOW),
        (B, "gh issue list --json number --prefix delete", ALLOW),
        (B, "gh pr checks 12 --regex delete", ALLOW),
        (B, "gh pr diff 5 | grep -ix delete", ALLOW),
        # gh-footer-check.sh: a description written with gh api needs the footer
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F body=@{with_footer}", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} --field body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X POST repos/o/r/pulls -f head=x -f base=y -F title=@{title_plain} -F body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X POST repos/o/r/pulls -f head=x -f base=y -F title=@{title_plain} -F body=@{with_footer}", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F title=@{title_plain}", ALLOW),
        ("gh-footer-check.sh", f"gh api {pr}", ALLOW),
        ("gh-footer-check.sh", "gh api repos/o/r/pulls?state=open", ALLOW),
        # gh-footer-check.sh: an issue opened or edited with gh api needs the footer
        ("gh-footer-check.sh", f"gh api repos/o/r/issues -f title=x -F body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api repos/o/r/issues -f title=x -F body=@{with_footer}", ALLOW),
        ("gh-footer-check.sh", "gh api repos/o/r/issues -f title=x -f body=hello", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH repos/o/r/issues/5 -F body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", "gh api -X PATCH repos/o/r/issues/5 -f state=closed", ALLOW),
        ("gh-footer-check.sh", "gh api repos/o/r/issues?state=open", ALLOW),
        ("gh-footer-check.sh", "gh api repos/o/r/issues/5", ALLOW),
        # ... also with a quoted body field or a JSON payload from --input
        ("gh-footer-check.sh", 'gh api repos/o/r/issues -f title=x -f "body=hello"', BLOCK),
        ("gh-footer-check.sh", f'gh api repos/o/r/issues -f title=x -F "body=@{without_footer}"', BLOCK),
        ("gh-footer-check.sh", f'gh api repos/o/r/issues -f title=x -F "body=@{with_footer}"', ALLOW),
        ("gh-footer-check.sh", f"gh api repos/o/r/issues --input {payload_without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api repos/o/r/issues --input {payload_with_footer}", ALLOW),
        ("gh-footer-check.sh", f"gh api repos/o/r/pulls --input {payload_without_footer}", BLOCK),
        # ... but not other issue endpoints or searches
        ("gh-footer-check.sh", "gh api repos/o/r/issues/5/labels -f labels[]=bug", ALLOW),
        ("gh-footer-check.sh", "gh api search/issues -f q=repo:o/r", ALLOW),
        # gh-pr-title-check.sh: no issue number in a title written with gh api
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F title=@{title_with_number}", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F title=@{title_plain}", ALLOW),
        ("gh-pr-title-check.sh", f"gh api -X POST repos/o/r/pulls -F title=@{title_with_number} -F body=@{with_footer}", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -f title='Fix lists (#12)'", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F body=@{with_footer}", ALLOW),
        # a PR is also an issue, so .../issues/<n> can retitle one
        ("gh-pr-title-check.sh", f"gh api -X PATCH {issue_n} -F title=@{title_with_number}", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {issue_n} -F title=@{title_plain}", ALLOW),
        # opening an issue is not a PR title
        ("gh-pr-title-check.sh", "gh api repos/o/r/issues -f title='Fix lists (#12)'", ALLOW),
        ("gh-pr-title-check.sh", 'gh pr create --title "Fix #3"', BLOCK),
        ("gh-pr-title-check.sh", 'gh pr create --title "Fix lists"', ALLOW),
    ]

    failures = 0
    for hook, command, expected in cases:
        got = run_hook(hook, command)
        if got != expected:
            failures += 1
            want = "allow" if expected == ALLOW else "block"
            print(f"FAIL {hook}: expected {want}, got exit {got}: {command!r}")
    print(f"{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
