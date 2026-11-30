#!/usr/bin/env python3
"""Block irreversible / outward-facing shell commands that the prefix-based
permission rules in .claude/settings.json cannot reliably catch.

The `deny`/`ask` permission rules match a command's *text prefix*, so they are
defeated by leading global flags (`git -C <path> push upstream`), reordered
flags (`git push origin main --force`), command chaining (`foo && gh pr merge`),
and the API equivalents of blocked CLI commands (`gh api --method PUT .../merge`).
This hook parses the whole command instead, so it enforces the same intent
regardless of surface form. The one `gh api` PATCH it allows is editing a pull
request's title or description (`_gh_api_patch_reason`).

Contract (identical to the other PreToolUse hooks in this dir): read the hook
JSON on stdin, inspect `.tool_input.command`; on a match, print an explanation
to stderr and exit 2 (which blocks the tool call). Otherwise exit 0. Parsing
failures fail open (exit 0) so a malformed payload never bricks every command.

Scope note: this is a guardrail against an agent running these by accident or
by misreading an instruction — not a sandbox. It is deliberately conservative
about false positives on the everyday workflow (fork pushes to `origin`,
`gh pr create/view/diff`, `npm run <script>`, GET/POST `gh api` review calls).
"""

import json
import os
import re
import shlex
import sys

# Gap between tokens that must NOT cross a shell command separator (; & | or a
# newline), so a rule only fires within a single command segment. A bare
# newline terminates a command just like `;`, so it is excluded here; `_scrub`
# first folds genuine line-continuations (a trailing `\`, or a line ending in a
# `|`/`&&`/`||` operator) onto one logical line, so a command deliberately
# split across lines is still matched whole while an unrelated later line
# cannot be stitched onto an earlier one.
GAP = r"[^;&|\n]*"
# Gap that may cross a pipe (for "fetch remote | run shell" detection).
PIPE_GAP = r"[^;&\n]*"

# Absolute-path first components whose recursive removal is catastrophic.
SYSTEM_DIRS = {
    "etc", "usr", "var", "bin", "sbin", "lib", "lib64", "boot", "dev",
    "proc", "sys", "root", "home", "opt", "srv", "run",
    "System", "Applications", "Library", "Users",
}

# (compiled regex, human-readable reason). First match blocks the command.
RULES = [
    (
        rf"\bgit\b{GAP}\bpush\b{GAP}\bupstream\b",
        "Pushing to the `upstream` remote (the canonical Doenet/DoenetML repo). "
        "Agents push branches to the fork `origin` and open a PR; they never "
        "push to `upstream`.",
    ),
    (
        rf"\bgit\b{GAP}\bpush\b{GAP}(?::|\s\+?)(?:main|master)(?:[\s:;&|)]|$)",
        "Pushing directly to the `main`/`master` branch. Changes reach main "
        "through a reviewed PR, never a direct push.",
    ),
    (
        rf"\bgit\b{GAP}\b(?:filter-branch|filter-repo)\b",
        "Rewriting history with filter-branch/filter-repo is destructive and "
        "is never part of this workflow.",
    ),
    (
        rf"\bgh\b{GAP}\bpr\b{GAP}\bmerge\b",
        "Merging a pull request. Merging is a human decision; agents do not "
        "merge PRs in this repo.",
    ),
    (
        rf"\bgh\b{GAP}\brepo\b{GAP}\b(?:delete|edit|rename|archive)\b",
        "Deleting/editing/renaming/archiving a repository is an irreversible "
        "administrative action agents must not take.",
    ),
    (
        rf"\bgh\b{GAP}\brelease\b{GAP}\b(?:create|delete)\b",
        "Creating or deleting a GitHub release is an outward-facing action "
        "agents must not take.",
    ),
    (
        rf"\bgh\b{GAP}\bsecret\b",
        "Managing repository/CI secrets is out of bounds for agents.",
    ),
    (
        rf"\bgh\b{GAP}\bapi\b{GAP}(?:-[A-Za-z]*X=?|--method[= ])\s*(?:PUT|DELETE)\b",
        "A mutating `gh api` call (PUT/DELETE) is the API equivalent of "
        "merging a PR or deleting/editing a repo/secret/release. Use a read-only "
        "(GET) or comment-posting (POST) call instead.",
    ),
    (
        rf"\b(?:npm|pnpm|yarn)\b{GAP}\bpublish\b",
        "Publishing packages to the npm registry is effectively irreversible "
        "and is done by the release process, not by agents.",
    ),
    (
        rf"\bchangeset\b{GAP}\bpublish\b",
        "`changeset publish` releases packages to npm; agents must not publish.",
    ),
    (
        r"\bsudo\b",
        "Running commands as root (sudo) is never required for tasks in this "
        "repo and is blocked.",
    ),
    (
        rf"\b(?:curl|wget)\b{PIPE_GAP}\|{PIPE_GAP}"
        r"\b(?:sh|bash|zsh|dash|ksh|python[0-9.]*|node|ruby|perl)\b",
        "Piping downloaded content straight into an interpreter (curl|sh) runs "
        "unreviewed remote code. Download, inspect, then run deliberately.",
    ),
    (
        rf"\b(?:sh|bash|zsh|dash|ksh)\b{GAP}[<$]\([^)]*\b(?:curl|wget)\b",
        "Executing downloaded content via process/command substitution "
        "(bash <(curl ...)) runs unreviewed remote code.",
    ),
    (
        r"--no-preserve-root\b",
        "`--no-preserve-root` exists only to enable `rm -rf /`.",
    ),
    (
        r"\bdd\b[^;&|]*\b(?:if|of)=",
        "Raw disk I/O with `dd` can destroy a device or file irrecoverably.",
    ),
    (
        r"\bmkfs(?:\.[a-z0-9]+)?\b",
        "Formatting a filesystem with mkfs is catastrophic and never needed here.",
    ),
]

COMPILED = [(re.compile(pat, re.IGNORECASE), reason) for pat, reason in RULES]

# The command a shell actually executes is unquoted; text passed as data
# (commit messages, echo/printf, PR `--body`, heredocs) is quoted. Scrub quoted
# spans and heredoc bodies before pattern-matching so a message that merely
# *mentions* `git push upstream` isn't mistaken for running it. This trades away
# catching a payload hidden inside quotes (e.g. `sh -c "curl x | sh"`) — out of
# scope for an anti-accident guard, and defeatable countless other ways anyway.
# The rm check runs on the raw command instead, because shlex tokenization keeps
# a quoted target like `rm -rf "/"` intact so it is still caught.
#
# Residual false positive: deeply nested quoting the scrub can't balance, e.g.
# `-m "$(printf "... npm publish ...")"`, can still trip a rule. Write such
# messages/bodies with a heredoc (handled) or `git commit -F <file>` /
# `--body-file <file>` instead.
_HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_]\w*)\1.*?^\s*\2\b",
                      re.DOTALL | re.MULTILINE)
_SQUOTE = re.compile(r"'[^']*'")
_DQUOTE = re.compile(r'"(?:[^"\\]|\\.)*"')


def _scrub(command: str) -> str:
    # Fold shell line-continuations onto one logical line BEFORE matching, so a
    # command deliberately split across lines is still seen whole: a trailing
    # backslash, or a line ending in a `|`/`&&`/`||` operator, continues on the
    # next line. Every OTHER newline is a genuine command terminator that the
    # gaps (now excluding `\n`) refuse to cross — so `git push origin X` newline
    # `git checkout main` reads as two commands, not a spurious "push … main".
    s = re.sub(r"\\\n", " ", command)
    s = re.sub(r"(&&|\|\||\|)[ \t]*\n", r"\1 ", s)
    s = _HEREDOC.sub(" ", s)
    s = _SQUOTE.sub(" ", s)
    s = _DQUOTE.sub(" ", s)
    return s


def _strip_quotes(tok: str) -> str:
    if len(tok) >= 2 and tok[0] == tok[-1] and tok[0] in "\"'":
        return tok[1:-1]
    return tok


def _is_catastrophic_rm_target(tok: str, cwd: str = None) -> bool:
    t = _strip_quotes(tok).strip()
    if not t or t.startswith("-"):
        return False
    # A trailing `/*` glob-removes an entire directory's contents; that is
    # catastrophic exactly when the globbed directory is itself dangerous (the
    # cwd, an ancestor, a system dir, home, or root). Reduce to that directory
    # and let the checks below judge it: `../*` -> `..` (an ancestor, blocked)
    # and `/*` -> `/` (root, blocked), while `../pkg/*` -> `../pkg` (a named
    # sibling) and `dist/*` -> `dist` stay allowed.
    if t.endswith("/*"):
        t = t[:-2] or "/"
    if t in {"/", "~", "~/", ".", "..", "*", "/*", "./*"}:
        return True
    if t.startswith("~") or "$HOME" in t or "${HOME}" in t:
        return True
    if t == ".git" or t.endswith("/.git"):
        return True
    # A target composed *purely* of upward traversals (`..`, `../..`, `../../..`)
    # always resolves to an ANCESTOR of the current directory, so removing it
    # wipes the cwd and everything around it. Block those. A path that escapes
    # upward into a *named* sibling subdirectory (`../sibling/dist`,
    # `../../node_modules`) is a routine monorepo cleanup and is NOT blocked on
    # the basis of escaping upward alone — only if it resolves onto a protected
    # location (checked below).
    norm = os.path.normpath(t)
    if norm and set(norm.split(os.sep)) == {".."}:
        return True
    # Absolute paths into the filesystem root or a top-level system directory.
    if t.startswith("/"):
        first = t.strip("/").split("/", 1)[0]
        if first == "" or first in SYSTEM_DIRS:
            return True
    # Resolve the target (absolute, or relative to the agent's cwd) and block
    # only if it lands on a protected location: the filesystem root, a top-level
    # system dir, $HOME, or the repo root / an ancestor of it. This catches a
    # mixed relative path like `../../<repo-root-name>` while still allowing a
    # sibling subdirectory that resolves nowhere protected.
    try:
        base = cwd if (cwd and not os.path.isabs(t)) else None
        resolved = os.path.realpath(os.path.join(base, t) if base else t)
    except (OSError, ValueError):
        return False
    if resolved == os.sep:
        return True
    parts = resolved.split(os.sep)
    if len(parts) == 2 and parts[1] in SYSTEM_DIRS:
        return True
    try:
        if resolved == os.path.realpath(os.path.expanduser("~")):
            return True
    except (OSError, ValueError):
        pass
    proj = os.environ.get("CLAUDE_PROJECT_DIR")
    if proj:
        try:
            proj_r = os.path.realpath(proj)
            if resolved == proj_r or proj_r.startswith(resolved.rstrip("/") + os.sep):
                return True
        except (OSError, ValueError):
            pass
    # Independently of the env var, the payload's own `cwd` — and any ancestor
    # of it — is a protected target: removing the directory the agent is working
    # in, or anything that contains it, is catastrophic. This closes the residual
    # where CLAUDE_PROJECT_DIR is unset and the repo root is reachable only as a
    # mixed relative path (`../<repo-dir-name>`) that resolves back onto cwd, or
    # onto an ancestor of it, rather than as a pure upward traversal.
    if cwd:
        try:
            cwd_r = os.path.realpath(cwd)
            if resolved == cwd_r or cwd_r.startswith(resolved.rstrip("/") + os.sep):
                return True
        except (OSError, ValueError):
            pass
    return False


def _rm_reason(command: str, cwd: str = None):
    """Return a reason string if the command contains a catastrophic
    `rm -r -f <dangerous target>`, else None. Handled procedurally because
    flag/target parsing is clearer than a single regex."""
    for segment in re.split(r"[;&|\n]+", command):
        if not re.search(r"\brm\b", segment):
            continue
        try:
            tokens = shlex.split(segment)
        except ValueError:
            tokens = segment.split()
        if "rm" not in tokens:
            continue
        args = tokens[tokens.index("rm") + 1 :]
        recursive = force = False
        targets = []
        for a in args:
            if a.startswith("--"):
                if a == "--recursive":
                    recursive = True
                elif a == "--force":
                    force = True
            elif a.startswith("-") and len(a) > 1:
                if "r" in a[1:] or "R" in a[1:]:
                    recursive = True
                if "f" in a[1:]:
                    force = True
            else:
                targets.append(a)
        if recursive and force:
            for t in targets:
                if _is_catastrophic_rm_target(t, cwd):
                    return (
                        f"Recursively force-removing `{t}` would irreversibly "
                        "delete critical files (a system path, your home, the "
                        "repository root, or .git). Remove a specific "
                        "subdirectory instead."
                    )
    return None


def _gh_api_reason(command: str):
    """Return a reason if the command creates/modifies a GitHub *release* via
    `gh api`, else None. The RULES regex catches explicit PUT/PATCH/DELETE, but
    release creation is a POST — issued either explicitly (`-X POST`) or by
    default whenever a field flag (`-f`/`-F`/`--field`/`--raw-field`/`--input`)
    is present. GET listing of releases (no method, no fields) stays allowed, as
    do POST comment/review calls (they don't hit a releases endpoint). Handled
    procedurally because it depends on the effective HTTP method, not surface
    text; shlex keeps quoted commit-message mentions as a single token, so a
    message that merely *mentions* such a call is not misread as running it."""
    for segment in re.split(r"[;&|\n]+", command):
        if "gh" not in segment or "api" not in segment:
            continue
        try:
            toks = shlex.split(segment)
        except ValueError:
            toks = segment.split()
        if "gh" not in toks or "api" not in toks:
            continue
        method = None
        has_field = False
        endpoint_has_releases = False
        i = 0
        while i < len(toks):
            t = toks[i]
            if t in ("-X", "--method"):
                if i + 1 < len(toks):
                    method = toks[i + 1].upper()
                i += 2
                continue
            if t.startswith("-X") and len(t) > 2:
                method = t[2:].upper()
            elif t.startswith("--method="):
                method = t.split("=", 1)[1].upper()
            elif t in ("-f", "-F", "--field", "--raw-field", "--input"):
                # A bare field flag takes its `key=value` (or filename) as the
                # NEXT token; skip that token so a value mentioning a releases
                # URL (`-f body=.../releases/...`) is never read as the endpoint.
                has_field = True
                i += 2
                continue
            elif t.startswith(("--field=", "--raw-field=", "--input=")):
                has_field = True
            elif not t.startswith("-") and "releases" in t and "/" in t:
                endpoint_has_releases = True
            i += 1
        if not endpoint_has_releases:
            continue
        if method is None:
            method = "POST" if has_field else "GET"
        if method in ("POST", "PUT", "PATCH", "DELETE"):
            return (
                "Creating or modifying a GitHub release via `gh api` "
                f"({method} to a releases endpoint) is the API equivalent of "
                "`gh release create`/`gh release delete` — an outward-facing "
                "action agents must not take. Use a read-only (GET) call."
            )
    return None


# The one PATCH agents may send: editing a pull request's title or description,
# `gh api -X PATCH repos/<owner>/<repo>/pulls/<number> -F body=@<file>`.
_PR_EDIT_ENDPOINT = re.compile(r"^/?repos/[^/\s]+/[^/\s]+/pulls/\d+$")
_PR_EDIT_FIELDS = {"title", "body"}
# `gh api` flags that take a value and only shape the request or its output.
_HARMLESS_VALUE_FLAGS = {
    "-H", "--header", "-q", "--jq", "-t", "--template", "-p", "--preview",
    "--cache",
}
_HARMLESS_FLAGS = {"--silent", "-i", "--include", "--verbose"}
_FIELD_FLAGS = {"-f", "-F", "--field", "--raw-field"}
# Short flags, for a cluster such as `-iX PATCH` (pflag reads it as `-i -X
# PATCH`): `i` takes no value; the others take the rest of the token or the
# next token.
_SHORT_BOOL = {"i"}
_SHORT_VALUE = {"X", "f", "F", "H", "q", "t", "p"}
# Shell operators that end a simple command, and redirections, whose target
# (the next token) is not an argument.
_COMMAND_ENDS = {";", "&", "&&", "|", "||", "|&", "\n", "(", ")"}
_REDIRECTS = {"<", "<<", "<<<", ">", ">>", ">&", "<&", ">|", "&>"}


class _Unparseable(Exception):
    pass


def _simple_commands(command: str):
    """Split a shell command into simple commands, each a list of words.

    Quotes are honoured (a `;`, `&`, `|` or newline inside a quoted field value
    does not end the command), line continuations are folded, heredoc bodies
    are dropped (they are data: a commit message that mentions a command does
    not run it), and redirections are left out. Raises `_Unparseable` when the
    quotes don't balance."""
    s = re.sub(r"\\\n", " ", command)
    s = re.sub(r"(&&|\|\||\|)[ \t]*\n", r"\1 ", s)
    s = _HEREDOC.sub(" <<HEREDOC ", s)
    lexer = shlex.shlex(s, posix=True, punctuation_chars="();<>|&\n")
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    try:
        tokens = list(lexer)
    except ValueError as err:
        raise _Unparseable() from err
    commands, words = [], []
    i = 0
    while i < len(tokens):
        t = tokens[i]
        if t in _COMMAND_ENDS or set(t) <= set(";&|\n") and t:
            if words:
                commands.append(words)
            words = []
        elif t in _REDIRECTS or (t and set(t) <= set("<>&|")):
            # the redirection's target, and an fd number just before it
            if words and words[-1].isdigit():
                words.pop()
            i += 1
        else:
            words.append(t)
        i += 1
    if words:
        commands.append(words)
    return commands


def _parse_gh_api(args):
    """Read `gh api`'s arguments (the words after `api`) as gh's flag parser
    (pflag) does. Returns (method, endpoints, fields, problem): each field is
    `(key=value, raw)`, raw for `-f`/`--raw-field` (whose `@` is not a file);
    problem names a flag not known to be harmless, or `--input`."""
    method = None
    endpoints, fields = [], []
    problem = None

    def value_at(i):
        return args[i] if i < len(args) else ""

    i = 0
    while i < len(args):
        t = args[i]
        if t == "--":
            endpoints.extend(args[i + 1 :])
            break
        if t.startswith("--"):
            name, eq, val = t.partition("=")
            if name == "--method":
                method = val if eq else value_at(i + 1)
                i += 1 if eq else 2
                continue
            if name in ("--field", "--raw-field"):
                fields.append(
                    (val if eq else value_at(i + 1), name == "--raw-field")
                )
                i += 1 if eq else 2
                continue
            if name == "--input":
                problem = "`--input`"
                i += 1 if eq else 2
                continue
            if name in _HARMLESS_VALUE_FLAGS:
                i += 1 if eq else 2
                continue
            if name not in _HARMLESS_FLAGS:
                problem = f"the flag `{name}`"
            i += 1
            continue
        if t.startswith("-") and len(t) > 1:
            # a cluster of short flags: `-X PATCH`, `-XPATCH`, `-X=PATCH`,
            # `-iX PATCH`, `-fbody=x`
            j = 1
            consumed_next = False
            while j < len(t):
                c = t[j]
                if c in _SHORT_BOOL:
                    j += 1
                    continue
                if c in _SHORT_VALUE:
                    rest = t[j + 1 :]
                    if rest:
                        val = rest[1:] if rest.startswith("=") else rest
                    else:
                        val = value_at(i + 1)
                        consumed_next = True
                    if c == "X":
                        method = val
                    elif c in "fF":
                        fields.append((val, c == "f"))
                    break
                problem = f"the flag `-{c}`"
                break
            i += 2 if consumed_next else 1
            continue
        endpoints.append(t)
        i += 1
    return (method or "").upper() or None, endpoints, fields, problem


def _gh_api_patch_reason(command: str):
    """Return a reason if the command sends a `gh api` PATCH other than an
    edit of a pull request's title or description, or a PUT or DELETE, else
    None.

    The RULES regex also blocks PUT and DELETE; PATCH is handled here, because
    one PATCH is part of the workflow: updating a PR description after review.
    It is allowed only when the endpoint is exactly
    `repos/<owner>/<repo>/pulls/<number>` and every field is `title` or `body`
    given with `-f`/`-F`/`--field`/`--raw-field`. Anything else is blocked: a
    field such as `state=closed` (closing the PR) or `base=...` (retargeting
    it), `--input` (a JSON file whose keys can't be checked here), another
    endpoint (an issue, a repository, a release, `.../pulls/<n>/merge`), or a
    flag not known to be harmless. A command whose quotes don't balance is
    blocked if it might send a PATCH."""
    if not re.search(r"\bapi\b", command) or "gh" not in command:
        return None
    try:
        commands = _simple_commands(command)
    except _Unparseable:
        if re.search(r"patch", command, re.IGNORECASE):
            return (
                "This `gh api` command's quotes don't balance, so the hook "
                "can't check whether its PATCH only edits a pull request's "
                "title or description. Write the description to a file and "
                "pass it with `-F body=@<file>`."
            )
        return None
    for words in commands:
        try:
            at = words.index("gh")
        except ValueError:
            continue
        if words[at + 1 : at + 2] != ["api"]:
            continue
        method, endpoints, fields, problem = _parse_gh_api(words[at + 2 :])
        if method in ("PUT", "DELETE"):
            return (
                f"A mutating `gh api` call ({method}) is the API equivalent "
                "of merging a PR or deleting a repo/branch/release. Use a "
                "read-only (GET) or comment-posting (POST) call instead."
            )
        if method != "PATCH":
            continue
        keys = [f.split("=", 1)[0] for f, _ in fields]
        bad_keys = [k for k in keys if k not in _PR_EDIT_FIELDS]
        endpoint_ok = len(endpoints) == 1 and _PR_EDIT_ENDPOINT.match(
            endpoints[0]
        )
        if endpoint_ok and keys and not bad_keys and problem is None:
            continue
        if bad_keys:
            why = "the field(s) " + ", ".join(f"`{k}`" for k in bad_keys)
        elif problem:
            why = problem
        elif not endpoint_ok:
            why = "the endpoint " + (
                ", ".join(f"`{e}`" for e in endpoints) or "(none)"
            )
        else:
            why = "no `title`/`body` field"
        return (
            "A `gh api` PATCH is allowed only to edit a pull request's title or "
            "description, written on one command: `gh api -X PATCH "
            "repos/<owner>/<repo>/pulls/<number> -F body=@<file>` (and/or "
            f"`-f title=...`). This command has {why}. Other PATCH calls "
            "(closing or retargeting a PR, editing an issue, a repository or a "
            "release) are blocked."
        )
    return None

def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, ValueError):
        return 0
    command = (payload.get("tool_input") or {}).get("command") or ""
    if not command:
        return 0
    cwd = payload.get("cwd") or None

    scrubbed = _scrub(command)
    for pattern, reason in COMPILED:
        if pattern.search(scrubbed):
            _block(reason)
            return 2

    rm_reason = _rm_reason(command, cwd)
    if rm_reason:
        _block(rm_reason)
        return 2

    gh_api_reason = _gh_api_reason(command) or _gh_api_patch_reason(command)
    if gh_api_reason:
        _block(gh_api_reason)
        return 2

    return 0


def _block(reason: str) -> None:
    sys.stderr.write(
        "Blocked by .claude/hooks/block-dangerous-commands.py "
        "(repository safety policy).\n\n"
        f"{reason}\n\n"
        "This is a deliberate guardrail, not a transient error. Do not retry "
        "the same command or a reworded variant. If a human genuinely needs "
        "this, they must run it themselves outside the agent.\n"
    )


if __name__ == "__main__":
    # Fail open on ANY unexpected error: a guardrail that crashed must never
    # brick every Bash call. `sys.exit(int)` raises SystemExit (a BaseException,
    # not Exception), so a clean 0/2 return still propagates as the exit code.
    try:
        sys.exit(main())
    except Exception:
        sys.exit(0)
