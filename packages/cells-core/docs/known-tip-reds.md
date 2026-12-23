# Known reds on the tip of `claude/cells-exit`

The integrator (stream 14) keeps this list. It has one line for each test or case that is red on
the current tip, and one for each regression that a cells marker hides. The integrator updates it
every hourly pass, and when a stream reports a fix. Before you push, check your red against this
list. A red listed here is not yours to chase.

**Status** is one of: _routed_ (sent to the owner, no reply yet), _owned_ (the owner has taken it),
_fixing_ (a fix is in progress), _fixed in `sha`_ (fixed, to be confirmed on the next pass) or
_decided_ (an accepted divergence, with its reference).

**Confirmed** is the time (UTC) and tip of the last integrator pass that saw the red.

A red you see that isn't here may come from stale builds. For example, the select spec showing
`doenet-w0145` where `doenet-e0099` is expected means a stale parser `dist`. Rebuild the wasm (pkg
and pkg-test) and run `npm run test:before -w @doenet/doenetml-worker-javascript` first.

## Red on the tip

The integrator no longer re-records a regression to keep the tip clean. These cases fail until
their owner fixes them, or re-records the marker if the change is intended.

| Test or case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| `principles/copies.md` "a copy of a name in a case is made again from that case after a reload": the refusal is lifted, but after step 1 (typeMath) it shows `m: [7] m: [7]`, expected `m: [1] m: [7]` | fe6d97f42 | stream 21 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/visibility.test.ts` under exam flags, for `copies.md` "a copy of a name in a case…" and both "a copy made as its source's case changes…" cases: "2 branches of a `<conditionalContent>` at once (at most 1)" | fe6d97f42 | stream 21 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/diagnostics.md` "a collect from a case not made is an info that follows the case" and `tags/collect.md` "a graph in a case is collected while the case is shown": `cells-unsupported`, a `<section>` (a `<graph>`) in a branch interface, at the conditional | fe6d97f42 | stream 21 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/lists.md` "a collect of values is read as its entries by each kind of parent", "hidden content between an entry and its list…" and `principles/values.md` "a list of two repeats keeps each iteration's display settings": `cells-unsupported`, "a `<repeat>`, `<collect>` or `<sequence>` whose count a value gives beside other items of a typed `<list>`…" | 49ea8d781 (#4176) | stream 11 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/references.md` "names in a list are reached through an extend of a group holding it…": `cells-arity-mismatch` at `<list name="ne" extend="$nl"/>` ("expects 1 cell(s) but the reference supplies 33") | 49ea8d781 (#4176) | stream 11 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": the refusal is lifted, but each step has `doenet-w0223` ("this `<updateValue>` changes nothing…") with no node | 64be4adfb | stream 9 (stream 4 if stream 9 has retired) | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/properties.md` "a chain after a literal index past the end the DoenetML fixes, or below 1, is an error": no error at `$pg.vertices[4].x.latex`, `$pl[5].x.latex`, `$v.xs[3].text` | 2d1a5978b (#4417) | session …4aqzUcVxtVYfb5A2h | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/choices.md` "a case or option that copies one it is in is a cycle, an error, and the rest loads": does not load (wasm "memory access out of bounds"; natively a stack overflow) | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/choices.md` "a name after a tag made from a select is its property…": step 1 (load) is "the core planned an element it cannot build (a core bug): a `<math>` that was never parsed" | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/choices.md` "with large parameters, a count is rounded up only within their floating point…": `<sequence to="1000+0.3" step="0.1">` is refused ("more than 1000 numbers"), and `$f[1]` is blank | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/copies.md` "a copy of a math's value keeps how the math was simplified…": `<math copy="$m.value"/>` is now refused ("a prop that is not one value"), where only `$mc.simplify` was | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/inheritance.md` "a function drawn as text is in its paragraph's text color…": `e` renders in `#D4042D`, expected black | between d24e284c9 and 96b477036 (candidates 1d65cb7fb, 7a3e384d8) | stream 13 (styles) | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/runCase.test.ts` (cells) "a whole regular polygon dragged": the self-test expects the drag to throw a `TypeError`, and the drag now runs (`$s.center is [[0,0]], expected "(1,1)"`) | unknown | prototype team | routed | 2026-12-23 18:50, 28cae2274 |
| `pretext/pretextParity.test.ts`: `guides/check-accessibility.mdx#c7c4ee333c`, `reference/abs.mdx#538eac7456`, `reference/choiceInput.mdx#bec8664973`, `reference/conditionalContent.mdx#7f6f16dcb7`: the graph placeholder's description renders its math as `x^2`, or a blank, or nothing, where the current core gives `x²` and `＿` | 1ac0ff163 (#2952) | session …4mB6Ty5r1jsQFLFz7 | routed | 2026-12-23 18:50, 28cae2274 |

## Regressions a cells marker hides

The integrator re-recorded these markers before this list existed. Each is a regression routed to
its owner. When the fix lands, the marker shows an unexpected pass, or its lines drift, and the
integrator clears them.

| Case | Since | Owner | Status |
| --- | --- | --- | --- |
| `lists.md` "a property after an index into a list operator's results is the result's…" (`cells-path-too-deep` at `$c[2].value`) | fc9420adf | stream 11 | routed |
| `lists.md` "a list operator's results are read as its entries by each kind of parent…" (`cells-arity-mismatch` at `<list type="number">$which</list>`) | 5477df1d0 | stream 11 | routed |
| `lists.md` "in a shuffle, a hidden repeat around an item…" (`cells-arity-mismatch` at a shuffle of a hidden `repeatForSequence`) | likely 5477df1d0 | stream 11 | routed |
| `tags/polygon.md`, `tags/lineSegment.md` "an index from an input reaches…" and `tags/conditionalContent.md` "what is entered in an extend's case…" (shows `( ＿, ＿ )` where ＿ is expected) | likely 7b3196d15 or f63ea24c3 (#3447, #2989) | unassigned | to bisect |
| `lists.md` "what is typed in an entry of a reference to a group holding a collect of inputs…" (`cells-unsupported` at `$al1b`) | surfaced by 9d22872b3; cause is #3868 linking | stream 3 | owned (the marker has no duplicate lines) |

## Cleared in pass 13 (28cae2274)

- `tags/conditionalContent.md`, the two "a condition … beside cases" cases: fixed in db7d188af
  (stream 3).
- `copies.md` "a copy made as its source's case changes…" (both): the `<p>` in a branch interface
  is no longer refused (fe6d97f42); see the visibility row above.
- `values.md` "a reference past a repeat's end among a list's items…": the lands-nowhere lines no
  longer happen.
- `tags/choiceInput.md` "with selectMultiple…": the lands-nowhere lines are dropped (ba5585c85);
  #3695 remains.
- `answers.md` q30 (bedb08078, stream 2) and `tags/repeat.md` "in an award, isResponse…"
  (stream 2): fixed, with the markers re-recorded by stream 2.
- `lists.md` "a point in a list of points keeps its properties" (styleNumber): passes on the tip,
  likely fixed by 1d65cb7fb.
- The cargo `the_core_names_no_type` (c5bc2891b), the two screening records and the editMath
  self-test (6ac681605): pass on the tip.
- The lib fold spec "no operands…" (reported by stream 3): passes on the tip (lib 496/496).

## Decided, not regressions

- `tags/repeat.md` "a value from literal text takes a change": the `cells-request-lands-nowhere`
  warning is deliberate until #3819 lands (stream 4).
- `answers.md` "one value, a tuple, a set…": cells emits no run-time info for a list typed into a
  non-list answer, because its diagnostics are compile-stage (stream 2).
- `properties.md` "a property after an entry of a list or a collect…" and "a chain through an index
  from an input…": since 2d1a5978b, the `doenet-i0054` infos at an index a reader enters are the
  #3949 divergence (ADR 0013), recorded in their markers.
