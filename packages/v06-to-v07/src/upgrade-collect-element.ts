import { Plugin, unified } from "unified";
import {
    DastAttribute,
    DastElement,
    DastElementContent,
    DastMacroPathPart,
    DastRoot,
    DastRootContent,
    isDastElement,
    replaceNode,
    toXml,
    visit,
} from "@doenet/parser";
import { VFile } from "vfile";
import { renameAttrInPlace } from "./rename-attr-in-place";
import { reparseAttribute } from "./reparse-attribute";
import {
    canonicalPropName,
    determinePropType,
    isComponentType,
    VariableComponentTypeError,
} from "./core-info/determine-prop-type";
import {
    AssignNamesContext,
    namespaceChainOf,
    deleteAssignNames,
    readAssignNames,
    setCompositeName,
} from "./assign-names/context";
import { registerCompositeAssignNames } from "./assign-names/register-composite";
import { parseReferencePath } from "./assign-names/apply-renames";
import { isValidReferenceableName } from "./assign-names/rename-registry";
import { markAsPropAccess } from "./assign-names/prop-access-parts";

/**
 * Upgrade the `<collect>` element to the new syntax.
 * ```xml
 *    <collect componentTypes="point" name="points" source="panel1" assignNames="q1 q2 q3 q4 q5" />
 *    $q3
 * ```
 * becomes
 * ```xml
 *   <collect componentType="point" name="points" from="$panel1" />
 *   $points[3]
 * ```
 */
export const upgradeCollectElement: Plugin<
    [AssignNamesContext],
    DastRoot,
    DastRoot
> = (context) => {
    return (tree, file) => {
        visit(tree, (node, info) => {
            if (!isDastElement(node)) {
                return;
            }
            if (node.name !== "collect") {
                // No affected attributes, nothing to do
                return;
            }
            // `componentTypes` is now `componentType`
            if (node.attributes["componentTypes"]) {
                renameAttrInPlace(node, "componentTypes", "componentType");
            }
            // `source` — or `target`, which meant the same thing — is now `from`
            for (const oldKey of ["source", "target"]) {
                if (!node.attributes[oldKey]) {
                    continue;
                }
                renameAttrInPlace(node, oldKey, "from");
                makeFromAReference(node, file);
                break;
            }
            const assignNamesValue = readAssignNames(node);
            if (!assignNamesValue) {
                deleteAssignNames(node);
                return;
            }
            // Note: the name registered here must be the one an author references. When
            // this `<collect>` has a `prop`, the hoisting step below moves this name onto
            // the generated list element and renames the collect itself, so giving the
            // collect a name *now* is what makes both paths agree.
            const compositeName = registerCompositeAssignNames({
                node,
                assignNamesValue,
                fallbackBase: "collect",
                ancestorNames: namespaceChainOf(info.parents, context),
                context,
                file,
            });
            if (compositeName === undefined) {
                deleteAssignNames(node);
                return;
            }
            setCompositeName(node, compositeName);
        });

        // If the `<collect>` has a `prop` attribute, it needs to be hoisted into a `<setup>` tag
        // and a `<list>` of the prop's type holds the prop of each component collected. E.g.
        // ```xml
        //   <collect componentType="point" name="points" from="$panel1"
        //     prop="x" assignNames="q1 q2 q3 q4 q5" />
        // ```
        // becomes
        // ```xml
        //   <setup>
        //     <collect componentType="point" name="collect_points" from="$panel1" />
        //   </setup>
        //   <list type="math" name="points"><repeat for="$collect_points" valueName="item">$item.x</repeat></list>
        // ```
        replaceNode(tree, (node, info) => {
            if (!isDastElement(node) || node.name !== "collect") {
                return;
            }

            // v0.6 attribute names were case-insensitive and nothing normalizes `prop`,
            // so find it however it was written — otherwise the hoist below never
            // happens and the references point at the collected components rather than
            // at the prop that was asked for.
            const propKey = Object.keys(node.attributes).find(
                (key) => key.toLowerCase() === "prop",
            );
            const authoredPropName = propKey
                ? toXml(node.attributes[propKey].children).trim()
                : "";
            if (!authoredPropName) {
                return;
            }
            delete node.attributes[propKey!];
            // Create a new `<setup>` element
            const setup: DastElement = {
                type: "element",
                name: "setup",
                attributes: {},
                children: [node],
            };
            const componentType = toXml(
                node.attributes["componentType"]?.children,
            ).trim();
            // v0.6 matched prop names however they were capitalized; v0.7 does not.
            const propName = canonicalPropName(componentType, authoredPropName);
            // The `<list>` will have the name originally given to the `collect`
            // We need a new name for the collect.

            // Read the name the way every other pass does — trimmed — and generate one
            // when there is nothing usable. An untrimmed or empty value would end up
            // both as the list's `name` and inside the reference built below, where
            // `$collect_ c .x` does not parse.
            const authoredListName = node.attributes["name"]
                ? toXml(node.attributes["name"].children).trim()
                : "";
            // `chooseCompositeName` has already registered the renames against this
            // name, so a name it cannot use has to be rejected there rather than here;
            // see the guard in `context.ts`. Reaching this point with an unusable one
            // would mean the references point at a name nothing carries.

            const listName =
                authoredListName && isValidReferenceableName(authoredListName)
                    ? authoredListName
                    : context.uniqueName("list");
            const collectName = context.uniqueName(`collect_${listName}`);
            node.attributes["name"] = {
                type: "attribute",
                name: "name",
                children: [{ type: "text", value: collectName }],
            };
            // Some props, such as a `<choiceInput>`'s `selectedValue` and `values`, have
            // no fixed type: `determinePropType` gives nothing for the first and throws
            // for the second. The list the `<collect>` was written in,
            // `<textList><collect prop="selectedValue" ... /></textList>`, says what the
            // author expected, so that is the next best answer. A prop that does not
            // exist is not answered that way: the author has to hear about it.
            let listType: string | undefined;
            let invalidProp: string | undefined;
            try {
                listType = determinePropType(componentType, propName);
            } catch (e) {
                if (!(e instanceof VariableComponentTypeError)) {
                    invalidProp = e instanceof Error ? e.message : String(e);
                }
            }
            if (!listType && invalidProp === undefined) {
                const parent = info.parents[0];
                const parentItemType =
                    parent && isDastElement(parent)
                        ? parent.name.replace(/List$/, "")
                        : undefined;
                if (
                    parentItemType &&
                    parentItemType !== parent.name &&
                    isComponentType(parentItemType)
                ) {
                    listType = parentItemType;
                }
            }
            if (!listType) {
                file.message(
                    `Could not determine type for prop "${propName}" of component type "${componentType}"${invalidProp === undefined ? "" : `: ${invalidProp}`}. Using "math" as default.`,
                    {
                        place: node.position,
                        ruleId: "collect/unknown-prop-type",
                        source: "v06-to-v07",
                    },
                );
                listType = "math";
            }
            // A property after a `<collect>` does not reach into what it
            // collects in v0.7, so the list holds the property of each
            // collected component, one iteration of a `<repeat>` each.
            const itemName = context.uniqueName("item");
            const list: DastElement = {
                type: "element",
                name: "list",
                attributes: {
                    type: {
                        type: "attribute",
                        name: "type",
                        children: [{ type: "text", value: listType }],
                    },
                    name: {
                        type: "attribute",
                        name: "name",
                        children: [{ type: "text", value: listName }],
                    },
                },
                children: [
                    {
                        type: "element",
                        name: "repeat",
                        attributes: {
                            for: {
                                type: "attribute",
                                name: "for",
                                children: [
                                    {
                                        type: "macro",
                                        path: parseReferencePath(collectName),
                                        attributes: {},
                                    },
                                ],
                            },
                            valueName: {
                                type: "attribute",
                                name: "valueName",
                                children: [{ type: "text", value: itemName }],
                            },
                        },
                        children: [
                            {
                                type: "macro",
                                path: [
                                    ...parseReferencePath(itemName),
                                    ...propPathParts(propName, node, file),
                                ],
                                attributes: {},
                            },
                        ],
                    },
                ],
            };
            return [setup, list];
        });
    };
};

/**
 * Turn a `from` holding a bare component name into a real reference.
 *
 * Prefixing the text with a `$` is not enough: a hyphenated name only parses inside
 * `$(...)`, and `$foo-bar` would be read as `$foo` minus `bar`.
 */
function makeFromAReference(node: DastElement, file: VFile) {
    const attr = node.attributes["from"];
    const value = toXml(attr.children).trim();
    if (!value || value.startsWith("$")) {
        return;
    }
    try {
        attr.children = [
            {
                type: "macro",
                path: parseReferencePath(value),
                attributes: {},
            },
        ];
    } catch {
        file.message(
            `Could not read "${value}" as the name of what <collect> collects from.`,
            {
                place: node.position,
                ruleId: "collect/unparsable-from",
                source: "v06-to-v07",
            },
        );
    }
}

/**
 * The path parts naming a prop, marked as such.
 *
 * `applyAssignNameRenames` runs after this plugin and rewrites any path part that matches
 * an assigned name. Without the mark, a `<collect prop="y">` sitting in a document where
 * something else assigned the name `y` would have its prop rewritten into that
 * composite's index — `$collect_vals.y` becoming `$collect_vals.x[2]`.
 */
function propPathParts(
    propName: string,
    node: DastElement,
    file: VFile,
): DastMacroPathPart[] {
    let parts: DastMacroPathPart[];
    try {
        parts = parseReferencePath(propName);
    } catch {
        // v0.6 accepted values a reference cannot express, such as `prop="x y"`. The
        // caller has already decided to hoist, so emit something the author can see and
        // repair rather than throwing out of the whole conversion.
        file.message(
            `<collect prop="${propName}"> could not be turned into a reference, so the generated list extends a path that needs fixing by hand.`,
            {
                place: node.position,
                ruleId: "collect/unparsable-prop",
                source: "v06-to-v07",
            },
        );
        return [{ type: "pathPart", name: propName, index: [] }];
    }
    parts.forEach(markAsPropAccess);
    return parts;
}
