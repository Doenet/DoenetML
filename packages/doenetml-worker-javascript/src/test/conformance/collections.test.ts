import { beforeAll, describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { takeErrorsReportedAfterLoad } from "../utils/errorsAfterLoad";
import { typedListTagDeprecations } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import type { PrincipleId } from "../principles/registry";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The collection conformance matrix (#2712 item 1): every source of several
 * things × every behavior, each cell a small piece of DoenetML and what the
 * principles (LISTS-1.3..5, REFERENCES-2.2, LISTS-2.5, DIAGNOSTICS-2.7, LISTS-1.7, LISTS-2.9) say it gives.
 *
 * How to read it:
 * - A **source** (a column) is a collection: a `<list>` of values or of
 *   objects, a typed list, `<sequence>`, `<collect>`, `<sort>`, `<shuffle>`,
 *   `<repeat>`, `<select numToSelect="2">`, `$P.xs`, `$poly.vertices`, and
 *   `<list extend="$cc.r"/>`. Each is written with 3, 2, 1 and 0 items where it
 *   can be (`counts`). Two more columns follow from each: a **reference** to it
 *   (`<tag name="r" extend="$s"/>`, the same component, REFERENCES-1.9) and an **index**
 *   into it (`$s[2]`, one thing, LISTS-1.3).
 * - A **behavior** (a row) is one cell's DoenetML, written on one line, and
 *   the text and the diagnostic codes on that line it gives. Expected values
 *   are the same for every source, given its items and their type, or say
 *   why they differ (a comment naming the principle).
 * - All the cells of a source share one document, so one core per source.
 * - A cell whose behavior today disagrees with the principles is `it.fails`,
 *   with the gap it shows (`gapOf`). A gap that one load-time description
 *   (#2712 item 2) closes says so.
 * - When a fix closes a gap, its `it.fails` tests pass, which Vitest reports
 *   as failures, so the fix is noticed. Remove (or narrow) the gap's rule in
 *   `gapOf` so its cells become `it`. For a reference proved to name nothing
 *   (#2674), also change the cell's expected `w` code to the new error code,
 *   and drop its companion "is an error at load" test (`provenNothing`).
 */

type ItemType =
    "math" | "number" | "text" | "boolean" | "point" | "vector" | "interval";

type Source = {
    /** The column's name in test titles. */
    label: string;
    /** The DoenetML defining the collection with `n` items, on its own lines. */
    define: (n: number) => string;
    /** How a cell refers to the collection with `n` items. */
    ref: (n: number) => string;
    /** The tag an `extend` or `copy` of it is written with. */
    tag: string;
    /** The counts it is written with. */
    counts: number[];
    /** The type of its items (LISTS-2.5). */
    type: ItemType;
    /** Its first `n` items' texts in order, or `null` for a random order. */
    items: ((n: number) => string[]) | null;
    /** A property of the source that is not its own (LISTS-2.3). */
    property: string;
    /** A name written in its items, and what an index then that name gives. */
    name?: string;
    /** A list-valued property: it has no settings of its own (`hide`). */
    isProperty?: boolean;
    /** An item is a wrapper (an iteration or a pick), not a component. */
    itemIsWrapper?: boolean;
    /** A scalar tag of it with one item or none, where REFERENCES-2.2 decides
     * it: `e0064` for a `<repeat>`, `<collect>` or `<sequence>` at any
     * count ("a composite the DoenetML does not guarantee stands for one
     * component"), and the item for a `<sort>` or `<shuffle>` holding one
     * ("holds at most one component"). Left out where the principles don't
     * decide it (a list of one or none, and a sort or shuffle of none). */
    scalarOfFew?: "e0064" | "item";
    /** Its count may not be proved at load (DIAGNOSTICS-2.7), so a literal index
     * past the end isn't checked as an error. */
    countNotProved?: boolean;
};

const MATHS = ["3", "1", "2"];
/** What a reference that names nothing shows (VALUES-1.2). */
const BLANK = "＿";
const POINTS = ["(3, 4)", "(1, 2)", "(5, 6)"];

const SOURCES: Source[] = [
    {
        label: "<list> of values",
        define: (n) =>
            `<list name="s${n}">${MATHS.slice(0, n).join(" ")}</list>`,
        ref: (n) => `$s${n}`,
        tag: "list",
        counts: [3, 2, 1, 0],
        type: "math",
        items: (n) => MATHS.slice(0, n),
        property: "text",
    },
    {
        label: "<list> of objects",
        define: (n) =>
            `<list name="s${n}">${POINTS.slice(0, n)
                .map((p) => `<point>${p}</point>`)
                .join("")}</list>`,
        ref: (n) => `$s${n}`,
        tag: "list",
        // none would be an empty `<list>`, a list of values (the first column)
        counts: [3, 2, 1],
        type: "point",
        items: (n) => POINTS.slice(0, n),
        property: "x",
    },
    ...(
        [
            ["mathList", "math", MATHS],
            ["numberList", "number", MATHS],
            ["textList", "text", ["c", "a", "b"]],
            ["booleanList", "boolean", ["true", "false", "true"]],
            ["pointList", "point", POINTS],
            ["vectorList", "vector", POINTS],
            ["intervalList", "interval", ["[3, 4]", "(1, 2)", "[5, 6)"]],
        ] as [string, ItemType, string[]][]
    ).map(([tag, type, items]): Source => ({
        label: `<${tag}>`,
        define: (n) =>
            `<${tag} name="s${n}">${items.slice(0, n).join(" ")}</${tag}>`,
        ref: (n) => `$s${n}`,
        tag,
        counts: [3, 2, 1, 0],
        type,
        items: (n) => items.slice(0, n),
        property: type === "point" || type === "vector" ? "x" : "text",
    })),
    {
        label: "<sequence>",
        scalarOfFew: "e0064",
        define: (n) =>
            `<sequence name="s${n}" from="3" step="-1" length="${n}"/>`,
        ref: (n) => `$s${n}`,
        tag: "sequence",
        counts: [3, 2, 1, 0],
        type: "math",
        items: (n) => ["3", "2", "1"].slice(0, n),
        property: "text",
    },
    {
        label: "<collect>",
        scalarOfFew: "e0064",
        define: (n) =>
            `<group name="g${n}" hide>${MATHS.slice(0, n)
                .map((m) => `<math>${m}</math>`)
                .join(
                    "",
                )}</group>\n<collect name="s${n}" componentType="math" from="$g${n}"/>`,
        ref: (n) => `$s${n}`,
        tag: "collect",
        counts: [3, 2, 1, 0],
        type: "math",
        items: (n) => MATHS.slice(0, n),
        property: "text",
    },
    {
        label: "<sort>",
        scalarOfFew: "item",
        define: (n) =>
            `<sort name="s${n}">${MATHS.slice(0, n).join(" ")}</sort>`,
        ref: (n) => `$s${n}`,
        tag: "sort",
        counts: [3, 2, 1, 0],
        type: "math",
        items: (n) => sortedMaths(MATHS.slice(0, n)),
        property: "text",
    },
    {
        label: "<shuffle>",
        scalarOfFew: "item",
        define: (n) =>
            `<shuffle name="s${n}">${MATHS.slice(0, n).join(" ")}</shuffle>`,
        ref: (n) => `$s${n}`,
        tag: "shuffle",
        counts: [3, 2, 1, 0],
        type: "math",
        items: null,
        property: "text",
    },
    {
        label: "<repeat>",
        scalarOfFew: "e0064",
        define: (n) =>
            `${emptyFor(n)}<repeat name="s${n}" for="${forOf(n)}" valueName="v"><math name="m">$v</math></repeat>`,
        ref: (n) => `$s${n}`,
        tag: "repeat",
        counts: [3, 2, 1, 0],
        type: "math",
        items: (n) => MATHS.slice(0, n),
        property: "text",
        name: "m",
        itemIsWrapper: true,
    },
    {
        label: `<select numToSelect="2">`,
        define: (n) =>
            `<select name="s${n}" numToSelect="2">${MATHS.map((m) => `<option><math name="m">${m}</math></option>`).join("")}</select>`,
        ref: (n) => `$s${n}`,
        tag: "select",
        counts: [2],
        type: "math",
        items: null,
        property: "text",
        name: "m",
        itemIsWrapper: true,
    },
    {
        label: "$P.xs",
        define: (n) =>
            `<point name="P${n}" xs="${MATHS.slice(0, n).join(" ")}"/>`,
        ref: (n) => `$P${n}.xs`,
        tag: "list",
        counts: [3, 2, 1],
        type: "math",
        items: (n) => MATHS.slice(0, n),
        property: "text",
        isProperty: true,
    },
    {
        label: "$poly.vertices",
        define: (n) =>
            `<polygon name="poly${n}" vertices="${POINTS.slice(0, n).join(" ")}"/>`,
        ref: (n) => `$poly${n}.vertices`,
        tag: "list",
        counts: [3, 2, 1],
        type: "point",
        items: (n) => POINTS.slice(0, n),
        property: "x",
        isProperty: true,
    },
    {
        label: `<list extend="$cc.r"/>`,
        // its count comes through a `<conditionalContent>`, which DIAGNOSTICS-2.7
        // leaves missing unless the load checks prove the case shown
        countNotProved: true,
        define: (n) =>
            `${emptyFor(n)}<conditionalContent name="cc${n}"><case condition="true"><repeat name="r" for="${forOf(n)}" valueName="v"><math>$v</math></repeat></case></conditionalContent>\n<list name="s${n}" extend="$cc${n}.r"/>`,
        ref: (n) => `$s${n}`,
        tag: "list",
        counts: [3, 2, 1, 0],
        type: "math",
        items: (n) => MATHS.slice(0, n),
        property: "text",
    },
];

/** A repeat's `for` of `n` maths. An empty `for` is invalid (`e0072`), so
 * none is a reference to an empty `<mathList>`. */
function forOf(n: number) {
    return n === 0 ? "$z" : MATHS.slice(0, n).join(" ");
}
function emptyFor(n: number) {
    return n === 0 ? `<mathList name="z"/>\n` : "";
}

/** Maths sorted by value, as a `<sort>` sorts them (LISTS-2.5). */
function sortedMaths(items: string[]) {
    return [...items].sort((a, b) => Number(a) - Number(b));
}

/** The items as a `<sort>` of them orders them (LISTS-2.5), or `null` for
 * an error: a sort of objects other than points and vectors needs
 * `sortByProp` (`e0080`, LISTS-2.5). */
function sortedItems(type: ItemType, items: string[]): string[] | null {
    switch (type) {
        case "math":
        case "number":
            return sortedMaths(items);
        case "text":
            return [...items].sort();
        case "boolean":
            // false before true, as values compare
            return [...items].sort((a, b) =>
                a === b ? 0 : a === "false" ? -1 : 1,
            );
        case "point":
        case "vector":
            // by first coordinate here, where the first coordinates differ
            return [...items].sort(
                (a, b) =>
                    Number(a.slice(1).split(",")[0]) -
                    Number(b.slice(1).split(",")[0]),
            );
        case "interval":
            return null;
    }
}

/** Whether items of this type stand in as maths: a function takes them as
 * arguments, and brackets in a `<math>` hold them (LISTS-1.7, LISTS-2.9). A text
 * is read as a math (REFERENCES-2.2: math, number and text among each other); a
 * boolean is not a math (VALUES-1.4), so it is a type mismatch there
 * (`w0203`). */
function isMathLike(type: ItemType) {
    return type !== "boolean";
}

/** The scalar tag of an item of this type, for `<T extend="$s"/>`. */
function scalarTag(type: ItemType) {
    return type;
}

/** One cell: a line of DoenetML naming a component `name`, and what the
 * component's text and the diagnostics on that line should be. */
type Cell = {
    row: string;
    /** The DoenetML, one line. */
    doenetML: string;
    /** The component whose `text` is checked. */
    name?: string;
    /** The expected text, given the source's items. */
    text?: (items: string[]) => string | null;
    /** A second component whose text must equal the first's. */
    sameAs?: string;
    /** The codes of the diagnostics on the line, sorted, or `null` for
     * any. */
    codes: string[] | null;
    /** A code that must be among the line's diagnostics (others allowed). */
    someCode?: string;
    /** The text must not be blank or empty (it has no other to equal). */
    notBlank?: boolean;
    /** A reference the DoenetML proves names nothing: besides `codes`
     * (today's warning), a second test checks that it is an error at load
     * (DIAGNOSTICS-2.7, #2674). */
    provenNothing?: boolean;
};

/** The rows for a collection referred to as `ref`, with `n` items. `id`
 * names its components uniquely in the document. */
function collectionCells({
    source,
    ref,
    n,
    id,
    tag,
    isProperty,
}: {
    source: Source;
    ref: string;
    n: number;
    id: string;
    tag: string;
    isProperty: boolean;
}): Cell[] {
    const type = source.type;
    const cells: Cell[] = [];
    const join = (items: string[]) => items.join(", ");

    // an index (LISTS-2.3, NAMES-1.3): `$s[k]` is item k
    if (n >= 1) {
        const k = Math.min(2, n);
        cells.push({
            row: "index",
            doenetML: `<p name="index_${id}">${ref}[${k}]</p>`,
            name: `index_${id}`,
            text: (items) => items[k - 1],
            codes: [],
        });
    }
    // an index past the end: missing (VALUES-1.2)
    cells.push({
        row: "index past the end",
        doenetML: `<p name="past_${id}">${ref}[${n + 1}]</p>`,
        name: `past_${id}`,
        text: () => BLANK,
        codes: null,
    });
    // The count is fixed by the DoenetML for every source here but one
    // (`countNotProved`), so it is an error at load (DIAGNOSTICS-2.7, "a literal
    // index past an end fixed by the DoenetML").
    if (!source.countNotProved) {
        cells.push({
            row: "index past the end is an error at load",
            doenetML: `<p>${ref}[${n + 1}]</p>`,
            codes: null,
            someCode: "error",
        });
    }

    // numItems (LISTS-2.3): the collection's own, for every count
    cells.push({
        row: "numItems",
        doenetML: `<p name="numItems_${id}">${ref}.numItems</p>`,
        name: `numItems_${id}`,
        text: () => String(n),
        codes: [],
    });

    // flattening in a `<list>` (LISTS-1.8, LISTS-2.5): its items, each one entry
    cells.push({
        row: "flattened in a <list>",
        doenetML: `<p name="flatN2_${id}"><list name="flat2_${id}">${ref} ${ref}</list>$flat2_${id}.numItems</p>`,
        name: `flatN2_${id}`,
        text: (items) => join([...items, ...items]) + String(2 * n),
        codes: [],
    });

    // spreading into a function (LISTS-1.7): its items are the arguments,
    // as written out; `<evaluate input>` agrees. A boolean isn't a value a
    // function takes (VALUES-1.4, `w0203`); a text is read as a math
    // (REFERENCES-2.2, `isMathLike`).
    if (n >= 2) {
        const f = `$f${n}`;
        const written = Array.from(
            { length: n },
            (_, i) => `${ref}[${i + 1}]`,
        ).join(", ");
        if (isMathLike(type)) {
            cells.push({
                row: "spread into $$f(...)",
                doenetML: `<p name="spread_${id}">$${f}(${ref})</p><p name="spreadW_${id}">$${f}(${written})</p>`,
                name: `spread_${id}`,
                sameAs: `spreadW_${id}`,
                text: () => null,
                codes: [],
            });
            cells.push({
                row: "spread into <evaluate input>",
                doenetML: `<p name="eval_${id}"><evaluate function="${f}" input="${ref}"/></p><p name="evalW_${id}">$${f}(${written})</p>`,
                name: `eval_${id}`,
                sameAs: `evalW_${id}`,
                text: () => null,
                codes: [],
            });
        } else {
            cells.push({
                row: "spread into $$f(...)",
                doenetML: `<p name="spread_${id}">$${f}(${ref})</p>`,
                codes: ["doenet-w0203"],
            });
            cells.push({
                row: "spread into <evaluate input>",
                doenetML: `<p name="eval_${id}"><evaluate function="${f}" input="${ref}"/></p>`,
                codes: ["doenet-w0203"],
            });
        }
    }

    // `<sort>` and `<shuffle>` of it (LISTS-2.5): flattened into its items
    {
        const sorted = (items: string[]) => sortedItems(type, items);
        cells.push({
            row: "<sort>",
            doenetML: `<p name="sort_${id}"><sort>${ref}</sort></p>`,
            name: `sort_${id}`,
            // a sort of intervals has nothing to compare: `e0080` (LISTS-2.5)
            text: (items) =>
                sorted(items) === null ? "" : join(sorted(items)!),
            codes: sortedItems(type, []) === null ? ["doenet-e0080"] : [],
        });
        cells.push({
            row: "<shuffle>",
            doenetML: `<p name="shuf_${id}"><shuffle name="sh_${id}">${ref}</shuffle></p><p name="shufN_${id}">$sh_${id}.numItems</p>`,
            name: `shufN_${id}`,
            text: () => String(n),
            codes: [],
        });
    }

    // a property after it is its own (LISTS-2.3): an item's names nothing,
    // with `w0200` suggesting an index, for every count (LISTS-1.3). The
    // DoenetML proves it, so it is to be an error at load (DIAGNOSTICS-2.7).
    cells.push({
        row: "an item's property after it",
        doenetML: `<p name="prop_${id}">${ref}.${source.property}</p>`,
        name: `prop_${id}`,
        text: () => BLANK,
        codes: ["doenet-w0200"],
        provenNothing: true,
    });
    if (n >= 1) {
        cells.push({
            row: "an item's property after an index",
            doenetML: `<p name="iprop_${id}">${ref}[1].${source.property}</p>`,
            name: `iprop_${id}`,
            text: (items) =>
                source.property === "x"
                    ? items[0].slice(1).split(",")[0]
                    : items[0],
            codes: [],
        });
    }
    if (!isProperty) {
        // its settings are its own (LISTS-2.3)
        cells.push({
            row: "its own setting (hide)",
            doenetML: `<p name="own_${id}">${ref}.hide</p>`,
            name: `own_${id}`,
            text: () => "false",
            codes: [],
        });
    }
    if (source.name && n >= 1) {
        // a name after it names nothing, suggesting an index (LISTS-2.3)
        cells.push({
            row: "a name after it",
            doenetML: `<p name="name_${id}">${ref}.${source.name}</p>`,
            name: `name_${id}`,
            text: () => BLANK,
            codes: ["doenet-w0200"],
            provenNothing: true,
        });
        cells.push({
            row: "a name after an index",
            doenetML: `<p name="iname_${id}">${ref}[1].${source.name}</p>`,
            name: `iname_${id}`,
            text: (items) => items[0],
            codes: [],
        });
    }

    // extend and copy (REFERENCES-1.9, COPIES-1.1): the same items. A `<list>` made from it
    // holds its items (REFERENCES-2.2, "a list made from a collection whose items all
    // match its entry type")
    cells.push({
        row: "extend",
        doenetML: `<p name="ext_${id}"><${tag} name="e_${id}" extend="${ref}"/></p><p name="extN_${id}">$e_${id}.numItems</p>`,
        name: `ext_${id}`,
        text: (items) => join(items),
        codes: [],
    });
    cells.push({
        row: "extend: numItems",
        doenetML: `<p name="extN2_${id}"><${tag} name="e2_${id}" extend="${ref}" hide/>$e2_${id}.numItems</p>`,
        name: `extN2_${id}`,
        text: () => String(n),
        codes: [],
    });
    cells.push({
        row: "copy: numItems",
        doenetML: `<p name="copyN_${id}"><${tag} name="c_${id}" copy="${ref}" hide/>$c_${id}.numItems</p>`,
        name: `copyN_${id}`,
        text: () => String(n),
        codes: [],
    });
    if (tag !== "list") {
        cells.push({
            row: "<list extend>",
            doenetML: `<p name="lext_${id}"><list name="le_${id}" extend="${ref}"/></p>`,
            name: `lext_${id}`,
            text: (items) => join(items),
            codes: [],
        });
    }

    // brackets (LISTS-2.9): its items written there
    if (isMathLike(type)) {
        cells.push({
            row: "brackets ($s)",
            doenetML: `<math name="tuple_${id}">(${ref})</math>`,
            name: `tuple_${id}`,
            text: (items) =>
                items.length === 0
                    ? "＿"
                    : items.length === 1
                      ? items[0]
                      : `(${join(items)})`,
            // an empty list in brackets is a blank, with an info (LISTS-2.9)
            codes: n === 0 ? ["doenet-i0064"] : [],
        });
        cells.push({
            row: "brackets {$s, 7}",
            doenetML: `<math name="set_${id}">{${ref}, 7}</math>`,
            name: `set_${id}`,
            text: (items) => `{${join([...items, "7"])}}`,
            codes: [],
        });
    } else {
        // a boolean in a math is a type mismatch (VALUES-1.4)
        cells.push({
            row: "brackets ($s)",
            doenetML: `<math name="tuple_${id}">(${ref})</math>`,
            // decided from the tag, for every count (#2509 PR F decisions)
            codes: ["doenet-w0203"],
        });
    }

    // a list in a math outside brackets is a type mismatch, for every count
    // (LISTS-1.7, VALUES-1.4; done by PR F of #2509, `listsInMathAtLoad.ts`)
    cells.push({
        row: "in a math outside brackets ($s + 1)",
        doenetML: `<math name="op_${id}">${ref} + 1</math>`,
        name: `op_${id}`,
        text: () => "＿ + 1",
        codes: ["doenet-w0203"],
    });
    cells.push({
        row: "bare in a math (<math>$s</math>)",
        doenetML: `<math name="bare_${id}">${ref}</math>`,
        name: `bare_${id}`,
        text: () => "＿",
        codes: ["doenet-w0203"],
    });

    // the load-time count (REFERENCES-2.2): a scalar tag of several is
    // `e0064`. With one item or none, REFERENCES-2.2 decides it by the tag
    // (`scalarOfFew`); for a list of one or none the principles don't say.
    if (n >= 2 || source.scalarOfFew === "e0064") {
        cells.push({
            row: "a scalar tag of it (e0064)",
            doenetML: `<p name="scalar_${id}"><${scalarTag(type)} extend="${ref}"/></p>`,
            codes: ["doenet-e0064"],
        });
    } else if (n === 1 && source.scalarOfFew === "item") {
        // a `<sort>` or `<shuffle>` holding one component stands for it
        cells.push({
            row: "a scalar tag of it (one item)",
            doenetML: `<${scalarTag(type)} name="scalar_${id}" extend="${ref}"/>`,
            name: `scalar_${id}`,
            text: (items) => items[0],
            codes: [],
        });
    }

    // its type takes part in a `<list>`'s type check (LISTS-1.8, LISTS-2.5), also
    // when it is empty: every list has a type, an empty `<list>` with no
    // `type` a list of maths (user decision on #2713 item 5). An empty
    // composite that isn't a list (`<collect>`, `<sort>`, `<shuffle>`,
    // `<repeat>`) isn't decided, so it isn't checked.
    if (
        n >= 1 ||
        source.tag === "list" ||
        source.tag.endsWith("List") ||
        source.tag === "sequence"
    ) {
        const other =
            type === "text" ? "<boolean>true</boolean>" : "<text>hi</text>";
        cells.push({
            row: "beside another type in a <list> (e0076)",
            doenetML: `<p><list>${ref} ${other}</list></p>`,
            codes: ["doenet-e0076"],
        });
    }

    // a group made from it is `e0065` (REFERENCES-2.2)
    cells.push({
        row: "<group extend>",
        doenetML: `<p name="grp_${id}"><group extend="${ref}"/></p>`,
        codes: ["doenet-e0065"],
    });
    cells.push({
        row: "<group copy>",
        doenetML: `<p name="grpc_${id}"><group copy="${ref}"/></p>`,
        codes: ["doenet-e0065"],
    });

    return cells;
}

/** The rows for an index into a collection, `$s[2]`: one thing (LISTS-1.3). */
function itemCells({
    source,
    ref,
    id,
}: {
    source: Source;
    ref: string;
    id: string;
}): Cell[] {
    const type = source.type;
    const cells: Cell[] = [];
    const item = (items: string[]) => items[1];
    const isTuple = type === "point" || type === "vector";

    // an index after it reaches an entry of its value; a scalar has none
    // (D-index table, NAMES-1.3: `w0100`, "this value has no entries"),
    // which the DoenetML proves, so it is to be an error (DIAGNOSTICS-2.7).
    // Whether an interval's value has entries isn't decided (NAMES-1.3 names
    // tuples, vectors, matrices and lists), so it isn't checked.
    if (type !== "interval") {
        cells.push({
            row: "an index",
            doenetML: `<p name="iindex_${id}">${ref}[1]</p>`,
            name: `iindex_${id}`,
            text: (items) =>
                isTuple ? item(items).slice(1).split(",")[0] : BLANK,
            codes: isTuple ? [] : ["doenet-w0100"],
            provenNothing: !isTuple,
        });
    }
    // numItems is not its own: it is one thing (LISTS-1.3)
    cells.push({
        row: "numItems",
        doenetML: `<p name="inumItems_${id}">${ref}.numItems</p>`,
        name: `inumItems_${id}`,
        text: () => BLANK,
        codes: ["doenet-w0104"],
        provenNothing: true,
    });
    // one entry in a `<list>` (LISTS-1.7)
    cells.push({
        row: "flattened in a <list>",
        doenetML: `<p name="iflat_${id}"><list name="ifl_${id}">${ref} ${ref}</list>$ifl_${id}.numItems</p>`,
        name: `iflat_${id}`,
        text: (items) => `${item(items)}, ${item(items)}2`,
        codes: [],
    });
    // one argument (LISTS-1.7: "an entry ... a math ... are each one
    // argument"), so `f1` of one variable gives a value
    if (isMathLike(type)) {
        if (isTuple) {
            // a tuple is one math, so one argument, also as `<evaluate input>`
            // (LISTS-1.7): `f2` of it is missing its second argument
            cells.push({
                row: "spread into $$f(...)",
                doenetML: `<p name="ispread_${id}">$$f1(${ref})</p><p name="ispreadW_${id}"><evaluate function="$f1" input="${ref}"/></p>`,
                name: `ispread_${id}`,
                sameAs: `ispreadW_${id}`,
                text: () => null,
                notBlank: true,
                codes: [],
            });
            cells.push({
                row: "one argument of two",
                doenetML: `<p name="iarg2_${id}">$$f2(${ref})</p>`,
                name: `iarg2_${id}`,
                text: () => "＿",
                // a wrong argument count is a warning (LISTS-1.7, #2794)
                codes: ["doenet-w0249"],
            });
            cells.push({
                row: "one argument of two, <evaluate input>",
                doenetML: `<p name="iarg2W_${id}"><evaluate function="$f2" input="${ref}"/></p>`,
                name: `iarg2W_${id}`,
                text: () => "＿",
                // a wrong argument count is a warning (LISTS-1.7, #2794)
                codes: ["doenet-w0249"],
            });
        } else {
            cells.push({
                row: "spread into $$f(...)",
                doenetML: `<p name="ispread_${id}">$$f1(${ref})</p><p name="ispreadW_${id}"><evaluate function="$f1" input="${ref}"/></p>`,
                name: `ispread_${id}`,
                sameAs: `ispreadW_${id}`,
                text: () => null,
                codes: [],
            });
        }
        // one value in brackets (LISTS-2.9: brackets around one value group it)
        cells.push({
            row: "brackets",
            doenetML: `<math name="ibr_${id}">(${ref})</math>`,
            name: `ibr_${id}`,
            text: (items) => item(items),
            codes: [],
        });
        // an entry is one thing, so an operator on it is fine (LISTS-1.7).
        // An interval is an object (LISTS-2.5), and what `+ 1` does to one isn't
        // decided, so it isn't checked.
        if (type !== "interval") {
            cells.push({
                row: "in a math outside brackets",
                doenetML: `<math name="iop_${id}">${ref} + 1</math>`,
                name: `iop_${id}`,
                text: (items) => `${item(items)} + 1`,
                codes: [],
            });
        }
    }
    // a tag of its type is the item again (REFERENCES-1.9)
    cells.push({
        row: "a scalar tag of it",
        doenetML: `<p name="iscalar_${id}"><${scalarTag(type)} extend="${ref}"/></p>`,
        name: `iscalar_${id}`,
        text: (items) => item(items),
        codes: [],
    });
    // a group from one component that isn't a composite is `e0065` (REFERENCES-2.2: "`$ml[1]` gives one component"); from an iteration or a pick
    // it is allowed (REFERENCES-2.2 "Unchanged")
    cells.push({
        row: "<group extend>",
        doenetML: `<p name="igrp_${id}"><group extend="${ref}"/></p>`,
        codes: source.itemIsWrapper ? [] : ["doenet-e0065"],
    });
    return cells;
}

/** The functions the spreading cells call, one per number of arguments. */
const FUNCTIONS = `<function name="f1" variables="a">2a</function>
<function name="f2" variables="a b">a + 10b</function>
<function name="f3" variables="a b c">a + 10b + 100c</function>`;

type Column = {
    label: string;
    /** The source itself, a reference to it, or an index into it. */
    kind: "source" | "reference" | "index";
    n: number;
    cells: Cell[];
};

/**
 * The gap a cell shows: where today's behavior disagrees with the principles,
 * so the cell is `it.fails`. Found by running the matrix; the PR description
 * lists them under "Gaps found".
 */
function gapOf(source: Source, column: Column, cell: Cell): string | null {
    const row = cell.row;
    // DIAGNOSTICS-2.7: a literal index past an end fixed by the DoenetML is an
    // error at load. Today it is missing with no error, for every source
    // (#2674, PR 66 of #2509).
    if (
        column.kind !== "index" &&
        row === "index past the end is an error at load"
    ) {
        return "DIAGNOSTICS-2.7: past the end is not an error";
    }
    return null;
}

/**
 * The principles each row checks, its test's tags. Rows whose comments name
 * only decisions (brackets, LISTS-2.9; a group made from it, REFERENCES-2.2; an index
 * after an item, NAMES-1.3; the type check beside another type, LISTS-2.5) are left
 * untagged. The rows of a collection and of an index into one (`itemCells`)
 * share some names, so they are kept apart.
 */
const ROW_PRINCIPLES: Record<
    "collection" | "item",
    Record<string, [PrincipleId, ...PrincipleId[]]>
> = {
    collection: {
        index: ["LISTS-2.3", "NAMES-1.3"],
        "index past the end": ["VALUES-1.2"],
        "index past the end is an error at load": ["DIAGNOSTICS-1.1"],
        numItems: ["LISTS-2.3"],
        "flattened in a <list>": ["LISTS-1.3"],
        "spread into $$f(...)": ["LISTS-1.3"],
        "spread into <evaluate input>": ["LISTS-1.3"],
        "<sort>": ["LISTS-2.5"],
        "<shuffle>": ["LISTS-2.5"],
        "an item's property after it": ["LISTS-2.3"],
        "an item's property after an index": ["LISTS-2.3"],
        "its own setting (hide)": ["LISTS-2.3"],
        "a name after it": ["LISTS-2.3"],
        "a name after an index": ["LISTS-2.3"],
        extend: ["REFERENCES-1.9"],
        "extend: numItems": ["REFERENCES-1.9"],
        "<list extend>": ["REFERENCES-1.9"],
        "copy: numItems": ["COPIES-1.1"],
        "a scalar tag of it (e0064)": ["REFERENCES-2.2"],
        "a scalar tag of it (one item)": ["REFERENCES-2.2"],
    },
    item: {
        numItems: ["LISTS-1.3"],
        "flattened in a <list>": ["LISTS-1.3"],
        "spread into $$f(...)": ["LISTS-1.3"],
        "one argument of two": ["LISTS-1.3"],
        "one argument of two, <evaluate input>": ["LISTS-1.3"],
        "a scalar tag of it": ["REFERENCES-1.9"],
    },
};

/** A cell's tags: the principles of its row. */
function tagsOf(column: Column, cell: Cell): string[] {
    const ids =
        ROW_PRINCIPLES[column.kind === "index" ? "item" : "collection"][
            cell.row
        ];
    return ids ? principle(...ids) : [];
}

/** The document of a source: its definitions, then one line per cell. */
function buildDocument(source: Source) {
    const lines: string[] = ["", FUNCTIONS];
    const columns: Column[] = [];
    const cellLines: Map<Cell, number> = new Map();

    for (const n of source.counts) {
        lines.push(source.define(n));
    }
    // a random order is read from how the source shows its items
    if (source.items === null) {
        for (const n of source.counts) {
            lines.push(`<p name="shown${n}">${source.ref(n)}</p>`);
        }
    }
    // a reference to it: the same component under another name (REFERENCES-1.9)
    for (const n of source.counts) {
        lines.push(`<${source.tag} name="r${n}" extend="${source.ref(n)}"/>`);
    }
    const definitionLineCount = lines.join("\n").split("\n").length;

    for (const n of source.counts) {
        columns.push({
            label: source.label,
            kind: "source",
            n,
            cells: collectionCells({
                source,
                ref: source.ref(n),
                n,
                id: `s${n}`,
                tag: source.tag,
                isProperty: !!source.isProperty,
            }),
        });
        columns.push({
            label: `a reference to ${source.label}`,
            kind: "reference",
            n,
            cells: collectionCells({
                source,
                ref: `$r${n}`,
                n,
                id: `r${n}`,
                tag: source.tag,
                isProperty: false,
            }),
        });
    }
    const nItem = Math.max(...source.counts);
    if (nItem >= 2) {
        columns.push({
            label: `an index into ${source.label}`,
            kind: "index",
            n: nItem,
            cells: itemCells({
                source,
                ref: `${source.ref(nItem)}[2]`,
                id: `i${nItem}`,
            }),
        });
    }

    let line = lines.join("\n").split("\n").length;
    for (const column of columns) {
        for (const cell of column.cells) {
            line++;
            lines.push(cell.doenetML);
            cellLines.set(cell, line);
        }
    }
    return {
        doenetML: lines.join("\n") + "\n",
        columns,
        cellLines,
        definitionLineCount,
    };
}

for (const source of SOURCES) {
    // `internal`: the cells' texts are read through `core.core.components`
    // (reading every state variable doubled the run time).
    describe(
        `collections conformance: ${source.label} @group3`,
        {
            tags: ["internal"],
        },
        () => {
            const { doenetML, columns, cellLines, definitionLineCount } =
                buildDocument(source);

            const texts: Record<string, string> = {};
            let codesByLine: Map<number, { code: string; level: string }[]> =
                new Map();
            let afterLoadLines: Set<number> = new Set();
            let itemsByCount: Map<number, string[]> = new Map();

            beforeAll(async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                // Only the `text` of each named component is read (reading every
                // state variable doubled the run time, with the same results).
                const components = core.core!.components as Record<number, any>;
                const textOf = async (name: string) => {
                    try {
                        const idx = await resolvePathToNodeIdx(name);
                        return await components[idx]?.state.text?.value;
                    } catch {
                        return undefined;
                    }
                };
                for (const column of columns) {
                    for (const cell of column.cells) {
                        for (const name of [cell.name, cell.sameAs]) {
                            if (name) {
                                texts[name] = await textOf(name);
                            }
                        }
                    }
                }
                for (const n of source.counts) {
                    if (source.items) {
                        itemsByCount.set(n, source.items(n));
                    } else {
                        // a random order: the items as the source shows them
                        // (numbers only, so the commas separate items)
                        const shown = (await textOf(`shown${n}`)) ?? "";
                        itemsByCount.set(
                            n,
                            shown === "" ? [] : shown.split(", "),
                        );
                    }
                }
                // An error after load (DIAGNOSTICS-1.1) is a finding of its cell, not a
                // failure of whichever test runs first. Taken after the reads
                // above, since reading a state variable can report one.
                for (const error of takeErrorsReportedAfterLoad(core)) {
                    afterLoadLines.add(error.position?.start?.line ?? -1);
                }
                for (const record of core.core!.diagnostics) {
                    const line = record.position?.start?.line ?? -1;
                    const list = codesByLine.get(line) ?? [];
                    list.push({ code: record.code ?? "", level: record.type });
                    codesByLine.set(line, list);
                }
                // one document of about 170 cells: several seconds alone, longer
                // beside a full suite, past the default hook timeout
            }, 180000);

            // but each typed list tag's deprecation (`doenet-w0267`)
            it("the definitions give no diagnostics", () => {
                const found: string[] = [];
                for (const [line, records] of codesByLine) {
                    if (line <= definitionLineCount) {
                        found.push(...records.map((r) => `${line}: ${r.code}`));
                    }
                }
                const expected = doenetML
                    .split("\n")
                    .slice(0, definitionLineCount)
                    .flatMap((text, i) =>
                        typedListTagDeprecations(text).map(
                            (code) => `${i + 1}: ${code}`,
                        ),
                    );
                expect(found.sort()).eqls(expected.sort());
            });

            if (source.items === null) {
                for (const n of source.counts) {
                    it(`shows its ${n} items in some order`, () => {
                        // `n` of the maths, each once
                        const items = itemsByCount.get(n)!;
                        expect(items.length).eq(n);
                        expect(new Set(items).size).eq(n);
                        for (const item of items) {
                            expect(MATHS).toContain(item);
                        }
                    });
                }
            }

            for (const column of columns) {
                for (const cell of column.cells) {
                    const title = `${column.label} ${cell.row} (${column.n})`;
                    const gap = gapOf(source, column, cell);
                    const test = gap ? it.fails : it;
                    test(
                        gap ? `${title} [gap: ${gap}]` : title,
                        {
                            tags: tagsOf(column, cell),
                        },
                        () => {
                            const line = cellLines.get(cell)!;
                            const items = itemsByCount.get(column.n)!;
                            const records = codesByLine.get(line) ?? [];
                            if (cell.someCode === "error") {
                                expect
                                    .soft(
                                        records.some(
                                            (r) => r.level === "error",
                                        ),
                                        `an error on line ${line}: ${cell.doenetML}`,
                                    )
                                    .toBe(true);
                            } else if (cell.codes !== null) {
                                expect
                                    .soft(
                                        records.map((r) => r.code).sort(),
                                        cell.doenetML,
                                    )
                                    .eqls(
                                        [
                                            ...cell.codes,
                                            ...typedListTagDeprecations(
                                                cell.doenetML,
                                            ),
                                        ].sort(),
                                    );
                            }
                            expect
                                .soft(
                                    afterLoadLines.has(line),
                                    "an error after load (DIAGNOSTICS-1.1)",
                                )
                                .toBe(false);
                            if (cell.name && cell.text) {
                                const expected = cell.text(items);
                                if (expected !== null) {
                                    expect
                                        .soft(texts[cell.name], cell.doenetML)
                                        .eq(expected);
                                }
                            }
                            if (cell.notBlank) {
                                expect
                                    .soft(texts[cell.name!], cell.doenetML)
                                    .not.eq("");
                                expect
                                    .soft(texts[cell.name!], cell.doenetML)
                                    .not.toContain(BLANK);
                            }
                            if (cell.sameAs) {
                                expect
                                    .soft(texts[cell.name!], cell.doenetML)
                                    .not.eq("");
                                expect
                                    .soft(texts[cell.name!], cell.doenetML)
                                    .not.toContain(BLANK);
                                expect
                                    .soft(texts[cell.name!], cell.doenetML)
                                    .eq(texts[cell.sameAs]);
                            }
                        },
                    );
                    if (cell.provenNothing) {
                        // DIAGNOSTICS-2.7: a reference the DoenetML proves names
                        // nothing is an error at load, with an error code of its
                        // own (#2674). Today it is the warning above.
                        it.fails(
                            `${title} is an error at load [gap: DIAGNOSTICS-2.7: a reference proved to name nothing is not an error of its own code]`,
                            { tags: principle("DIAGNOSTICS-1.1") },
                            () => {
                                const records =
                                    codesByLine.get(cellLines.get(cell)!) ?? [];
                                // an error code, not a `w` code at error level
                                expect(
                                    records.some(
                                        (r) =>
                                            r.level === "error" &&
                                            !r.code.startsWith("doenet-w"),
                                    ),
                                ).toBe(true);
                            },
                        );
                    }
                }
            }
        },
    );
}
