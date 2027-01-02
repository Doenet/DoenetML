// The capabilities of the engine: what a document may ask of it, each named
// by the code that is there for it. Kept by hand; read by
// scripts/coverage-report.mjs, which works out from a coverage run which
// tests ask for each capability and what other code runs only for them.
//
// An entry is a path relative to crates/cells-core/src: a file
// (`tick/snap.rs`), a folder (`compile/compare/`) or one function of a file
// (`compile/read/maths.rs::inline_evaluation`). A file belongs to at most
// one capability. List the code that exists *for* the capability, not all
// the code it runs: the report finds the rest.
//
// When a file is renamed or a capability's code moves, change its entries;
// `node scripts/capabilities-check.mjs` (part of `npm run lint`) fails
// on an entry that names nothing. When the report's unexplained clusters
// show code that serves one purpose not listed here, add the purpose.

export default [
    // ---- What every document runs ------------------------------------
    {
        name: "template graph",
        what: "Every template stamped once to stand for every count and pick, which the check reads (ADR 0032 step 8, ADR 0035).",
        entries: [
            "compile/graph/mod.rs",
            "compile/graph/expand.rs",
            "compile/graph/walk.rs",
            "compile/graph/define.rs",
            "compile/graph/rows.rs",
            "compile/graph/math.rs",
            "compile/stages/check.rs",
            "build/coverage.rs",
        ],
    },
    {
        name: "cycle check",
        what: "No dependency loop can close at any count (ADR 0012).",
        entries: ["compile/graph/cycles.rs"],
    },
    {
        name: "load-time constants",
        what: "Which ports no tick changes and what each can be, for load-time choices and folding (ADR 0028, ADR 0037).",
        entries: ["compile/graph/eval.rs", "program/range.rs"],
    },
    {
        name: "refused requests",
        what: "A warning for each request whose inverse could not land (ADR 0026).",
        entries: ["compile/graph/refuse.rs", "program/refuse.rs"],
    },
    {
        name: "sharing",
        what: "Two ports that compute the same thing share one cell (ADR 0033).",
        entries: ["compile/stages/share.rs"],
    },
    {
        name: "port types",
        what: "Every port's type inferred when sealing (ADR 0032).",
        entries: ["compile/stages/seal/types.rs"],
    },
    {
        name: "author types",
        what: "What a component, an entry or a reference is, in an author's words (ADR 0076).",
        entries: [
            "components/types.rs",
            "components/types.props.rs",
            "components/types.places.rs",
            "components/types.export.rs",
            "components/one_value.rs",
            "compile/read/types.rs",
            "compile/read/same_as.rs",
        ],
    },
    {
        name: "live cells",
        what: "Only what an output reads is computed (ADR 0019).",
        entries: ["build/live.rs", "document/outputs.rs"],
    },
    {
        name: "writable classing",
        what: "A value is essential only where a student's action can write it (ADR 0018).",
        entries: ["build/writable.rs", "document/interactive.rs"],
    },
    {
        name: "boxing",
        what: "An element that cannot be built becomes an error in place, and so does what reads it (ADR 0013, ADR 0050).",
        entries: ["compile/ir/boxes.rs", "compile/stages/link/mod.rs"],
    },
    {
        name: "unread attributes",
        what: "An attribute nothing reads is refused (ADR 0021).",
        entries: ["compile/stages/link/unread.rs"],
    },
    {
        name: "diagnostics and lint",
        what: "Errors, warnings and lint findings tied to the source (ADR 0013, ADR 0014).",
        entries: [
            "compile/diagnostics.rs",
            "compile/stages/lint.rs",
            "dast/parse_errors.rs",
        ],
    },
    {
        name: "references",
        what: "Names looked up through template scopes and `$a.b[k].c` paths, resolved per build.",
        entries: [
            "compile/read/refs.rs",
            "compile/ir/refs.rs",
            "build/expand/resolve.rs",
        ],
    },
    {
        name: "math text",
        what: "Math text tokenized and parsed once at compile time, and lowered to numeric instructions where it can be (ADR 0005).",
        entries: [
            "compile/ir/expr.rs",
            "compile/ir/math.rs",
            "compile/stages/parse.rs",
            "build/expand/math.rs",
        ],
    },
    {
        name: "saved state",
        what: "Stable keys for elements, slots and scopes, and a session's essential cells saved by them (ADR 0017).",
        entries: ["compile/stages/seal/keys.rs", "document/state.rs"],
    },

    // ---- What some documents ask for ---------------------------------
    {
        name: "inverses",
        what: "A request on a derived cell pushed back to essential cells (ADR 0003, ADR 0006, ADR 0026).",
        entries: [
            "tick/invert.rs",
            "build/orient.rs",
            "program/vector.rs::invert",
            "program/vector.rs::invert_rigid",
        ],
    },
    {
        name: "sticky snapping",
        what: "A member of a sticky group a request moves is pulled onto the others (ADR 0007).",
        entries: ["tick/snap.rs", "document/sticky.rs"],
    },
    {
        name: "point constraints",
        what: "A point's constraints applied in order as one operator (ADR 0080).",
        entries: ["program/constrain.rs"],
    },
    {
        name: "symbolic engine",
        what: "Math cells that hold a handle into math-expressions, computed in the tick (ADR 0008, ADR 0011).",
        entries: [
            "sym/engine.rs",
            "sym/tree.rs",
            "sym/display.rs",
            "sym/compare.rs",
            "sym/workarounds.rs",
            "sym/parse_opts.rs",
            "sym/linear.rs",
        ],
    },
    {
        name: "functions",
        what: "A function as its pieces: sampled, searched for extrema, interpolated (ADR 0049, ADR 0061).",
        entries: [
            "sym/extrema.rs",
            "sym/interpolate.rs",
            "sym/brent.rs",
            "sym/formula.rs",
            "document/functions.rs",
        ],
    },
    {
        name: "inlined evaluations",
        what: "`$f(x)` inside math inlined as the function's expression (ADR 0075, ADR 0088).",
        entries: ["compile/read/maths.rs::inline_evaluation"],
    },
    {
        name: "subsets of reals",
        what: "Unions of intervals and points as a value.",
        entries: ["sym/subset.rs"],
    },
    {
        name: "aggregates",
        what: "A port that is an operator over a collection whose count a build settles: a collect, a list over a repeat (ADR 0041).",
        entries: ["build/expand/aggregate.rs", "compile/graph/aggregate.rs"],
    },
    {
        name: "repeat sequences",
        what: "What a repeat iterates over: a sequence's item, a literal list, a group's items (ADR 0040, ADR 0041).",
        entries: [
            "compile/stages/outline/repeat_items.rs",
            "compile/stages/plan/items.rs",
            "compile/stages/plan/repeat_literal.rs",
            "compile/stages/plan/repeat_group.rs",
            "build/structure.rs",
        ],
    },
    {
        name: "function iterates",
        what: "`<functionIterates>` and a repeat over its iterates.",
        entries: ["compile/stages/plan/iterates.rs"],
    },
    {
        name: "shapes over a repeat",
        what: "A shape whose vertices are a repeat's points (ADR 0075).",
        entries: [
            "compile/stages/outline/over_iterations.rs",
            "compile/stages/plan/over_iterations.rs",
        ],
    },
    {
        name: "lists",
        what: "A list's entries as rows: its own, a reference's, a math value's (ADR 0041, ADR 0063).",
        entries: [
            "compile/stages/outline/lists.rs",
            "compile/stages/outline/over_values.rs",
            "compile/stages/plan/lists.rs",
            "compile/stages/plan/rows.rs",
            "build/expand/rows.rs",
        ],
    },
    {
        name: "point lists",
        what: "The points of an attribute such as `through`, and a point written as arithmetic over tuples (ADR 0083).",
        entries: ["compile/read/points.rs", "compile/read/vector_math.rs"],
    },
    {
        name: "math entries",
        what: "A coordinate read of a math holding its entries (ADR 0064).",
        entries: ["compile/stages/plan/entries.rs"],
    },
    {
        name: "choices",
        what: "`<select>` and `<conditionalContent>`: a template per branch, an interface over them (ADR 0009).",
        entries: [
            "compile/ir/choice.rs",
            "compile/stages/outline/choice.rs",
            "compile/stages/plan/choice.rs",
            "compile/stages/seal/choice.rs",
            "build/expand/choice.rs",
        ],
    },
    {
        name: "variants",
        what: "A document's variants, chosen at load, and what each load-time choice picks (ADR 0085).",
        entries: [
            "compile/variants.rs",
            "build/expand/variants.rs",
            "document/variants.rs",
        ],
    },
    {
        name: "distributions",
        what: "The distributions a sampler draws from beside the uniform.",
        entries: ["program/dists.rs"],
    },
    {
        name: "answers",
        what: "An answer's synthetic children, what it checks and how it is scored (ADR 0077).",
        entries: [
            "compile/stages/outline/answer.rs",
            "compile/stages/plan/answer.rs",
            "compile/read/answer.rs",
            "document/sections.rs",
        ],
    },
    {
        name: "conditions",
        what: "Comparisons and boolean operators over math.",
        entries: ["compile/stages/plan/condition.rs"],
    },
    {
        name: "copies",
        what: "Container copies given clones, a clone's plan remapped from its original's, a copy with state seeded when shown (ADR 0056, ADR 0093).",
        entries: [
            "compile/stages/outline/copies.rs",
            "compile/stages/plan/copies.rs",
            "compile/stages/plan/remap.rs",
            "compile/read/rebase.rs",
            "document/copies.rs",
        ],
    },
    {
        name: "inner inputs",
        what: "The inputs a component owns (ADR 0045).",
        entries: ["compile/stages/outline/inner.rs"],
    },
    {
        name: "actions",
        what: "A type's actions, each a function over the document (ADR 0040, ADR 0042).",
        entries: ["document/act.rs"],
    },
    {
        name: "text in the tick",
        what: "The one string a tick may make (ADR 0053).",
        entries: ["program/texts.rs"],
    },
    {
        name: "step gates",
        what: "What a type with a step gate shows of its children (ADR 0062).",
        entries: ["document/cascade.rs"],
    },
    {
        name: "counters",
        what: "Document-wide counters, counted when read (ADR 0044).",
        entries: ["document/counters.rs"],
    },
    {
        name: "display settings",
        what: "A number's rounding and display settings as values (ADR 0058, ADR 0071).",
        entries: ["compile/stages/plan/display.rs", "document/display.rs"],
    },
    {
        name: "fixed",
        what: "`fixed`, `fixLocation` and what a drag may move (ADR 0022, ADR 0070, ADR 0087).",
        entries: ["compile/stages/plan/fix.rs"],
    },
    {
        name: "anchors",
        what: "Where a value is drawn in a graph (ADR 0047).",
        entries: ["compile/stages/plan/anchor.rs"],
    },
    {
        name: "styles",
        what: "Style definitions, palettes and colors settled at load, and list-item layout (ADR 0084).",
        entries: ["style/", "document/styles.rs", "document/list_items.rs"],
    },
    {
        name: "blank text",
        what: "Which elements keep whitespace-only text among their children.",
        entries: ["compile/stages/outline/blank_text.rs"],
    },
    {
        name: "version comparison",
        what: "Whether an edit is safe for saved state: the input signature of two versions (ADR 0017).",
        entries: ["compile/compare/", "compile/graph/signature.rs"],
    },
    {
        name: "binary wire format",
        what: "The DAST loaded from a binary format (ADR 0002).",
        entries: ["dast/binary.rs"],
    },
    {
        name: "paths for tests",
        what: "Dotted paths as the current core's tests write them.",
        entries: ["document/paths.rs"],
    },
    {
        name: "trace",
        what: "The load trace and per-phase profile.",
        entries: ["trace.rs", "profile.rs"],
    },
];
