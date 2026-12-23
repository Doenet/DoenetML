import { codedDastError } from "../../coded-dast-error";
import { DastElement, DastError } from "../../types";
import {
    groupTextAndReferencesIntoListEntries,
    listBracketsUnmatchedError,
} from "./utils/lists";

/**
 * There is a special type of sugar for select where, instead of specifying `<option>`s,
 * you can write the options as a list, separated by commas or spaces by the
 * one rule for lists (`groupTextAndReferencesIntoListEntries`).
 *
 * For example `<select>a $b $$f(x) (c - $d) e$g</select>` becomes:
 * ```xml
 * <select>
 *   <option><math>a</math></option>
 *   <option><math>$b</math></option>
 *   <option><math>$$f(x)</math></option>
 *   <option><math>(c - $d)</math></option>
 *   <option><math>e$g</math></option>
 * </select>
 * ```
 *
 * Written `<select>x + 1, $b, (c - $d)</select>`, it has three options.
 *
 * The rule is if the children of the select are all text or reference (macro or function) nodes,
 * then break the children into the entries of a list,
 * and then wrap each group in
 * - an option node and
 * - a node whose componentType is determined by the select's `type` tag, defaulting to `"math"`.
 *   (Currently supported types are `"math"`, `"number"`, `"text"`, and `"boolean"`.)
 *
 * A `type` written in another case (`Text`) is applied, with a warning
 * (`doenet-w0197`, TYPES-2.5). A `type` that isn't one of those is an error at it (`doenet-e0099`, as a
 * `<list>` reports one, DIAGNOSTICS-2.8) when there is text to read, and the
 * text is read as math. A `<select>` of `<option>`s, to which this sugar does
 * not apply, ignores its `type`, so is not reported.
 */
const TYPES = ["math", "text", "number", "boolean"];

export function selectSugar(node: DastElement) {
    if (node.name !== "select") {
        // This should be unreachable
        throw Error("Select sugar can only be applied to a `<select>`");
    }

    // Determine the type from the select's `type` attribute, defaulting to `"math"`
    // if the attribute is not present or is not "math", "text", "number", or "boolean".
    let insertType = "math";
    let invalidType: string | undefined;
    let caseOf: string | undefined;
    const typeAttribute = node.attributes.type;
    if (typeAttribute) {
        const children = typeAttribute.children;
        if (children.length === 1 && children[0].type === "text") {
            insertType = children[0].value;
            const lower = insertType.toLowerCase();
            if (!TYPES.includes(insertType)) {
                if (TYPES.includes(lower)) {
                    // A type written in another case is applied, with a
                    // warning (TYPES-2.5, NAMES-1.1).
                    caseOf = insertType;
                    insertType = lower;
                } else {
                    invalidType = insertType;
                    insertType = "math";
                }
            }
        }
    }

    const groupResult = groupTextAndReferencesIntoListEntries({
        children: node.children,
        componentType: insertType,
    });

    if (groupResult.success) {
        let newChildren: DastElement[] = groupResult.newChildren.map(
            (child) => ({
                type: "element" as const,
                name: "option",
                children: [child],
                attributes: {},
                source_doc: child.source_doc,
            }),
        );
        const warnings: DastError[] = [];
        if (invalidType !== undefined && newChildren.length > 0) {
            warnings.push(
                codedDastError({
                    code: "doenet-e0099",
                    error_type: "error",
                    message: `\`type="${invalidType}"\` names no type: a \`<select>\`'s \`type\` is one of math, text, number, boolean. It is ignored, and the values are read as maths.`,
                    args: {
                        component: "select",
                        type: invalidType,
                        allowed: "math, text, number, boolean",
                        suggestion: "none",
                    },
                    position: typeAttribute?.position ?? node.position,
                    source_doc: typeAttribute?.source_doc ?? node.source_doc,
                }),
            );
        }
        if (caseOf !== undefined && newChildren.length > 0) {
            warnings.push(
                codedDastError({
                    code: "doenet-w0197",
                    error_type: "warning",
                    message: `Names are case-sensitive: write \`type="${insertType}"\`, not \`type="${caseOf}"\`, on a \`<select>\`. It is applied for now, but will be an error in a later release.`,
                    args: {
                        kind: "value",
                        attribute: "type",
                        value: caseOf,
                        suggestion: insertType,
                        componentType: "select",
                    },
                    position: typeAttribute?.position ?? node.position,
                    source_doc: typeAttribute?.source_doc ?? node.source_doc,
                }),
            );
        }
        if (groupResult.unmatchedBrackets) {
            warnings.push(
                listBracketsUnmatchedError(node, insertType === "text"),
            );
        }
        node.children = [...warnings, ...newChildren];
    }
}
