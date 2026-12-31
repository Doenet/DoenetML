import { SyntaxNode, TreeBuffer } from "@lezer/common";
import {
    CloseTag,
    MissingCloseTag,
    OpenTag,
    TagName,
} from "../generated-assets/lezer-doenet.terms";
import { parser } from "../generated-assets/lezer-doenet";
import {
    DastAttribute,
    DastDoctype,
    DastElementContent,
    DastFunctionMacro,
    DastMacro,
    DastNodes,
    DastRoot,
    DastRootContent,
    DastText,
    LezerSyntaxNodeName,
} from "../types";
import {
    findBareAttributeValuePairs,
    unquotedAttributeValueMessage,
} from "../detect-bare-attribute-pairs";
import { codedDastError } from "../coded-dast-error";
import { createErrorNode } from "./create-error-node";
import {
    OffsetToPositionMap,
    attributeValueTextWithOffsets,
    createOffsetToPositionMap,
    entityToString,
    extractContent,
    extractDoctypeInfo,
    findFirstErrorInChild,
    getLezerChildren,
    lezerNodeToPosition,
    textNodeToText,
    updateNodePositionData,
} from "./lezer-to-dast-utils";
import { parseMacros } from "../macros";
import { gobbleFunctionArguments } from "./gobble-function-arguments";
import { gobblePropIndices } from "./gobble-prop-indices";
import { findNodesWithPositionInfo } from "../dast-to-xml/utils";

/**
 * Create a lezer `SyntaxNode` from a string. This can be passed
 * to `lezerToDast` to create a DAST tree.
 */
export function stringToLezer(source: string): SyntaxNode {
    const tree = parser.parse(source);
    return tree.topNode;
}

/**
 * Convert a lezer `SyntaxNode` into a DAST tree.
 */
export function lezerToDast(
    node: SyntaxNode | string,
    source?: string,
): DastRoot {
    if (typeof node === "string") {
        const tree = parser.parse(node);
        source = node;
        return _lezerToDast(tree.topNode, source);
    }
    if (source == null) {
        throw new Error(
            `If you provide a SyntaxNode, you must also provide the source string`,
        );
    }
    return _lezerToDast(node, source);
}

function _lezerToDast(node: SyntaxNode, source: string): DastRoot {
    const offsetMap = createOffsetToPositionMap(source);
    return {
        type: "root",
        children: gobblePropIndices(
            gobbleFunctionArguments(
                gobblePropIndices(lezerNodeToDastNode(node), offsetMap),
            ),
            offsetMap,
            { warnOnly: true },
        ),
        position: lezerNodeToPosition(node, offsetMap),
        sources: [source],
    };

    function lezerNodeToDastNode(node: SyntaxNode): DastRootContent[] {
        if (!node) {
            throw new Error(`Expecting node but got ${JSON.stringify(node)}`);
        }
        const name = node.type.name as LezerSyntaxNodeName;
        switch (name) {
            case "Document":
                return getLezerChildren(node).flatMap(lezerNodeToDastNode);
            case "Element": {
                const openTag =
                    node.getChild("OpenTag") || node.getChild("SelfClosingTag");
                if (!openTag) {
                    console.warn(
                        `Could not find open tag for element ${extractContent(
                            node,
                            source,
                        )}`,
                    );
                    return [];
                }
                let children: DastElementContent[] = [];
                // The open tag may have an error in it.  Skip errors that
                // live inside an Attribute child — the per-attribute loop
                // below picks those up, and double-counting them produces
                // two identical error nodes for inputs like `<x name= />`
                // (#1197).
                const openTagError = findFirstErrorInChild(openTag);
                if (openTagError && !isInsideAttribute(openTagError, openTag)) {
                    const errorNode = createErrorNode(
                        openTagError,
                        source,
                        offsetMap,
                    );
                    children.push(errorNode);
                }
                // If we have an open tag but no closing tag, it's an error.
                // It's not an error if the tag was self closing.
                let elementError =
                    node.getChild("⚠") || node.getChild(MissingCloseTag);
                if (
                    openTag.type.name === "OpenTag" &&
                    !node.getChild("CloseTag") &&
                    !openTagError &&
                    elementError
                ) {
                    const errorNode = createErrorNode(
                        elementError,
                        source,
                        offsetMap,
                    );
                    children.push(errorNode);
                }

                const tag = openTag.getChild("TagName");
                const name = tag ? extractContent(tag, source) : "";

                // First pass: build a DastAttribute for each lezer
                // Attribute, keeping the attrTag alongside so the second
                // pass can re-find errors per attribute.
                const attrEntries: {
                    attrTag: SyntaxNode;
                    dastAttr: DastAttribute;
                }[] = [];
                for (const attrTag of openTag.getChildren("Attribute")) {
                    const attrName = attrTag.getChild("AttributeName");
                    const attrValue = attrTag.getChild("AttributeValue");
                    if (!attrName) {
                        // Defensive: surface errors that live inside an
                        // AttributeName-less Attribute even though it's
                        // skipped in the second pass.  Empirically the
                        // grammar `Attribute { AttributeName (Is
                        // AttributeValue)? }` forces lezer to commit to
                        // an AttributeName before opening an Attribute
                        // node, so errors of this shape consistently
                        // land at OpenTag level (e.g. `<a =bar />`) and
                        // never reach this branch — but the
                        // `isInsideAttribute` gate above would silently
                        // drop one if lezer ever produced it.
                        const error = findFirstErrorInChild(attrTag);
                        if (error) {
                            children.push(
                                createErrorNode(error, source, offsetMap),
                            );
                        }
                        continue;
                    }
                    const valueText = attrValue
                        ? attributeValueTextWithOffsets(attrValue, source)
                        : undefined;
                    let attrChildren: DastAttribute["children"] =
                        attrValue && valueText
                            ? [
                                  ...reprocessTextForMacros(
                                      {
                                          type: "text",
                                          value: valueText.text,
                                          position: lezerNodeToPosition(
                                              attrValue,
                                              offsetMap,
                                              true,
                                          ),
                                      } as DastText,
                                      offsetMap,
                                      valueText.sourceOffsets,
                                  ),
                              ]
                            : [];
                    // Attributes with no specified value are assigned the value "true".
                    // E.g. `<foo bar />` is the same as `<foo bar="true" />`
                    attrEntries.push({
                        attrTag,
                        dastAttr: {
                            type: "attribute",
                            name: extractContent(attrName, source),
                            children: attrChildren,
                            position: lezerNodeToPosition(attrTag, offsetMap),
                        },
                    });
                }

                // Detect `<element name=foo>` pairs (#1197).  The lezer
                // grammar splits the unquoted assignment into two
                // value-less attributes side-by-side; replace the four
                // (!) downstream diagnostics that would otherwise fire on
                // this shape — a "missing value" on the assign half (in
                // duplicate, pre-bookkeeping-fix), an "Invalid attribute
                // `foo`" from the worker on the bare half, and an
                // "Invalid attribute name=''" from `enforce-valid-names`
                // — with one unified `DastError` node spanning the
                // bare-value token.  `error_type` is left undefined
                // (which the worker reads as `"error"`) so the worker
                // creates an `_error` component for it and the viewer
                // renders the familiar orange error block — matching
                // the severity of related shapes like `<section name>`
                // and `<section name="4" />` that `enforce-valid-names`
                // already treats as errors.  Both halves are stripped
                // from the final attribute list so the downstream
                // layers see no remnant to re-flag.
                const bareValuePairs = findBareAttributeValuePairs(
                    attrEntries.map((e) => e.dastAttr),
                    source,
                );
                const pairedAssignAttrs = new Set(
                    bareValuePairs.map((p) => p.assignAttr),
                );
                const pairByValueAttr = new Map(
                    bareValuePairs.map((p) => [p.valueAttr, p]),
                );

                // Second pass: emit per-attribute errors, swap in the
                // unified error on the bare-value half, and drop both
                // halves from `attributesList`.  Context-help locates the
                // assign-half attribute by source-level fallback
                // (`attributeAtOffset` walks back to `=` and over the
                // preceding identifier token) when the cursor lands on
                // the stripped pair.
                const attributesList: DastAttribute[] = [];
                for (const { attrTag, dastAttr } of attrEntries) {
                    const pair = pairByValueAttr.get(dastAttr);
                    if (pair) {
                        // The filter inside `findBareAttributeValuePairs`
                        // drops any attr without a position, so a paired
                        // valueAttr is guaranteed to have one — assert
                        // rather than fall back to a `{offset:0, line:1,
                        // column:1}` placeholder, so a future change to
                        // that filter trips here instead of silently
                        // emitting a 0-length error at the document
                        // start.
                        children.push(
                            codedDastError({
                                code: "doenet-e0020",
                                message: unquotedAttributeValueMessage(
                                    pair.assignAttr.name,
                                    pair.valueAttr.name,
                                ),
                                args: {
                                    attribute: pair.assignAttr.name,
                                    value: pair.valueAttr.name,
                                },
                                position: pair.valueAttr.position!,
                            }),
                        );
                        continue;
                    }
                    if (pairedAssignAttrs.has(dastAttr)) {
                        // Handled by the bare-value half above; the
                        // assign half's lezer "missing value" `⚠` is
                        // subsumed by the unified error.
                        continue;
                    }
                    const error = findFirstErrorInChild(attrTag);
                    if (error) {
                        const errorNode = createErrorNode(
                            error,
                            source,
                            offsetMap,
                        );
                        children.push(errorNode);
                    }
                    const earlier = attributesList.find(
                        (a) => a.name === dastAttr.name,
                    );
                    if (earlier) {
                        // An attribute written twice in the same case
                        // (`simplify="full" simplify="none"`): the first is
                        // used and this one is ignored, with a warning
                        // (DIAGNOSTICS-2.8). One in another case
                        // (`xMin="1" xmin="2"`) is a different name, left
                        // to `attribute-name-case.ts`.
                        children.push(
                            codedDastError({
                                code: "doenet-w0201",
                                message: `The attribute \`${dastAttr.name}\` is written more than once on this \`<${name}>\`. The first is used, and this one is ignored.`,
                                args: {
                                    attribute: dastAttr.name,
                                    componentType: name,
                                },
                                error_type: "warning",
                                position:
                                    dastAttr.position ??
                                    lezerNodeToPosition(node, offsetMap),
                            }),
                        );
                        continue;
                    }
                    attributesList.push(dastAttr);
                }
                // Children get pushed after attributes so that any attribute errors will
                // appear first.
                children.push(
                    ...getLezerChildren(node).flatMap(
                        (n) => lezerNodeToDastNode(n) as DastElementContent[],
                    ),
                );
                // Indices are gobbled before function arguments so that the
                // brackets are out of the sibling array by the time the
                // arguments are looked for. `gobbleFunctionArguments` takes an
                // argument list only from the node directly after the
                // reference, so with `[`, the element and `]` still sitting
                // there it would see `[` where it needs `(` and leave
                // `$$f[<n/>](y)` uncalled. Reversing the two loses the call.
                // The third pass reports the brackets the first cannot see —
                // `$$f(<n/>)[<m/>]`, and `$$fs[<n/>](3)[<m/>]` too. Until the
                // arguments are gobbled, either reference is followed by `(`
                // rather than `[`.
                children = gobblePropIndices(
                    gobbleFunctionArguments(
                        gobblePropIndices(children, offsetMap),
                    ),
                    offsetMap,
                    { warnOnly: true },
                ) as DastElementContent[];

                return [
                    {
                        type: "element",
                        name,
                        attributes: Object.fromEntries(
                            attributesList.map((a) => [a.name, a]),
                        ),
                        children,
                        position: lezerNodeToPosition(node, offsetMap),
                    },
                ];
            }
            case "Text": {
                const textNode: DastText = {
                    type: "text",
                    value: textNodeToText(node, source),
                    position: lezerNodeToPosition(node, offsetMap),
                };
                return reprocessTextForMacros(textNode, offsetMap);
            }
            case "Ampersand":
                return [
                    {
                        type: "text",
                        value: "&",
                        position: lezerNodeToPosition(node, offsetMap),
                    },
                ];
            case "CharacterReference":
            case "EntityReference":
                return [
                    {
                        type: "text",
                        value: entityToString(node, source),
                        position: lezerNodeToPosition(node, offsetMap),
                    },
                ];
            case "ProcessingInst": {
                const fullContent = extractContent(node, source);
                let value = fullContent.slice(2, fullContent.length - 2);
                const match = value.match(/^[\w-]*/);
                const name = match?.[0] || "";
                if (name) {
                    value = value.slice(name.length).trim();
                }
                return [
                    {
                        type: "instruction",
                        name,
                        value,
                        position: lezerNodeToPosition(node, offsetMap),
                    },
                ];
            }
            case "Comment": {
                const fullContent = extractContent(node, source);
                return [
                    {
                        type: "comment",
                        value: fullContent.slice(4, fullContent.length - 3),
                        position: lezerNodeToPosition(node, offsetMap),
                    },
                ];
            }
            case "Cdata": {
                const fullContent = extractContent(node, source);
                return [
                    {
                        type: "cdata",
                        value: fullContent.slice(9, fullContent.length - 3),
                        position: lezerNodeToPosition(node, offsetMap),
                    },
                ];
            }
            case "DoctypeDecl": {
                // DocTypes look like <!DOCTYPE HTML PUBLIC '-//W3C//DTD HTML 4.0 Transitional//EN' 'http://www.w3.org/TR/REC-html40/loose.dtd'>
                const fullContent = extractContent(node, source);
                let value = fullContent.slice(10, fullContent.length - 1);
                const doctypeInfo = extractDoctypeInfo(value);
                return [
                    {
                        type: "doctype",
                        ...doctypeInfo,
                        position: lezerNodeToPosition(node, offsetMap),
                    } as DastDoctype,
                ];
            }
            case "Attribute":
            case "AttributeName":
            case "AttributeValue":
            case "EndTag":
            case "Is":
            case "OpenTag":
            case "SelfCloseEndTag":
            case "SelfClosingTag":
            case "TagName":
            case "StartTag":
            case "StartCloseTag":
                return [];
            case "CloseTag": {
                const errorNode = findFirstErrorInChild(node);
                if (errorNode) {
                    return [createErrorNode(errorNode, source, offsetMap)];
                }
                return [];
            }
            case "MismatchedCloseTag": {
                // We may have a mismatched tag, but the tag may also be incomplete itself.
                // For example `</x ` (with no closing `>`). In this case, we want the error
                // in the tag itself to take priority.
                const closeTagError = findFirstErrorInChild(node);
                if (closeTagError) {
                    return [createErrorNode(closeTagError, source, offsetMap)];
                }

                const parent = node.parent;
                const openTag = parent?.getChild(OpenTag);
                const closeTag = parent?.getChild(CloseTag);
                const tag = extractContent(node, source);
                // Nothing this could be closing: either there is no open tag
                // at all, or the element already has its own close tag and
                // this one is a stray. E.g. `<foo></bar></foo>`.
                if (!parent || !openTag || closeTag) {
                    return [
                        codedDastError({
                            code: "doenet-e0021",
                            message: `Invalid DoenetML: Found closing tag \`${tag}\`, but no corresponding opening tag`,
                            args: { tag },
                            position: lezerNodeToPosition(node, offsetMap),
                        }),
                    ];
                }
                // In this case, there was an open tag, a mismatched close tag, but no actual close tag.
                // E.g. `<foo>bar</baz>`
                const tagNameTag = openTag.getChild(TagName);
                const openTagName = tagNameTag
                    ? extractContent(tagNameTag, source)
                    : "";

                return [
                    codedDastError({
                        code: "doenet-e0022",
                        message: `Invalid DoenetML: Mismatched closing tag. Expected \`</${openTagName}>\`. Found \`${tag}\``,
                        args: { expected: openTagName, found: tag },
                        position: lezerNodeToPosition(node, offsetMap),
                    }),
                ];
            }
            case "MissingCloseTag":
            case "⚠":
                return [];
            default:
                const unhandledName: never = name;
                console.log(
                    `Encountered Lezer node of unknown type ${unhandledName}`,
                );
        }
        return [];
    }
}

/**
 * True if `error` is a descendant of an `Attribute` node that is itself a
 * child of `openTag`.  Used to gate the OpenTag-level error pickup so it
 * doesn't double-emit errors the per-Attribute loop will catch (#1197).
 */
function isInsideAttribute(error: SyntaxNode, openTag: SyntaxNode): boolean {
    let p: SyntaxNode | null = error.parent;
    while (p && p !== openTag) {
        if (p.type.name === "Attribute" && p.parent === openTag) {
            return true;
        }
        p = p.parent;
    }
    return false;
}

/**
 * Process a text node and expose any macros within as DastNodes.
 *
 * `sourceOffsets`, when given, maps each offset into `textNode.value` to the
 * offset from `textNode`'s start where it was written
 * (`attributeValueTextWithOffsets`). It is needed when the value was decoded
 * from what was written, as an attribute's is: `<a x="&lt; $y"/>` has `$y` at
 * 2 in the value and at 5 in the source.
 */
function reprocessTextForMacros(
    textNode: DastText,
    offsetToPositionMap: OffsetToPositionMap,
    sourceOffsets?: number[],
): (DastText | DastMacro | DastFunctionMacro)[] {
    if (!textNode.value.includes("$")) {
        return [textNode];
    }
    // If there is a `$` in the text, it may contain macros, so re-parse it
    // looking for macros.
    const parsed = parseMacros(textNode.value);

    // `parsed` is now a mixed array of text and macro nodes. These nodes
    // likely have incorrect positions. The macro
    // nodes may themselves have path parts with incorrect positions.
    // We first collect all nodes with position information and then update
    // the position data for all nodes in the parsed array.
    const nodesToProcess = findNodesWithPositionInfo(parsed);
    nodesToProcess.forEach((n) => {
        if (sourceOffsets && n.position) {
            const { start, end } = n.position;
            if (start.offset != null) {
                start.offset = sourceOffsets[start.offset] ?? start.offset;
            }
            if (end.offset != null) {
                end.offset = sourceOffsets[end.offset] ?? end.offset;
            }
        }
        updateNodePositionData(n, textNode, offsetToPositionMap);
    });
    return parsed;
}
