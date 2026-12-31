# A snapshot restores under every patch of its minor release

Status: accepted 2026-12-30. Every decision is the maintainer's, made in
the core-API discussion of 2026-12-29 and 2026-12-30. Migration steps 1
and 3 are done; step 2's checks are `tests/release_contract.rs`, against
`tests/release-baseline.json`, run with every test. Step 4, the core
taking its version from the DoenetML release (decided 2026-12-31), is done;
see Migration. It supersedes ADR 0017's step 6 ("State
never crosses core releases") and corrects ADR 0017's statement that an
answer's credit is derived. It leaves the rest of ADR 0017 as it is:
what a _document edit_ may change, starting values included, is not
decided here. An edit may be allowed to disturb a student's work more
than a patch, and is to be settled on its own. Snapshots are named in
ADR 0120's amendment A18.

## Context

ADR 0017's step 6 pins a snapshot to the exact build that made it. The
release id is the crate version and the source revision (`build.rs`,
`version+rev`). `restore_state` refuses a snapshot whose id is not its
own, "even a patch release". The worker's `readInitialState` refuses it
as `otherRelease`. An attempt stays on the build it started on until the
student starts a new attempt.

That is not how the platform uses releases. Patches come often, mostly
to fix bugs, sometimes to add a component. doenet.org moves every
document to a new patch without telling anyone, so for students and
instructors a patch is silent. A student who comes back after one has
to find their work where they left it. Pinning every attempt to an exact
build would keep each bug fix away from every attempt in progress, and
would make the platform run every build any attempt started on.

The reason step 6 gave still holds: a release can compute differently
from the one before, so the same snapshot can restore to a different
document. This ADR settles what a patch may change and what it must
keep, so that difference is acceptable.

What a snapshot is: a bag of state keys and values. `save_state`
(`document/state.rs`) writes every essential cell a student _touched_,
whether or not it equals its default, under its stable key (ADR 0017,
steps 1 and 2): `[scopePath, element, prop, kind, value]`. It also
writes the copies a student made (ADR 0056) and what a student changed
in a scope the document no longer holds (#3795). A value nobody touched
is not saved, and takes the default of the build that restores it.

## Decision

### 1. A patch keeps every state key

For a written document, take every state key a session under patch N
could have generated. Patch N+1 recognizes each of them. It never
disregards one, misinterprets one, or fails to know what to do with one.
A patch may add new state keys, which old snapshots simply lack. It may
not remove an old one or change what one names.

So a patch does not change:

- how keys are formed: element keys (ADR 0017), property names, and the
  scope paths of repeat iterations, branches and select picks
  (`[repeat, k]`, `[choice, branch]`, `[select, option, m]`), and the
  entries for made copies and withheld scopes;
- which values are stored: a value a session could store under N, N+1
  stores and restores too (ADR 0017's essential classification, and
  `Document::interactive_cells`);
- the snapshot format (`"v"`) or the document signature (`"doc"`).

### 2. A patch restores every value into a usable session

A patch need not restore a value exactly. Ideally the document comes
back exactly as it was, but requiring that would forbid most bug fixes.
Small differences in what a student sees after a patch are acceptable:

- A default a patch computes differently moves what nobody touched. A
  point placed at `($a, 2)` with `a` computed wrongly moves to where it
  should have been for a student who never dragged it. One who dragged
  it keeps their position.
- A stored value a fixed constraint now rejects is restored through the
  same path as a student's request, so the constraint applies to it, as
  it would to a drag. A patch does not choose its own handling for each
  fix.
- Stored text a parser fix reads slightly differently is read as the
  new parser reads it.

What a patch must never do is leave a session corrupted. A student can
fix up a small difference before pressing submit again. They can fix
nothing in a session that does not work. Corrupted means:

- the load, or a rebuild, fails;
- a value lands in a cell of another kind;
- an input is stuck: the student cannot change it, or every request to
  it is refused;
- a later call fails because of what was restored.

So stored math, number and text values need no frozen form. But a patch
never makes a value a session could have stored fail to read, or read
as something the student cannot edit.

### 3. Submission state is state; a grade is an event

What a submit writes into the document is state the document draws
from. It is in the snapshot like any other key, under the same contract.
That is each answer's:

- `submitted` (the responses as submitted): the feedback shown;
- `credit`, recorded at that submission (#3009): the button's color;
- `justSubmitted`: whether the button shows its result or asks to check
  work again;
- `numSubmissions` and `incorrectBeforeLast`: `numAttemptsLeft`,
  `closed`, and the reduced-credit notice;
- `awardsCreditedSubmitted`, `enteredBelow` and `submittedIndices`.

Only `creditLive`, what the submitted responses would earn now, is
derived (`components/values/answer.rs`). ADR 0017's statement that an
answer's credit is derived predates #3009, and is corrected here.

A grade is not state. It is reported by the call that submits (the
`answers` of its `Update`, ADR 0120 A17), and the host records it. It is
never loaded back into a document and never replayed. The host's record
is the grade. The document's stored `credit` is only its memory of what
it showed. The two may diverge after a patch: a grading fix can make the
recomputed feedback disagree with the button's color. That is a small,
fixable difference under step 2. Credit already recorded cannot change.

### 4. Compatibility is by minor release

A snapshot restores under any patch of the minor release that made it.
`restore_state` and the worker compare the major and minor versions of
the release in the snapshot against their own, and refuse a different
minor release or a later patch (`otherRelease` becomes "another minor
release, or a later patch"). Under 0.x, the minor version is the breaking one. The snapshot
keeps the full release id, build included, for diagnosis.

Compatibility runs forward only: rollback is not supported (decided by
the maintainer, 2026-12-30). A core refuses a snapshot made by a later
patch than its own, as another release. Withdrawing a patch is done by
releasing a new patch that fixes it, never by going back to an earlier
build.

An attempt is pinned to its minor release, not its build. A patch
reaches it at its next load. A new minor release still reaches a student
only through a new attempt, as ADR 0017's step 6 said of every release.

A snapshot that passes this check and still fails to restore, which breaks
the contract, must not cost the student their work (decided by the
maintainer, 2026-12-31). The document loads fresh, the worker reports
nothing for that load, and the viewer says so and holds its saves until
the student chooses to replace the saved work, as it does for a refused
release. The snapshot then still restores once a patch fixes the failure.

**The browser keeps no copy of its own** (decided by the maintainer,
2026-12-31). The `allowLocalState` flag, which kept a document's state in
IndexedDB too, is removed from every viewer. A load restored that copy
before the host's, whichever was newer. So work saved on another device
could be replaced by older work, and after a hold a reload saved over the
work the hold was keeping, without the student choosing to. Saved state is
now what the host gives back, by `initialState` or `SPLICE.getState`. A
host that still passes the flag is not told; the flag does nothing. It can
be added back if a need for it appears.

A change that cannot meet steps 1 and 2 is not a patch. It goes in a
minor release.

**There is one version, DoenetML's** (decided by the maintainer,
2026-12-31). The version a snapshot records and the check compares is that
of the DoenetML release, the one its npm packages share, not a version of
the core's or of the snapshot's own. One versioning system says what is
backwards incompatible: a change that breaks DoenetML and a change that
breaks stored state are each treated as breaking both, and either one makes
a new minor release.

### 5. The contract is checked

- **Keys, statically, for every key a session could generate.** ADR 0017's
  input signature lists, per template, every input's stable key, value
  type and domain, which is what a session can store. For every document
  in the corpus, compile it under N and under N+1. Every key N could
  store exists under N+1 with the same value type and a domain at least
  as wide. This is ADR 0017's condition 1, applied across releases to
  one document instead of across versions under one release.
- **Values, by running sessions.** Generate sessions under N (the
  machinery of `tests/safe_edits.rs` and the fuzzer drives inputs), save
  their snapshots, and restore each under N+1. Every load succeeds, and
  every input still takes a request and can be changed.

Both run before a patch is released, against the patch it follows.

## Considered options

- **A compatibility number of the snapshot's own**, raised only when old
  snapshots cannot be restored, so an attempt could go on into a minor
  release that changed nothing stored. Rejected: it is a second system
  for what is backwards incompatible, beside the release's version.
- **State never crosses releases** (ADR 0017's step 6). Simplest, and
  exact. Rejected: patches are silent and frequent, so it would keep bug
  fixes from every attempt in progress, and the platform would run every
  build any attempt started on.
- **A patch restores exactly.** What a student sees is exactly as
  before. Rejected as too restrictive: almost any bug fix changes what
  some document shows, and recorded grades do not need it.
- **Store untouched values too**, so a patch that changes a default
  moves nothing. It would keep fixes from reaching what students never
  touched, freeze defaults computed from other values, and make
  snapshots grow with the document. Rejected: the snapshot keeps what the
  student did.
- **Drop a value a patch cannot take, and load with the default.**
  Rejected: a patch never disregards a state key (step 1).
- **Submissions out of the snapshot**, as events the host records: a
  reloaded document then starts its answers fresh, or takes back what the
  host recorded, or keeps a record of what was shown. Rejected: what a
  submit writes is state the document draws from (the button, the
  feedback, the attempts left), and leaving it out would reopen answers a
  student had closed. Only the grade is an event.

## Consequences

- Bug fixes reach every attempt in progress at its next load, silently,
  as the platform already ships them.
- A patch has a contract a reviewer can check: no state key removed or
  renamed, no stored value made unreadable or stuck. A fix that cannot
  meet it waits for a minor release.
- The release's version says whether it is a patch, for DoenetML and for
  stored state alike. A new minor release refuses every snapshot of the one
  before, also when nothing stored changed.
- ADR 0120's promise that "the same core release, the same load input and
  the same calls give the same results" holds per build. Replaying a
  recorded history under a later patch can differ, as any fix does. A
  history records the exact release (A13).
- Per-student outcomes can differ after a patch: a student who touched a
  value keeps it, one who did not sees the new default. For patches that
  is accepted under step 2. Whether a document edit may do the same is
  ADR 0017's question, not settled here.

## Open questions

None.

## Migration

1. **The release check.** `restore_state` (`document/state.rs`, its
   `Error::OtherRelease`) and the worker's `snapshotMismatch` and
   `readInitialState` (`doenetml-core/src/cells/bridge/stateReport.ts`)
   compare major and minor, not the whole id, and refuse a later patch.
   `build.rs` keeps the full id in the snapshot.
2. **The checks.** The cross-release signature test and the session
   restore test of step 5, against a pinned previous release, in CI for
   release branches. Done as `tests/release_contract.rs`: the pinned
   release is `tests/release-baseline.json` (each corpus document's
   source, input signature, and the snapshots of three generated sessions
   with what each lets a student change), recorded anew with
   `RELEASE_BASELINE=1` when a release is cut. It runs with every test.
   A session's own state can rule an input out (an iteration it removed, a
   graph it collapsed), so "every input stays usable" is checked as: what
   took a change restored under the recorded release takes one now.
3. **The documents.** ADR 0017's status names this ADR for step 6 and for
   credit. `api.md`'s Snapshots section, and the `save_state` comment in
   `cells-wasm/src/lib.rs` (which still says "differs from its default"),
   are updated.
4. **The version.** The release id's version (`build.rs`) is the DoenetML
   release's, from its npm packages, in place of the crate's `0.1.0`; the
   source revision stays after it. Done. The baseline is recorded once each
   release is out (`docs/RELEASING.md`); until a new minor release is, there
   is none for it to follow, and the check passes.
