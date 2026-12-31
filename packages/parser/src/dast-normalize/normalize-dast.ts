import { Plugin, unified } from "unified";
import { ELEMENT_EXPANSIONS } from "./element-expansions";
import { pluginConvertPretextAttributes } from "./convert-pretext-attributes";
import {
    DastAttribute,
    DastElement,
    DastElementContent,
    DastNodes,
    DastRoot,
    DastRootContent,
} from "../types";
import { visitIncludingPathIndices } from "../pretty-printer/normalize/utils/visit";
import { mergeAdjacentTextInArray } from "../dast-to-xml/utils";
import { trimWhitespace } from "../lezer-to-dast/gobble-function-arguments";
import { isDastElement } from "../types-util";
import { repeatSugar } from "./component-sugar/repeat";
import { conditionalContentSugar } from "./component-sugar/conditionalContent";
import { selectSugar } from "./component-sugar/select";
import { listSugar } from "./component-sugar/list";
import { postponeRenderSugar } from "./component-sugar/postponeRender";
import { pluginEnforceValidNames } from "./enforce-valid-names";
import { pretzelSugar } from "./component-sugar/pretzel";
import { descriptionAttributeSugar } from "./component-sugar/descriptionAttribute";
import { fractionInputSugar } from "./component-sugar/fractionInput";
import {
    nodeSupportsDynamicChildren,
    addDynamicChildrenSugar,
} from "./component-sugar/dynamicChildren";
import { answerSugar } from "./component-sugar/answer";
import { fieldFunctionSugar } from "./component-sugar/field";
import { pluginApplyDeprecations } from "./deprecations";
import { pluginCorrectAttributeNameCase } from "./attribute-name-case";

/**
 * Normalize the DAST tree so that it is contained in a single `<document>` element.
 * As well, remove comments and XML-valid but not-useful-for-DoenetML nodes like XML instructions and doctypes.
 */
export function normalizeDocumentDast(
    dast: DastRoot,
    addCompatibilityNames: boolean | "referenced" = false,
) {
    let processor = unified()
        .use(pluginRemoveCommentsInstructionsAndDocStrings)
        .use(pluginChangeCdataToText)
        .use(pluginEnsureDocumentElement)
        .use(pluginConvertPretextAttributes)
        // before anything else reads an attribute by its name (NAMES-1.1)
        .use(pluginCorrectAttributeNameCase)
        .use(pluginEnforceValidNames)
        .use(pluginExpandAliasedElements)
        .use(pluginApplyDeprecations);
    if (addCompatibilityNames) {
        processor = processor.use(pluginAddCompatibilityNames, {
            onlyReferenced: addCompatibilityNames === "referenced",
        });
    }
    processor = processor.use(pluginComponentSugar);

    return processor.runSync(dast);
}

/**
 * Change all CDATA nodes to text nodes.
 */
const pluginChangeCdataToText: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        visitIncludingPathIndices(tree, (node) => {
            if (node.type === "cdata") {
                // @ts-ignore
                node.type = "text";
            }
        });
    };
};

/**
 * Remove all comment/instruction/docstring nodes from the DAST tree.
 */
const pluginRemoveCommentsInstructionsAndDocStrings: Plugin<
    [],
    DastRoot,
    DastRoot
> = () => {
    return (tree) => {
        const keep = (n: { type: string }) =>
            n.type !== "comment" &&
            n.type !== "instruction" &&
            n.type !== "doctype";

        visitIncludingPathIndices(tree, (node) => {
            if (node.type === "element" || node.type === "root") {
                node.children = node.children.filter(keep);
            }
            // What is written between a reference's index brackets, and what is
            // written as a function reference's arguments, is nobody's children,
            // so the filter above never reaches either. The parser leaves a
            // comment in both on purpose — dropping it there would make the
            // pretty-printer destructive — which makes this the place it goes.
            // Adjacent text is merged again so the whitespace either side of a
            // removed comment trims as the single run of whitespace it reads as.
            if (node.type === "function" && node.input) {
                node.input = node.input.map((argument) =>
                    argument.some((n) => !keep(n))
                        ? (trimWhitespace(
                              mergeAdjacentTextInArray(
                                  argument.filter(keep) as DastNodes[],
                              ),
                          ) as typeof argument)
                        : argument,
                );
            }
            if (node.type === "macro" || node.type === "function") {
                for (const pathPart of node.path) {
                    for (const propIndex of pathPart.index) {
                        if (propIndex.value.some((n) => !keep(n))) {
                            // Trim again afterwards: the parser trimmed this
                            // group while the comment was still in it, so
                            // whitespace that was interior then is on the edge
                            // now, and `$a[ <!-- c --> <n/> ]` would keep a
                            // leading space the same index without a comment
                            // does not have.
                            propIndex.value = trimWhitespace(
                                mergeAdjacentTextInArray(
                                    propIndex.value.filter(keep) as DastNodes[],
                                ),
                            ) as typeof propIndex.value;
                        }
                    }
                }
            }
        });
    };
};

/**
 * Plugin that ensure the root of the document is a single `<document>` element
 * and that all whitespace is trimmed from the content of `<document>`.
 */
const pluginEnsureDocumentElement: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        const existingDocument = tree.children.find(
            (n) => n.type === "element" && n.name === "document",
        ) as DastElement | undefined;
        if (existingDocument) {
            existingDocument.children = trimWhitespaceNodes(
                existingDocument.children,
            );
            if (tree.children.length > 1) {
                tree.children = [existingDocument];
            }
        } else {
            const children = trimWhitespaceNodes(
                // This filtering may be redundant, but it should also be very fast.
                filterNonDoenetXml(tree.children),
            );
            tree.children = [
                {
                    type: "element",
                    name: "document",
                    attributes: {},
                    children,
                },
            ];
        }
    };
};

/**
 * Some elements are aliases for other elements. E.g. `<section>` is an alias for `<division type="section">`.
 * This plugin expands these aliases so that the DAST tree only contains the expanded elements.
 */
const pluginExpandAliasedElements: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        visitIncludingPathIndices(tree, (node) => {
            if (isDastElement(node)) {
                const expansion = ELEMENT_EXPANSIONS[node.name];
                if (expansion) {
                    let newAttributes: Record<string, DastAttribute> =
                        Object.fromEntries(
                            Object.entries(expansion.attributes || {}).map(
                                ([key, value]) => {
                                    let newAttr: DastAttribute = {
                                        type: "attribute",
                                        name: key,
                                        children: [{ type: "text", value }],
                                    };
                                    return [key, newAttr];
                                },
                            ),
                        );
                    node.name = expansion.to;
                    node.attributes = {
                        ...node.attributes,
                        ...newAttributes,
                    };
                }
            }
        });
    };
};

/**
 * As a compatibility step before we remove autogenerated names (of the form _componentType3)
 * add names to all the components that don't have an explicit name
 * that match the autogenerated names from the old system.
 * With `onlyReferenced`, only to those a reference names so (`$_mrow1`),
 * for a core that keeps no made-up name.
 */
const pluginAddCompatibilityNames: Plugin<
    [{ onlyReferenced: boolean }],
    DastRoot,
    DastRoot
> = ({ onlyReferenced }) => {
    const counts: Record<string, number> = {};
    return (tree) => {
        const referenced = new Set<string>();
        if (onlyReferenced) {
            visitIncludingPathIndices(tree, (node) => {
                if (node.type === "macro" || node.type === "function") {
                    for (const part of node.path) {
                        if (part.name.startsWith("_")) {
                            referenced.add(part.name);
                        }
                    }
                }
            });
            if (referenced.size === 0) {
                return;
            }
        }
        visitIncludingPathIndices(tree, (node) => {
            if (isDastElement(node)) {
                const typeCount = (counts[node.name] =
                    (counts[node.name] ?? 0) + 1);
                if (!node.attributes.name) {
                    const name = `_${node.name}${typeCount}`;
                    if (onlyReferenced && !referenced.has(name)) {
                        return;
                    }
                    node.attributes.name = {
                        type: "attribute",
                        name: "name",
                        children: [{ type: "text", value: name }],
                    };
                }
            }
        });
    };
};

/**
 * Perform substitutions for syntactic sugar based on the component type
 */
const pluginComponentSugar: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        visitIncludingPathIndices(tree, (node) => {
            if (!isDastElement(node)) {
                return;
            }
            switch (node.name) {
                case "repeat":
                case "repeatForSequence":
                    repeatSugar(node);
                    break;
                case "conditionalContent":
                    conditionalContentSugar(node);
                    break;
                case "select":
                    selectSugar(node);
                    break;
                case "list":
                    listSugar(node);
                    break;
                case "solution":
                case "givenAnswer":
                    postponeRenderSugar(node);
                    break;
                case "aside":
                case "proof":
                    // For `<aside>` or `<proof>`, add postpone render sugar
                    // only if the `postponeRendering` attribute was specified
                    if (node.attributes.postponeRendering) {
                        const children =
                            node.attributes.postponeRendering.children;
                        if (
                            children.length === 0 ||
                            (children.length === 1 &&
                                children[0].type === "text" &&
                                children[0].value.toLowerCase() === "true")
                        ) {
                            postponeRenderSugar(node);
                        }
                    }
                    break;
                case "pretzel":
                    pretzelSugar(node);
                    break;
                case "graph":
                    descriptionAttributeSugar(node);
                    break;
                case "answer":
                    descriptionAttributeSugar(node);
                    answerSugar(node);
                    break;
                case "image":
                case "video":
                case "mathInput":
                case "textInput":
                case "booleanInput":
                case "choiceInput":
                case "matrixInput":
                    descriptionAttributeSugar(node);
                    break;
                case "fractionInput":
                    descriptionAttributeSugar(node);
                    fractionInputSugar(node);
                    break;
                case "slopeField":
                case "vectorField":
                    fieldFunctionSugar(node);
                    break;
            }

            if (nodeSupportsDynamicChildren(node)) {
                addDynamicChildrenSugar(node);
            }
        });
    };
};

/**
 * Remove XML nodes that DoenetML doesn't care about like instructions (`<? foo ?>`) and doctypes.
 */
function filterNonDoenetXml(nodes: DastRootContent[]): DastElementContent[] {
    return nodes.filter(
        (n) => n.type !== "doctype" && n.type !== "instruction",
    ) as DastElementContent[];
}

/**
 * Remove all whitespace from the start and end of `nodes`. This includes whitespace that is combined
 * with text nodes.
 */
function trimWhitespaceNodes(
    nodes: DastElementContent[],
): DastElementContent[] {
    if (nodes.length === 0) {
        return nodes;
    }
    const firstNonWhitespaceIdx = nodes.findIndex(
        (n) => n.type !== "text" || /\S/.test(n.value),
    );
    if (firstNonWhitespaceIdx === -1) {
        return [];
    }
    const lastNonWhitespaceIdx = findLastIndex(
        nodes,
        (n) => n.type !== "text" || /\S/.test(n.value),
    );

    const trimmed = nodes.slice(
        firstNonWhitespaceIdx,
        lastNonWhitespaceIdx + 1,
    );
    // There may be whitespace at the beginning and end of the first and last text nodes.
    const first = trimmed[0];
    const last = trimmed[trimmed.length - 1];
    if (first?.type === "text" && /^\s/.test(first.value)) {
        trimmed[0] = {
            ...first,
            value: first.value.trimStart(),
        };
    }
    if (last?.type === "text" && /\s$/.test(last.value)) {
        trimmed[trimmed.length - 1] = {
            ...last,
            value: last.value.trimEnd(),
        };
    }
    return trimmed;
}

/**
 * Compatibility function since Array.findLastIndex may not be present in all browsers.
 */
function findLastIndex<T>(arr: T[], predicate: (v: T) => boolean): number {
    for (let i = arr.length - 1; i >= 0; i--) {
        if (predicate(arr[i])) {
            return i;
        }
    }
    return -1;
}
