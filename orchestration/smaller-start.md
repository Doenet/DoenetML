# A smaller starting context

A stream starts with about 80k tokens before any work and re-reads them at every call: about 4 units a call. This is what they are, what can go, and how. Nothing here has been changed yet.

## What fills it

| Part | Tokens | How sure |
|---|---|---|
| Built-in tools, loaded in full | 13k in a plain local session; more in a cloud session | measured with `/context`; the cloud part estimated |
| Session tools (`claude-code-remote`, about 38) | about 18k | estimated from their length |
| Artifact tools loaded in full (8) and Docs tools (3), with their instructions | about 6k to 7k | estimated |
| Skill list | 6k | measured locally |
| System prompt and environment notes | about 5k | estimated |
| The stream's own prompt | 1k to 2k | estimated |

These add up to about 50k to 60k of the 80k, so the estimates are rough or something is not accounted for. Tools listed by name only ("deferred") cost almost nothing.

The six measured sessions used the shell, `send_message`, `ReadNotifications`, `WrapUp`, `TaskStop`, `Read`, and in the orchestrator `list_events`. The script prints only the 16 costliest kinds, so a tool missing there was rarely used, not certainly never.

## What works, and what doesn't

- **A deny rule naming a whole tool removes it from the context.** Tested locally from a project's `.claude/settings.json`: denying eleven built-in tools cut those tools from 13k to 5.8k tokens, and denying one tool of an always-loaded test server removed that one only. The documentation says that a repo's deny rules apply in cloud sessions with one repository, and that adding one leaves the cache of running sessions valid.
- **Skills:** `disableBundledSkills` with `skillOverrides: "off"` for two account skills cut the skill list from 6k to 3.3k.
- **Not in settings:** `disableClaudeAiConnectors` doesn't affect connectors that a cloud session is given. There is no argument for this when a session is created.
- **Two traps:** denying `Skill` or `ToolSearch` made the start larger (19k and 30k of built-in tools), because other tools are then loaded in full.

## Proposal

1. Create a personal cloud environment for the streams. Its setup script writes the settings below to `~/.claude/settings.json`, merged into what is there. Start new streams in it. Nothing changes for the repo, the maintainer's other sessions or the orchestrator. **Not tested:** whether a cloud session reads that file. One new session shows it, by the first context size that `token-usage.py` prints.
2. If it doesn't, put the same list in `.claude/settings.json` on `claude/cells-exit`. This is documented to work, but it reaches every contributor once merged to main, so it must be taken out of the checkpoint PRs.

```json
{
    "permissions": {
        "deny": [
            "Agent", "Workflow", "ReportFindings", "ScheduleWakeup",
            "AskUserQuestion", "MarkChapter", "ShowOnboardingRolePicker",
            "SearchPlugins", "SuggestPluginInstall", "SuggestSkills",
            "mcp__claude-artifacts__*",
            "mcp__1a59c906-04da-521d-bda7-7f71b9f9e01c__*",
            "mcp__claude-code-remote__create_environment",
            "mcp__claude-code-remote__update_environment",
            "mcp__claude-code-remote__switch_environment",
            "mcp__claude-code-remote__create_session",
            "mcp__claude-code-remote__*_trigger",
            "mcp__claude-code-remote__list_triggers",
            "mcp__claude-code-remote__*_computer_*",
            "mcp__claude-code-remote__*watch_url",
            "mcp__claude-code-remote__*archive_session",
            "mcp__claude-code-remote__set_session_*"
        ]
    },
    "disableBundledSkills": true
}
```

**Expected effect:** about 25k tokens fewer, which is 1.25 units a call: 4% to 6% of the measured streams' cost. Only sessions started afterwards gain. Restarting a stream for this alone doesn't pay: a restart costs 300 to 400 units, so it takes about 300 calls to earn back.

**Risk:** a denied tool can't be called. The list keeps `send_message`, `send_later`, `get_session`, `list_events`, `read_documentation`, `request_credential` and the pull-request tools. It takes `Agent` away: leave that line out for a stream that should use subagents.

**The maintainer's account:** nothing needs changing. Turning connectors or skills off at claude.ai would affect all their other chats.

## A separate find: one line everyone edits

`components/mod.rs` looked like a crowded file: 51 commits by 16 streams since 15:00Z. But 32 of the 51 change only the tests at its end, where `PLAN_CTX_METHODS` holds the number of methods a planner may call. Two streams that each add a method both change that line, so the second must resolve a conflict or correct the count when it rebases. A test that prints the count, or a limit with room that only the checkpoint stream raises, would remove this. It is a guard, so the change needs a decision.
