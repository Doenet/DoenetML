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
    spaced_footer = os.path.join(tmp, "with footer.md")
    spaced_title = os.path.join(tmp, "title number.txt")
    with open(spaced_footer, "w") as f:
        f.write(f"Description.\n\n{FOOTER}\n")
    with open(spaced_title, "w") as f:
        f.write("Fix lists (#12)")

    pr = "repos/Doenet/DoenetML/pulls/2714"
    ALLOW, BLOCK = 0, 2
    cases = [
        # block-dangerous-commands.py: the one PATCH allowed
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -F body=@{with_footer}", ALLOW),
        ("block-dangerous-commands.py", f"gh api --method PATCH {pr} -f title=New -F body=@{with_footer}", ALLOW),
        ("block-dangerous-commands.py", f"gh api --method=PATCH /{pr} -f title=New", ALLOW),
        ("block-dangerous-commands.py", f"gh api -XPATCH {pr} -F body=@{with_footer} --jq .html_url", ALLOW),
        ("block-dangerous-commands.py", f"gh api {pr} -X PATCH --field title=New", ALLOW),
        # unchanged: reads, POSTs, and quoted mentions
        ("block-dangerous-commands.py", f"gh api {pr}", ALLOW),
        ("block-dangerous-commands.py", "gh api -X POST repos/o/r/issues/5/comments -F body=@f", ALLOW),
        ("block-dangerous-commands.py", 'git commit -m "gh api -X PATCH repos/o/r/pulls/5 -f state=closed"', ALLOW),
        # every other PATCH is blocked
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body=x -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -F body=@f -F 'state=closed'", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f base=main", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -Fstate=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} --input payload.json", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr}", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body=x --hostname example.com", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X patch {pr} -f state=closed", BLOCK),
        ("block-dangerous-commands.py", "gh api -X PATCH repos/o/r/issues/5 -f body=x", BLOCK),
        ("block-dangerous-commands.py", "gh api -X PATCH repos/o/r -f name=x", BLOCK),
        ("block-dangerous-commands.py", "gh api -X PATCH repos/o/r/pulls/5/merge -f body=x", BLOCK),
        ("block-dangerous-commands.py", "gh api -X PATCH repos/o/r/releases/1 -f body=x", BLOCK),
        ("block-dangerous-commands.py", "gh api -X PATCH repos/o/r/pulls/5 repos/o/r/pulls/6 -f body=x", BLOCK),
        ("block-dangerous-commands.py", "echo hi && gh api -X PATCH repos/o/r/pulls/5 -f state=closed", BLOCK),
        # a separator inside a quoted field value doesn't hide what follows
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body='A & B' -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body='a; b' -f base=main", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body='a | b' -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body=\"line1\nline2\" -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body='unbalanced -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body='A & B | c; d' -f title=T", ALLOW),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -f body=\"line1\nline2\"", ALLOW),
        # other spellings of the method gh accepts
        ("block-dangerous-commands.py", f"gh api -X=PATCH {pr} -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -iX PATCH {pr} -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -iXPATCH {pr} -f state=closed", BLOCK),
        ("block-dangerous-commands.py", f"gh api -iX PATCH {pr} -f title=T", ALLOW),
        ("block-dangerous-commands.py", "gh api -X=PUT repos/o/r/pulls/5/merge", BLOCK),
        ("block-dangerous-commands.py", "gh api -iXDELETE repos/o/r/git/refs/heads/x", BLOCK),
        # a description from stdin, a heredoc, a continuation, a redirect
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -F body=@- <<'EOF'\nText.\nEOF", ALLOW),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} \\\n  -F body=@{with_footer}", ALLOW),
        ("block-dangerous-commands.py", f"gh api -X PATCH {pr} -F body=@{with_footer} 2>/dev/null", ALLOW),
        ("block-dangerous-commands.py", "gh api repos/o/r/pulls --paginate", ALLOW),
        # a commit message that mentions a blocked call doesn't run it
        ("block-dangerous-commands.py", "git commit -F - <<'EOF'\nSubject\n\ngh api -X PATCH repos/o/r/pulls/5 -f state=closed\nEOF", ALLOW),
        ("block-dangerous-commands.py", "git commit -m \"$(cat <<'EOF'\nSubject\n\ngh api -X PATCH repos/o/r/pulls/5 -f state=closed\nEOF\n)\"", ALLOW),
        # PUT and DELETE stay blocked
        ("block-dangerous-commands.py", "gh api -X PUT repos/o/r/pulls/5/merge", BLOCK),
        ("block-dangerous-commands.py", "gh api --method DELETE repos/o/r/git/refs/heads/x", BLOCK),
        # gh-footer-check.sh: a description written with gh api needs the footer
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F body=@{with_footer}", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -f body=no-footer", BLOCK),
        ("gh-footer-check.sh", f"gh api -X POST repos/o/r/pulls -f head=x -f base=y -f title=T -F body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X POST repos/o/r/pulls -f head=x -f base=y -f title=T -F body=@{with_footer}", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -f title=New", ALLOW),
        ("gh-footer-check.sh", f"gh api {pr}", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F 'body=@{without_footer}'", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -Fbody=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} --field=body=@{without_footer}", BLOCK),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F 'body=@{spaced_footer}'", ALLOW),
        ("gh-footer-check.sh", f"gh api -X PATCH {pr} -F body=@- <<'EOF'\nText.\nEOF", BLOCK),
        ("gh-footer-check.sh", "gh api repos/o/r/pulls?state=open", ALLOW),
        ("gh-footer-check.sh", f"gh api -X POST repos/o/r/pulls/5/comments -F body=@{with_footer}", ALLOW),
        # gh-pr-title-check.sh: no issue number in a title written with gh api
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -f title='Fix lists (#12)'", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -f title=Fix", ALLOW),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F title=@{title_with_number}", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F title=@{title_plain}", ALLOW),
        ("gh-pr-title-check.sh", f"gh api -X POST repos/o/r/pulls -F title=@{title_with_number} -F body=@{with_footer}", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F body=@{with_footer}", ALLOW),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -f 'title=Fix lists (#12)'", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -ftitle='Fix lists (#12)'", BLOCK),
        ("gh-pr-title-check.sh", f"gh api -X PATCH {pr} -F 'title=@{spaced_title}'", BLOCK),
        ("gh-pr-title-check.sh", 'gh pr create --title "Fix #3"', BLOCK),
        ("gh-pr-title-check.sh", 'gh pr create --title "Fix lists"', ALLOW),
    ]

    failures = 0
    for hook, command, expected in cases:
        got = run_hook(hook, command)
        if got != expected:
            failures += 1
            want = "allow" if expected == ALLOW else "block"
            print(f"FAIL {hook}: expected {want}, got exit {got}: {command}")
    print(f"{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
