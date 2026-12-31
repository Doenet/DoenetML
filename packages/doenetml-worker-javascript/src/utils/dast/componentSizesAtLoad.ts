/**
 * A size (`width`, `height`, any attribute made a `componentSize`) written
 * as a literal is read when the document loads, and what it can't be read
 * as written is warned of at the attribute (#1788, DIAGNOSTICS-2.1), rather than
 * misread or ignored with no word:
 * - a value that doesn't begin with a number (`width="wide"`), a unit the
 *   size doesn't read (`300 furlongs`, which was read as pixels), and a
 *   negative size are `doenet-w0218`, and the attribute is ignored, so the
 *   component has its default size (one that didn't begin with a number
 *   had no size at all), or, on a tag written with `copy`, `copyWithState`
 *   or `extend`, the size of what it is made from (#2738 item 5);
 * - a percentage past 100% (`150%`, or `2em`) is more than the space there
 *   is: `doenet-w0220`, and it is read as 100%;
 * - `em` is read as a multiple of 100% (`2em` is 200%), not as a size
 *   relative to the font, as in CSS: `doenet-w0219`, and it is read so;
 * - a percentage where the tag writes, as a literal, a mode in which it is a
 *   share of nothing (`percentageReadOnlyWhen` in the attribute's
 *   definition: a `height` on an expanded `<textInput>`, a `width` on a
 *   one-line one): `doenet-w0269`, and the attribute is ignored.
 *
 * A size written with a reference (`width="$w px"`) is not read here: it is
 * read when the document runs (`ComponentSize.js`), by the same rules
 * (`readComponentSize` in `componentSizeUnits.ts`, VALUES-1.1), with no warning,
 * as the value can change.
 */
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { AttributeDefinition } from "./types";
import type { UnflattenedAttribute } from "./intermediateTypes";
import { readComponentSizeText } from "../componentSizeUnits";

/**
 * `unflattenedAttributes` with each size written as a literal that can't be
 * read as written left out or replaced as described above, and the
 * warnings saying so. The attributes given are not changed.
 */
export function readComponentSizesAtLoad({
    unflattenedAttributes,
    classAttributes,
    onCopy = false,
}: {
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
    classAttributes: Record<string, AttributeDefinition<any>>;
    /**
     * On a tag written with `copy`, `copyWithState` or `extend`: a size
     * left out is read as if not written, so it is the size of what the tag
     * is made from (REFERENCES-1.9, VALUES-1.1), which the warning says (#2738 item 5).
     */
    onCopy?: boolean;
}): {
    attributes: Record<string, UnflattenedAttribute>;
    diagnostics: DiagnosticRecord[];
} {
    const diagnostics: DiagnosticRecord[] = [];
    let attributes = unflattenedAttributes;
    for (const [attrName, attribute] of Object.entries(unflattenedAttributes)) {
        if (
            !Object.hasOwn(classAttributes, attrName) ||
            classAttributes[attrName].createComponentOfType !==
                "componentSize" ||
            !attribute.children.every((child) => typeof child === "string")
        ) {
            continue;
        }
        const value = attribute.children.join("").trim();
        if (value === "") {
            // an empty attribute is reported for itself
            continue;
        }
        const read = readComponentSizeText(value);
        const where = {
            position: attribute.position,
            sourceDoc: attribute.sourceDoc,
        };
        if (
            read.ok &&
            value.endsWith("%") &&
            percentageDoesNothing(
                classAttributes[attrName].percentageReadOnlyWhen,
                unflattenedAttributes,
            )
        ) {
            if (attributes === unflattenedAttributes) {
                attributes = { ...unflattenedAttributes };
            }
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0269",
                    args: { attribute: attrName, value },
                    ...where,
                }),
            );
            delete attributes[attrName];
            continue;
        }
        if (read.ok && !read.pastAll && !read.em) {
            continue;
        }
        if (attributes === unflattenedAttributes) {
            attributes = { ...unflattenedAttributes };
        }
        if (!read.ok) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0218",
                    args: {
                        attribute: attrName,
                        value,
                        reason: read.reason,
                        unit: read.unit ?? "",
                        fallback: onCopy ? "source" : "default",
                    },
                    ...where,
                }),
            );
            delete attributes[attrName];
            continue;
        }
        // one past 100% is told so instead
        if (read.em && !read.pastAll) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0219",
                    args: {
                        attribute: attrName,
                        value,
                        // `0.29em` is 28.999999999999996 in floating point
                        percent: String(Number(read.size.toPrecision(12))),
                    },
                    ...where,
                }),
            );
        }
        if (read.pastAll) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0220",
                    args: { attribute: attrName, value },
                    ...where,
                }),
            );
            attributes[attrName] = { ...attribute, children: ["100%"] };
        }
    }
    return { attributes, diagnostics };
}

/**
 * Whether the tag writes, as a literal, a mode in which a percentage of the
 * attribute is a share of nothing. A mode not written decides nothing: it
 * can come from a parent (`<answer expanded>`).
 */
function percentageDoesNothing(
    readOnlyWhen: { attribute: string; values: string[] } | undefined,
    unflattenedAttributes: Record<string, UnflattenedAttribute>,
): boolean {
    if (
        !readOnlyWhen ||
        !Object.hasOwn(unflattenedAttributes, readOnlyWhen.attribute)
    ) {
        return false;
    }
    const children = unflattenedAttributes[readOnlyWhen.attribute].children;
    if (!children.every((child) => typeof child === "string")) {
        return false;
    }
    // a boolean written with no value (`<textInput expanded>`) is true
    const mode = children.join("").trim().toLowerCase() || "true";
    return !readOnlyWhen.values.includes(mode);
}
