/**
 * A size (`width`, `height`, any attribute made a `componentSize`) written
 * as a literal is read when the document loads, and what it can't be read
 * as written is warned of at the attribute (#1788, DIAG-1), rather than
 * misread or ignored with no word:
 * - a value that doesn't begin with a number (`width="wide"`), a unit the
 *   size doesn't read (`300 furlongs`, which was read as pixels), and a
 *   negative size are `doenet-w0218`, and the attribute is ignored, so the
 *   component has its default size (one that didn't begin with a number
 *   had no size at all);
 * - a percentage past 100% (`150%`, or `2em`) is more than the space there
 *   is: `doenet-w0220`, and it is read as 100%;
 * - `em` is read as a multiple of 100% (`2em` is 200%), not as a size
 *   relative to the font, as in CSS: `doenet-w0219`, and it is read so.
 *
 * A size written with a reference (`width="$w px"`) is not read here: it is
 * read when the document runs (`ComponentSize.js`), with no warning.
 */
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { AttributeDefinition } from "./types";
import type { UnflattenedAttribute } from "./intermediateTypes";
import { componentSizeUnitFactor, unitIsRelative } from "../componentSizeUnits";

/**
 * `unflattenedAttributes` with each size written as a literal that can't be
 * read as written left out or replaced as described above, and the
 * warnings saying so. The attributes given are not changed.
 */
export function readComponentSizesAtLoad({
    unflattenedAttributes,
    classAttributes,
}: {
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
    classAttributes: Record<string, AttributeDefinition<any>>;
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
        const read = readSize(value);
        if (read.ok && !read.pastAll && !read.em) {
            continue;
        }
        const where = {
            position: attribute.position,
            sourceDoc: attribute.sourceDoc,
        };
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
                        percent: String(Number(read.percent.toPrecision(12))),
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
 * How the size `value` (trimmed) is read, as `ComponentSize.js` reads it:
 * a number, then a unit it knows, in any case (`5 PX`).
 */
function readSize(value: string):
    | {
          ok: true;
          /** a percentage past 100% */
          pastAll: boolean;
          /** written in `em`, as a percentage */
          em: boolean;
          percent: number;
      }
    | {
          ok: false;
          reason: "no-number" | "unit" | "negative";
          unit?: string;
      } {
    const match = value.match(/^(-?[\d.]+)\s*(.*)$/);
    const size = match ? Number(match[1]) : NaN;
    if (!match || !Number.isFinite(size)) {
        return { ok: false, reason: "no-number" };
    }
    const unit = match[2].trim();
    const factor = componentSizeUnitFactor(unit);
    if (factor === undefined) {
        return { ok: false, reason: "unit", unit };
    }
    if (size < 0) {
        return { ok: false, reason: "negative" };
    }
    const percent = size * factor;
    return {
        ok: true,
        pastAll: unitIsRelative(unit) && percent > 100,
        em: unit.toLowerCase() === "em",
        percent,
    };
}
