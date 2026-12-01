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
import { codedDiagnostic } from "./diagnostics";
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
 * `z`, in order): some coordinate up to the point's number of dimensions
 * has no attribute. Content whose number of coordinates isn't known (a
 * reference that names nothing, or a point or vector child) counts as two,
 * as a point given only `x` is a point in the plane: so
 * `<point x="3">$nothing</point>` takes its `y` from the content, and
 * `<point x="3" y="4">$nothing</point>` takes nothing from it (D49).
 */
export function contentGivesACoordinate(
    written: boolean[],
    contentDimensions = 2,
): boolean {
    const attributeDimensions = written[2] ? 3 : written[1] ? 2 : 0;
    const numDimensions = Math.max(contentDimensions, attributeDimensions);
    for (let i = 0; i < numDimensions; i++) {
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
 * otherwise `undefined`. A reference or a tag (`$Q`, `<math>…</math>`) can
 * hold a tuple, and text with brackets or commas (`(1,2)+(3,4)`) can be
 * one once it is simplified, so their number isn't known at load.
 */
export function nonTupleContentDimensions(children: any[]): number | undefined {
    if (!children.every((child) => typeof child === "string")) {
        return undefined;
    }
    const text = children.join("");
    if (text.trim() === "" || /[()[\]{},<>⟨⟩\\]/.test(text)) {
        return undefined;
    }
    return 1;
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
}: {
    componentType: string;
    reason: "coords" | "displacement" | "xs" | "coordinates";
    written?: boolean[];
}) {
    return codedDiagnostic({
        type: "warning",
        code: "doenet-w0202",
        args: {
            componentType,
            reason,
            attributes: COORDINATE_ATTRIBUTES.filter((_, i) => written[i])
                .map((name) => `\`${name}\``)
                .join(", "),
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
