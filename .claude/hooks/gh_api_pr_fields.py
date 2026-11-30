#!/usr/bin/env python3
"""Print the `title` and `body` fields of every `gh api` call in a shell
command that creates or edits a pull request (`repos/<o>/<r>/pulls` or
`repos/<o>/<r>/pulls/<n>`), for gh-footer-check.sh and gh-pr-title-check.sh.

Reads the command on stdin. Prints one JSON object per line:
`{"key": "body", "value": "...", "file": "/path or null"}`. `value` is the
field as written; `file` is the path `-F body=@path` reads, with `~`
expanded, or `-` for stdin, or null for an inline value. Prints nothing when
there is no such call, and exits 3 when the command can't be parsed (unbalanced
quotes).

The command is parsed by block-dangerous-commands.py's `_simple_commands` and
`_parse_gh_api`, so all three hooks read a `gh api` call the same way.
"""

import importlib.util
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location(
    "block_dangerous_commands", os.path.join(HERE, "block-dangerous-commands.py")
)
_bdc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_bdc)

_PR_ENDPOINT = re.compile(r"^/?repos/[^/\s]+/[^/\s]+/pulls(?:/\d+)?/?$")


def main() -> int:
    command = sys.stdin.read()
    try:
        commands = _bdc._simple_commands(command)
    except _bdc._Unparseable:
        return 3
    for words in commands:
        try:
            at = words.index("gh")
        except ValueError:
            continue
        if words[at + 1 : at + 2] != ["api"]:
            continue
        _, endpoints, fields, _ = _bdc._parse_gh_api(words[at + 2 :])
        if not any(_PR_ENDPOINT.match(e) for e in endpoints):
            continue
        for field, raw in fields:
            key, eq, value = field.partition("=")
            if not eq or key not in ("title", "body"):
                continue
            path = None
            if not raw and value.startswith("@"):
                path = value[1:]
                if path != "-":
                    path = os.path.expanduser(path)
            print(json.dumps({"key": key, "value": value, "file": path}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
