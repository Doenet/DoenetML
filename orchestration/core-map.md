# Map of the cells core: find the place with few reads

For someone fixing a spec case. All paths are under `packages/cells-core/crates/cells-core/`. The design is in `ARCHITECTURE.md` ("The pipeline", "The main types") and the four short guides in `packages/cells-core/docs/guide/`. Don't read those whole for a small fix. Line numbers move, so this page gives names to search for.

## Which file, by what is wrong

| What you see | Look first in `src/` | Then |
|---|---|---|
| A prop, attribute or default of one tag | the tag's own file under `components/` (`geometry/`, `values/`, `inputs/`, `containers/`, `operators/`, `structure/`) and its `.spec.rs` beside it | `components/decl.rs` (what a declaration can say), `components/define.rs` (`component!`) |
| `$a.b[k].c` finds the wrong thing, or is refused | `compile/read/refs.rs` | `compile/ir/settled.rs`, `build/expand/resolve.rs` |
| `extend` or `copy` | `compile/stages/outline/copies.rs` (making the clones), `compile/stages/plan/copies.rs` (sharing the state) | `compile/ir/record.rs` (attributes merged over the referent's) |
| Repeats, lists, collects | `compile/stages/outline/lists.rs`, `repeat_items.rs`; `compile/stages/plan/lists.rs`, `iterates.rs` | `build/expand/mod.rs`, `build/expand/aggregate.rs` |
| Conditions and answers | `compile/stages/plan/condition.rs`, `answer.rs` | `compile/read/answer.rs`, `document/act.rs` (submit, trigger) |
| Math text read wrongly | `compile/read/maths.rs` | `sym/engine.rs` |
| LaTeX read wrongly (typed, or `format="latex"`) | `sym/latex_input.rs`, `convert_latex` in `sym/engine.rs` | `sym/parse_opts.rs` |
| What a reference in a math may hold | `compile/stages/seal/types.rs` (`LeafShape`) | `build/expand/math.rs`, `compile/graph/math.rs`, which must agree with it |
| Text, latex or number formatting | `compile/stages/plan/display.rs` | the `*_text` and `*_latex` methods of `plan/ctx.rs` |
| Which digits an entry or an item is shown with | `shown_by` in `plan/lists.rs`, `settings_of_pieces` in `plan/repeat_literal.rs`, `item_holds_entries_settings` in `plan/iterates.rs` | `document/display.rs` for the view |
| A drag or a typed value goes to the wrong place | `tick/invert.rs` | the operator's inverse in `program/` |
| Right value, wrong in the renderer | `view/graph.rs`, `view/elements.rs`, `view/rest.rs` | `packages/doenetml-core/src/cells/bridge/` (stream P1's) |
| A selection's or a sequence's parameters, checked at load | `compile/graph/eval.rs` (`check_choices`, `check_sequence`), `compile/graph/eval/combos.rs` | `compile/graph/define.rs` (what a reader can change) |
| A request refused, or reaching its source twice | `compile/graph/refuse.rs`, `program/refuse.rs` | `tick/invert.rs` |
| A property after an index or of an item (`$l[2].text`) | `compile/stages/outline/entry_rows.rs` | `compile/read/refs.rs` |
| A property after a select or a conditional (`$s.x`) | `compile/stages/outline/branch_props.rs`, `repeat_copies.rs` (`wrap_indexed_refs`) | the choice part of `compile/read/refs.rs` |
| A tag made from what each case or option holds | `compile/stages/outline/copies.rs` (`hold_what_each_holds`) | |
| An attribute read back as a property or by the view (`boxed`, `hide`) | `components/derived.rs`, `compile/stages/plan/display.rs` | `document/request.rs` (`attr_through`) |
| A missing or wrong diagnostic | `compile/stages/lint.rs` (source alone), else the planner that refuses | `compile/diagnostics.rs`, `error.rs` |
| An error box where there should be none | `compile/stages/link/`, `compile/stages/check.rs` | `docs/guide/compile.md`, "Error boxes" |

## The files too long to read

- `compile/read/refs.rs` (17,400 lines). One method, `walk_ref_from`, is 3,700 of them. Search it by the diagnostic or by a word of the reference form.
- `compile/stages/plan/ctx.rs` (12,400 lines): more than 500 methods, what a planner can ask for. Look here for an existing method before adding one.
- `components/mod.rs` (4,400 lines): the list of tags, then small tables, then tests from `mod tests` on.

## Reading with few calls

List the methods whose names match, with line numbers:

    grep -nE '^    (pub(\([a-z]+\))? )?fn \w*hide' src/compile/stages/plan/ctx.rs

Print two whole methods in one call:

    for f in path_hides known_text_from; do awk "/^    (pub(\\([a-z]+\\))? )?fn $f[(<]/,/^    }\$/" src/compile/stages/plan/ctx.rs; done

See what an earlier fix of the same kind touched, before searching the code:

    git log --oneline -8 --stat --grep='extend' -- packages/cells-core

- Ask for everything you already know you need in one command.
- Cut output at the source (`grep -m`, `sed -n`, `tail`), and read more only if it wasn't enough.
- Run the native tests near a change with `node scripts/test-all.mjs <filter>...` in `packages/cells-core`. It builds the test files as one binary, which is sooner than linking each one; with no filter it runs them all.
