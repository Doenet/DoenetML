# What a student types into a text input is not interned

Status: implemented 2026-12-15 (`program/texts.rs`, `Typed`). Amends ADR
0053 (text in the tick), decisions 1, 4 and 5.

## Context

A `<textInput>` sends its text on every keystroke. The worker interned
each one (`core.intern`) and requested the id, so every prefix of what a
student typed became a string of the session's table, kept for the
session (ADR 0053, decision 5): 5,000 keystrokes left 12,502,500 bytes of
strings, n(n + 1)/2, and took the wasm memory from 200 pages (after one
load of sir) to 676 (`long_session.rs`, `wasm-memory-session.json`). The worker's table cached
the decoded text of every id it read, so it grew the same way.

Collecting the strings no cell names any more was tried (#3151) and
declined: a collector is a heavy mechanism for something that only
matters in unreasonably long sessions. Nothing needs the text an input held
before its last keystroke.

## Decision

1. **A typed text is held by its input.** `Document::typed_text` (the wasm
   `typed_text`) holds the text under a fresh id past every id of the
   string table (`TYPED_BASE`, 2^40), pending. The tick that writes it to
   an essential cell makes it that cell's text (its owner, by scope and
   template slot); the owner's text before stays until the next keystroke,
   so a failed rebuild can put it back, and the one before that is
   dropped. A pending text no tick writes is dropped after the tick. A
   session holds two texts per text input, however much is typed.

2. **An id is never used twice.** A keystroke's text gets a new id, so a
   text cell's value still changes exactly when its text does: the
   recompute's change test and the symbolic memos stay right (ADR 0053,
   decision 4).

3. **Text is compared by content.** A typed text is not in the interned
   index, so two equal texts may have different ids. A text condition
   (`$t = rain`, `$a = $b`) compares the texts as written
   (`SymKind::TextEquals { exact: true }`), no longer `Eq` on ids (ADR
   0053, decision 1).

4. **A copy is interned.** Only a typed text's owner holds its id. A write
   of it to any other essential cell, in a tick (an answer's submitted
   response, an `<updateValue>`'s target), a copy's seed (ADR 0056) or a
   late seed at load, holds the interned text instead
   (`Document::settle_typed`, `Built::interned_copy`), and the owner takes
   the interned id too, so the two compare equal as ids (`autoSubmit`
   compares an answer's response with what it submitted by bits).

5. **Reading.** Every reader of a text cell goes through one resolver
   (`program::texts::text_of`): the string table below `TYPED_BASE`, the
   typed texts above it. The worker reads a typed text with
   `core.typed_string(id)` on each use and does not cache it.

Saved state already saves an essential text value as its text, and
restoring interns it (ADR 0053, decision 5), so a reload is unchanged.

## Consequences

- The keystroke drive leaves no interned strings and holds 9,999 bytes of
  typed text (the last two of 5,000 prefixes), and adds no wasm pages
  (`long_session.json`, `wasm-memory-session.json`).
- A text a running program makes (a join) is still interned and kept for
  the session (ADR 0053, decision 5).
- An instruction that compared text ids with `Eq` outside a condition
  would now be wrong for typed text; text conditions were the only such
  use.
