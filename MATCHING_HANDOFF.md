# `<matching>` handoff (delete this file before opening the PR)

Status as of 2026-12-05. Branch `feat/matching`, stacked on `feat/parsons` (PR #1963, not merged).
No PR opened yet.

## What it is

A matching problem with Runestone/PreTeXt parity (cardsort and many-to-many matching), with
distractors on both sides, and built to WCAG 2.2 AA.

```xml
<matching premisesLabel="Events" responsesLabel="Years">
  <label>Match each event with the year it happened.</label>
  <match><premise>Louisiana Purchase</premise><response>1803</response></match>  <!-- 1-1 -->
  <match><premise>2+3</premise><premise>4+1</premise><response>5</response></match> <!-- many-1 -->
  <match><response>1776</response></match>   <!-- distractor response -->
  <premise>The Moon landing</premise>        <!-- distractor premise: correct = left unmatched -->
</matching>

<matching allowMultipleMatches>              <!-- many-to-many -->
  <label>Cards</label>
  <premise matches="$jack $heart">Jack of Hearts</premise>
  <response name="jack">Jack</response> <response name="heart">Heart</response>
  <response name="club">Club</response>      <!-- distractor -->
</matching>
```

Attributes: `shuffleOrder` (default true; premises and responses are shuffled separately for each variant),
`allowMultipleMatches` (default false), `matchPartial` (default **true**, which differs from `<answer>`;
`false` = all-or-nothing), `premisesLabel` / `responsesLabel` (defaults "Items" / "Matches"),
plus the usual scored-component attributes.

Grading: each premise's score = |chosen ∩ correct| / |chosen ∪ correct|, which is 1 when both are empty;
the credit is the average over premises.

## Files

- Worker (`packages/doenetml-worker-javascript/src/`): `components/Matching.js` (main),
  `MatchingItem.js` (shared base), `Premise.js`, `Response.js`, `Match.js` (a composite like
  `<group>` that expands into its premises and response, tagged with a shared `matchGroup`), `utils/permutations.js`
  (shuffle helpers, now shared with Parsons), registered in `ComponentTypes.js`.
- Renderer: `packages/doenetml/src/Viewer/renderers/matching.tsx` + `matching.css`.
- i18n: `packages/i18n/locales/en/{chrome,content,diagnostics}.ftl`, codes `doenet-w0166`–`w0170`.
- Docs: `packages/docs-nextra/pages/reference/matching.mdx` (+ `_meta.ts`, `componentTypes.mdx`,
  `guides/check-accessibility.mdx`). Changeset: `.changeset/matching-component.md`.
- Tests: `.../src/test/tagSpecific/matching.test.ts`, `packages/test-cypress/cypress/e2e/tagSpecific/matching.cy.js`,
  plus cases in `accessibility/basicTests.cy.js` and `darkModeRendererAccessibility.cy.js`.

## Design decisions worth knowing

- `<match>` is a composite, not a load-time rewrite of the children: that rewrite step (sugar) must keep every
  original child, so it can't drop the `<match>`. `<matching>` must NOT have a child group for `match`, or
  the composite stays a child instead of expanding (it is listed via `additionalSchemaChildren` instead).
- Saved state (`matchState`) uses the order the items were written in, so restoring survives shuffling.
- `correctMatchesChecked` is a renderer-facing flag that only forces the answer-key warnings
  to fire at load; the answer key itself is never sent to the renderer.
- Non-drag path (WCAG 2.5.7): a native `<select>` per premise (or a disclosure button + checkboxes in
  multi mode). Responses get letter badges A, B, C… so options like "B: 1863" point at something visible.
- Not done from the original plan: moving Parsons' drag / live-announcer code into shared hooks
  (skipped to avoid changing Parsons while the tests couldn't run).

## Test status (all passing at handoff)

Worker matching+parsons 30/30 · Cypress matching 6/6 · a11y basicTests 42/42 · dark mode 38/38.
Automated stand-ins for a manual a11y pass (accessibility tree, keyboard-only solve, focus rings, reflow at 320/640 px,
text spacing, forced colors) were all OK. Not done: listening with real VoiceOver.

Known nit (pre-existing, shared component): the Check Work button reads its name twice ("Check Work Check Work").

## Setting up on another machine

```bash
git fetch origin && git switch feat/matching
npm ci
# Rust is needed for the WASM worker (tests and Cypress):
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown
export PATH="$HOME/.cargo/bin:$PATH"
npm run build -w @doenet/doenetml-worker-rust

# worker tests
npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/tagSpecific/matching.test.ts src/test/tagSpecific/parsons.test.ts
# Cypress (build, then preview in another terminal, then run headless)
npm run build -w @doenet/test-cypress
npm run preview -w @doenet/test-cypress -- --host 127.0.0.1 --port 4173 --strictPort
npm exec -w @doenet/test-cypress -- cypress run -b chrome --headless --config-file cypress.config.js \
  --config video=false,retries=0,specPattern=cypress/e2e/tagSpecific/matching.cy.js
```

After changing components: `npm run build:schema -w packages/static-assets`; after changing `.ftl`
files: `npm run codegen -w @doenet/i18n` and `npm run lint:i18n`.

### Live preview

Paste examples into `packages/test-viewer/src/test/testCode.doenet` (don't commit that file), then
`npm run dev -w @doenet/test-viewer` and open the URL it prints. The Runestone examples are in the docs page.

## Next

- [ ] Changes requested by Anurag (list them here)
  - [x] 5 Dec: placed chips are indented 1em under their response (`.matching-placed`), and in single-match
    mode a matched premise is "used up": it leaves the left column and shows only as its chip (rendered in full),
    which has a "Move … to" select (move or unmatch) and the × button; removing it restores it to its shuffled place.
    Focus follows (next unmatched premise's select, else the new chip's select; after removal, the restored
    premise's select). All placed: the left column says so (`matching-all-placed`). Multi mode unchanged.
    Renderer and i18n only; saved state and grading untouched.
  - [x] 5 Dec: selects no longer act on `change` (arrow keys on a closed select fire it on every press on
    Windows/ChromeOS/Linux): each select stores a pending choice and a Match / Move button beside it applies it
    (aria-disabled until the choice differs). Multi mode's checkboxes unchanged (Space toggles once).
- [ ] Optional: listen with real VoiceOver (Cmd+F5, then Tab through the problem)
- [ ] Delete this file, then open the PR stacked on #1963 (base `feat/parsons`)
