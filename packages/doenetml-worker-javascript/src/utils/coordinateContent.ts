/**
 * Which coordinates of a `<point>` or `<vector>` its content gives (D49,
 * D67, VAL-5).
 *
 * A point's value takes each coordinate from `x`, `y` or `z` first, then
 * from `coords` or a written `xs`, then from its content
 * (`Point.unconstrainedXs`), and its number of dimensions is the most of
 * what `z` (3) or `y` (2) and what `coords`, `xs` or the content give
 * (`Point.numDimensions`). A vector takes the same order, with
 * `displacement` for `coords` (`Vector.displacement`). So the content is
 * unused when `coords`, `displacement` or `xs` is written, or when `x`, `y`
 * and `z` give every coordinate it would fill. A point or vector is missing
 * only when a coordinate it uses names nothing (`contentNamesNothing`), and
 * content the attributes override entirely is a warning at load
 * (`doenet-w0202`).
 */
import me from "math-expressions";
import { codedDiagnostic } from "./diagnostics";
import { numCoordinatesOf, withAngleBracketsWritten } from "./math";
import { suggestionArgs } from "./dast/nameCase";
import { breakEmbeddedStringByCommas } from "../components/commonsugar/breakstrings";

/** The attributes that give a point's coordinates one by one. */
export const COORDINATE_ATTRIBUTES = ["x", "y", "z"];

/**
 * Whether `children`, the content of a `<coords>` or of a point, are one
 * tuple written in parentheses (`(1, $nothing)`), as a point's sugar breaks
 * into coordinates (`Point.breakIntoXsOrCoords`). A reference that names
 * nothing among them is then in one coordinate, whose math holds the blank:
 * `coords="($nothing, 2)"` is `(＿, 2)`, as `<point>($nothing, 2)</point>`
 * is.
 */
export function holdsOneTuple(children: any[]): boolean {
    if (children.length === 0) {
        return false;
    }
    const first = children[0];
    const last = children[children.length - 1];
    if (typeof first !== "string" || typeof last !== "string") {
        return false;
    }
    const pieces = [...children];
    if (pieces.length === 1) {
        const s = first.trim();
        if (s[0] !== "(" || s[s.length - 1] !== ")") {
            return false;
        }
        pieces[0] = s.slice(1, -1);
    } else {
        const s = first.trimStart();
        const t = last.trimEnd();
        if (s[0] !== "(" || t[t.length - 1] !== ")") {
            return false;
        }
        pieces[0] = s.slice(1);
        pieces[pieces.length - 1] = t.slice(0, -1);
    }
    return breakEmbeddedStringByCommas({ childrenList: pieces }).success;
}

/**
 * Whether content of `contentDimensions` coordinates gives a coordinate of
 * a point whose coordinate attributes written are `written` (`x`, `y`,
 * `z`, in order): some coordinate the content has has no attribute. A
 * coordinate past those of the content isn't from it, but is 0
 * (`<point x="3" z="7">5</point>` is `(3, 0, 7)`, its content overridden
 * entirely). Content whose number of coordinates isn't known (a reference
 * that names nothing, or a point or vector child) counts as two, as a point
 * given only `x` is a point in the plane: so `<point x="3">$nothing</point>`
 * takes its `y` from the content, and `<point x="3" y="4">$nothing</point>`
 * takes nothing from it (D49).
 */
export function contentGivesACoordinate(
    written: boolean[],
    contentDimensions = 2,
): boolean {
    for (let i = 0; i < contentDimensions; i++) {
        if (!written[i]) {
            return true;
        }
    }
    return false;
}

/**
 * How many coordinates `children`, content of a `<point>` or `<vector>`
 * that isn't one tuple, give, where the DoenetML decides it: one, for
 * content that is only text that can't be a tuple or a vector (`5`, `2x`);
 * as many as it has, for text that is one vector in angle brackets
 * (`⟨5,6⟩` or `\langle 5,6\rangle`, which math-expressions reads as a
 * vector, #2737, #2778); otherwise
 * `undefined`. A reference or a tag (`$Q`, `<math>…</math>`) can hold a
 * tuple, and other text with brackets or commas (`(1,2)+(3,4)`) can be one
 * once it is simplified, so their number isn't known at load: it is decided
 * as the value is (`Point.numDimensions`, `Vector.numDimDisplacement`).
 */
export function nonTupleContentDimensions(children: any[]): number | undefined {
    if (!children.every((child) => typeof child === "string")) {
        return undefined;
    }
    const text = withAngleBracketsWritten(children.join("")).trim();
    if (text === "") {
        return undefined;
    }
    const inAngleBrackets = innerOfOneBracketGroup(text, "⟨", "⟩");
    if (inAngleBrackets !== undefined) {
        const result = breakEmbeddedStringByCommas({
            childrenList: [inAngleBrackets],
        });
        return result.success ? result.pieces.length : undefined;
    }
    if (/[()[\]{},<>⟨⟩\\]/.test(text)) {
        return undefined;
    }
    return 1;
}

/**
 * What `text` holds between `open` and `close`, when the whole of it is one
 * group in those brackets: `⟨5,6⟩`, but not `⟨1,2⟩+⟨3,4⟩`. Any closer
 * closes any opener, as in VAL-12 (D53 item 2).
 */
function innerOfOneBracketGroup(
    text: string,
    open: string,
    close: string,
): string | undefined {
    if (text[0] !== open || text[text.length - 1] !== close) {
        return undefined;
    }
    let depth = 0;
    for (let i = 0; i < text.length; i++) {
        if ("([{⟨".includes(text[i])) {
            depth++;
        } else if (")]}⟩".includes(text[i])) {
            depth--;
            if (depth === 0 && i < text.length - 1) {
                return undefined;
            }
        }
    }
    return depth === 0 ? text.slice(1, -1) : undefined;
}

/**
 * The attributes a `<point>`'s or `<vector>`'s sugar adds beside its
 * content: with `attributeName`, where the content is (`displacement` or
 * `xs`), so a message can name it as written (DIAG-3, a vector's
 * `doenet-w0008`); and whether how many coordinates it gives is decided
 * only by its value (`<point x="3">$ml[$i]</point>`), so whether `x`, `y`
 * and `z` override it entirely is decided as the value changes (D49
 * decision 3), with `doenet-w0202` (`contentDiagnosticsFromValue`). A
 * point adds only what it needs, so that a point in a `<repeat>` can still
 * be a list of points (`utils/dast/repeatLists.ts`).
 */
export function contentAttributes({
    attributeName,
    contentDimensions,
    coordinatesWritten,
}: {
    attributeName?: string;
    contentDimensions: number | undefined;
    coordinatesWritten: boolean[];
}) {
    const attributes: Record<string, any> = {};
    if (attributeName) {
        attributes._contentIn = {
            type: "primitive",
            name: "_contentIn",
            primitive: { type: "string", value: attributeName },
        };
    }
    if (contentDimensions === undefined && coordinatesWritten.some(Boolean)) {
        attributes._contentSizeFromValue = {
            type: "primitive",
            name: "_contentSizeFromValue",
            primitive: { type: "boolean", value: true },
        };
    }
    return attributes;
}

/**
 * The diagnostics of the content of a `<point>` or `<vector>` that are
 * decided as its value is (D49 decision 3, DIAG-2), from `value`, the math
 * the content gives now, `written`, whether `x`, `y` and `z` are written,
 * and `level`, `info` when the content can change and `warning` when the
 * DoenetML decides it:
 * - an array (`[5, 6]`), a set (`{5, 6}`) or an interval (`(5, 6]`),
 *   which isn't coordinates (D82: `( )` make a tuple and `⟨ ⟩` a vector):
 *   its coordinate is blank, with `doenet-i0053` (`notCoordinatesKind`);
 * - with `sizeFromValue`, content of as few coordinates as `x`, `y` and
 *   `z` override entirely (`<point x="3">$ml[$i]</point>` while the entry
 *   is `5`): `doenet-w0202`, as it is at load for `<point x="3">5</point>`.
 *   Content that names nothing has no coordinates to override: the point is
 *   missing (D49 decision 1).
 */
export function contentDiagnosticsFromValue({
    componentType,
    value,
    written,
    sizeFromValue,
    namesNothing,
    isCopy = false,
    entryOfList = false,
    attribute,
    level,
}: {
    componentType: string;
    value: any;
    written: boolean[];
    sizeFromValue: boolean;
    namesNothing: boolean;
    /** a copy, whose source reports what it shows */
    isCopy?: boolean;
    /**
     * an entry written in a list (`[3,4]` in `endpoints="[3,4] (1,2)"`),
     * not a tag of its own: the message names the list (DIAG-3)
     */
    entryOfList?: boolean;
    /**
     * the attribute of another component that the author wrote it as
     * (`endpoint="[3,4]"` of a `<ray>`), not a tag of its own: the message
     * names the attribute (DIAG-3)
     */
    attribute?: string;
    level: "warning" | "info";
}) {
    if (!value || namesNothing || isCopy) {
        return [];
    }
    const kind = notCoordinatesKind(value);
    if (kind) {
        return [
            codedDiagnostic({
                type: level,
                code: "doenet-i0053",
                args: {
                    componentType,
                    valueCheck: entryOfList
                        ? "arrayInList"
                        : attribute
                          ? "arrayInAttribute"
                          : "arrayInContent",
                    kind,
                    value: value.toString(),
                    ...suggestionArgs(tupleSuggestedFor(value)),
                    source: (!entryOfList && attribute) || "",
                    sourceType: "math",
                },
            }),
        ];
    }
    if (!sizeFromValue) {
        return [];
    }
    if (contentGivesACoordinate(written, numCoordinatesOf(value))) {
        return [];
    }
    return [
        contentUnusedDiagnostic({
            componentType,
            reason: "coordinates",
            written,
            type: level,
        }),
    ];
}

/**
 * What `value`, what a point's or vector's content or `coords` gives, is
 * when it isn't coordinates (D82: `[ ]` make an array, `{ }` a set, `( ]`
 * or `[ )` an interval, while `( )` make a tuple and `⟨ ⟩` a vector):
 * `array`, `set` or `interval`, or `undefined` for anything else. The
 * coordinate it gives is blank (`＿`), with `doenet-i0053`
 * (`contentDiagnosticsFromValue`, #2737, #2778).
 */
export function notCoordinatesKind(
    value: any,
): "array" | "set" | "interval" | undefined {
    const tree = value?.tree;
    if (!Array.isArray(tree)) {
        return undefined;
    }
    if (tree[0] === "array" || tree[0] === "set") {
        return tree[0];
    }
    if (tree[0] === "interval") {
        return "interval";
    }
    return undefined;
}

/**
 * Whether a vector's or ray's dependencies `dependencyValues` (its
 * `shadowSource` and `unlinkedCopySource`, each asked for `numDimensions`)
 * say it is a copy, linked or not, of one whose pieces already disagree in
 * dimension: the source reports that (`doenet-w0008`, `doenet-w0006`), so
 * the copy doesn't again at its own place (DIAG-4, #2778). A copy whose own
 * written attributes disagree, its source agreeing, reports it.
 */
export function copyOfMismatch(dependencyValues: any): boolean {
    const source =
        dependencyValues.shadowSource ?? dependencyValues.unlinkedCopySource;
    return Boolean(source) && !(source.stateValues?.numDimensions > 0);
}

/** Whether `value` isn't coordinates (`notCoordinatesKind`). */
export function isNotCoordinates(value: any): boolean {
    return notCoordinatesKind(value) !== undefined;
}

/**
 * The tuple of the entries of `value`, an array or a set, or of the
 * endpoints of an interval, that a message suggests writing instead:
 * `(5, 6)` for `[5, 6]`, `{5, 6}` or `(5, 6]`; `undefined` when there are
 * no entries (an empty set, `{}`), as `()` isn't coordinates either.
 */
function tupleSuggestedFor(value: any): string | undefined {
    const tree = value.tree;
    const entries =
        tree[0] === "interval" && Array.isArray(tree[1])
            ? tree[1].slice(1)
            : tree.slice(1);
    if (entries.length === 0) {
        return undefined;
    }
    return me.fromAst(["tuple", ...entries]).toString();
}

/**
 * Whether `children`, the content of a `<point>` or `<vector>`, holds
 * something besides errors and blank strings. Content that is only an error
 * (a tag left unclosed, `<point coords="(4,5)"` before `</graph>`) already
 * reports that error, so a written `coords` or `displacement` gives no
 * `doenet-w0202` for it.
 */
export function contentHoldsMoreThanErrors(children: any[]): boolean {
    return children.some((child) =>
        typeof child === "string"
            ? child.trim() !== ""
            : child?.componentType !== "_error",
    );
}

/**
 * The warning that the content of a `<point>` or `<vector>` isn't used,
 * since its attributes give its whole value (D49, D67): `reason` `coords`,
 * `displacement` or `xs`, the attribute that does, or `coordinates`, for
 * `x`, `y` and `z` giving every coordinate the content would.
 */
export function contentUnusedDiagnostic({
    componentType,
    reason,
    written = [],
    type = "warning",
}: {
    componentType: string;
    reason: "coords" | "displacement" | "xs" | "coordinates";
    written?: boolean[];
    /** `info` when a value that can change decides it (DIAG-2) */
    type?: "warning" | "info";
}) {
    // `x`; `x` and `z`; `x`, `y` and `z`
    const names = COORDINATE_ATTRIBUTES.filter((_, i) => written[i]).map(
        (name) => `\`${name}\``,
    );
    return codedDiagnostic({
        type,
        code: "doenet-w0202",
        args: {
            componentType,
            reason,
            attributes:
                names.length > 1
                    ? `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`
                    : names.join(""),
            attributesCount: names.length,
        },
    });
}

/**
 * The attribute a `<point>` or `<vector>` sugar puts content its attributes
 * override entirely into (`_unusedContent`), so that it is still made, and
 * its references still report what they report, but is not read.
 */
export function unusedContentAttribute({
    children,
    nComponents,
    stateIdInfo,
}: {
    children: any[];
    nComponents: number;
    stateIdInfo?: { prefix: string; num: number };
}) {
    const attribute = {
        type: "component",
        name: "_unusedContent",
        component: {
            type: "serialized",
            componentType: "coords",
            componentIdx: nComponents++,
            stateId: stateIdInfo
                ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                : undefined,
            children,
            state: {},
            attributes: {},
            doenetAttributes: {},
        },
    };
    return { attribute, nComponents };
}
