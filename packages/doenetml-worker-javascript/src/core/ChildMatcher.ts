import type Core from "../Core";
import { assignDoenetMLRange } from "@doenet/utils";
import { createIsolatedComponents } from "./ComponentBuilder";
import { isWrapperOfSeveral } from "../utils/wrappers";
import {
    expandCompositeOfDefiningChildren,
    replaceCompositeChildren,
} from "./CompositeExpander";
import {
    compositesParametersOf,
    listIsReferenced,
    listIsWrittenInBrackets,
} from "../utils/math";

/**
 * Resolves a parent's defining children into matched, adapted, ordered
 * `activeChildren` and bookkeeping in `allChildren` / `allChildrenOrdered`,
 * including substituting adapters when a child cannot be matched directly
 * to a parent's child group, and computing which active children should
 * actually be rendered.
 *
 * Stateless apart from the module-level `derivingChildResultsInProgress`
 * recursion guard (a `WeakMap<Core, Set<number>>`). Each function takes a
 * back-reference
 * to Core to read `_components`, `componentInfoObjects`, `dependencies`,
 * `updateInfo`, and to invoke expansion methods
 * (`expandCompositeOfDefiningChildren`, `replaceCompositeChildren`,
 * `createIsolatedComponents`) and append to `unmatchedChildren`.
 */

/**
 * Re-entrancy guard: parents currently inside
 * `deriveChildResultsFromDefiningChildren`. Composite expansion can
 * call back into the same parent indirectly; on re-entry we return
 * `{ success: false, skipping: true }` so the outer call finishes first.
 *
 * Keyed by Core instance so multiple Core objects in the same JS context
 * (e.g. simultaneous vitest suites) cannot collide on a shared componentIdx.
 * WeakMap also ensures entries are GC'd when a Core is dropped.
 */
const derivingChildResultsInProgress: WeakMap<
    Core,
    Set<number>
> = new WeakMap();

/**
 * The references, as written and quoted (`` `$r1` ``), of the children a
 * `<matrix>` does not take when each is a `<tabular>`'s `<row>` it names, or
 * `undefined` otherwise. A `<row>` is a tabular's row by where it is written
 * (TYPE-1), as in a `<setup>`, so a matrix that references it drops it; its
 * message says so and how to write a row of a matrix there (#2781
 * decision 3, DIAG-3).
 */
function tabularRowsReferenced(
    parent: any,
    unmatchedChildren: any[],
): string[] | undefined {
    if (parent.componentType !== "matrix" || unmatchedChildren.length === 0) {
        return undefined;
    }
    const references: string[] = [];
    for (const child of unmatchedChildren) {
        if (typeof child !== "object" || child.componentType !== "row") {
            return undefined;
        }
        const path = child.replacementOf?.refResolution?.originalPath;
        const reference =
            Array.isArray(path) && path.length > 0 && path[0].name
                ? "$" + path.map((part: any) => part.name).join(".")
                : undefined;
        if (reference === undefined) {
            return undefined;
        }
        references.push("`" + reference + "`");
    }
    return [...new Set(references)];
}

/**
 * Build `parent.activeChildren`, `parent.allChildren`, and
 * `parent.allChildrenOrdered` from `parent.definingChildren`:
 * expand any composites that aren't directly matchable, substitute
 * adapters for unmatched children, and run child-group matching.
 * On a successful pass, appends blockers to dependency tracking and
 * marks the parent for re-render if its rendered child set changed.
 */
export async function deriveChildResultsFromDefiningChildren({
    core,
    parent,
    expandComposites = true,
    forceExpandComposites = false,
}: {
    core: Core;
    parent: any;
    expandComposites?: boolean;
    forceExpandComposites?: boolean;
}): Promise<any> {
    let inProgress = derivingChildResultsInProgress.get(core);
    if (!inProgress) {
        inProgress = new Set();
        derivingChildResultsInProgress.set(core, inProgress);
    }
    if (inProgress.has(parent.componentIdx)) {
        return { success: false, skipping: true };
    }
    inProgress.add(parent.componentIdx);

    try {
        // create allChildren and activeChildren from defining children
        // apply child logic and substitute adapters to modify activeChildren

        // attempt to expand composites before modifying active children
        let result = await expandCompositeOfDefiningChildren({
            core,
            parent,
            children: parent.definingChildren,
            expandComposites,
            forceExpandComposites,
        });
        parent.unexpandedCompositesReady = result.unexpandedCompositesReady;
        parent.unexpandedCompositesNotReady =
            result.unexpandedCompositesNotReady;

        let previousActiveChildren: any[] | undefined;

        if (parent.activeChildren) {
            previousActiveChildren = parent.activeChildren.map((child: any) =>
                child.componentIdx ? child.componentIdx : child,
            );
        }

        parent.activeChildren = parent.definingChildren.slice(); // shallow copy

        // allChildren include activeChildren, definingChildren,
        // and possibly some children that are neither
        // (which could occur when a composite is expanded and the result is adapted)
        // ignores string and number primitive children
        parent.allChildren = {};

        // allChildrenOrdered contains same children as allChildren,
        // but retaining an order that we can use for counters.
        // If defining children are replaced my composite replacements or adapters,
        // those children will come immediately after the corresponding defining child
        parent.allChildrenOrdered = [];

        for (let ind = 0; ind < parent.activeChildren.length; ind++) {
            let child = parent.activeChildren[ind];
            let childIdx;
            if (typeof child !== "object") {
                continue;
            }

            childIdx = child.componentIdx;

            parent.allChildren[childIdx] = {
                activeChildrenIndex: ind,
                definingChildrenIndex: ind,
                component: child,
            };

            parent.allChildrenOrdered.push(childIdx);
        }

        // if any of activeChildren are expanded compositeComponents
        // replace with new components given by the composite component
        await replaceCompositeChildren({ core, parent });

        const childGroupResults = await matchChildrenToChildGroups({
            core,
            parent,
        });

        if (childGroupResults.success) {
            if (childGroupResults.misplacedChildren.length > 0) {
                // Matched, as any component, by a parent that doesn't use
                // it (`placedWhereNoParentUsesIt`), so it does nothing
                core.unmatchedChildren[parent.componentIdx] = {
                    code: "doenet-w0107",
                    args: {
                        componentType: parent.componentType,
                        children: [
                            ...new Set(
                                childGroupResults.misplacedChildren.map(
                                    (child: any) =>
                                        "`<" + child.componentType + ">`",
                                ),
                            ),
                        ].join(", "),
                    },
                    child: firstWritten(childGroupResults.misplacedChildren),
                };
            } else {
                delete core.unmatchedChildren[parent.componentIdx];
            }
            parent.childrenMatchedWithPlaceholders = true;
            parent.matchedCompositeChildrenWithPlaceholders = true;
        } else {
            parent.childrenMatchedWithPlaceholders = false;
            parent.matchedCompositeChildrenWithPlaceholders = true;

            let unmatchedChildrenTypes: string[] = [];
            for (let child of childGroupResults.unmatchedChildren) {
                if (typeof child === "string") {
                    unmatchedChildrenTypes.push("string");
                } else {
                    unmatchedChildrenTypes.push(
                        "`<" + child.componentType + ">`",
                    );
                    if (
                        core.componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: child.componentType,
                            baseComponentType: "_composite",
                        })
                    ) {
                        parent.matchedCompositeChildrenWithPlaceholders = false;
                    }
                }
            }

            if (parent.doenetAttributes.isAttributeChildFor) {
                let attributeForComponentType =
                    parent.ancestors[0].componentClass.componentType;
                core.unmatchedChildren[parent.componentIdx] = {
                    code: "doenet-w0106",
                    args: {
                        attribute: parent.doenetAttributes.isAttributeChildFor,
                        componentType: attributeForComponentType,
                    },
                };
            } else if (
                childGroupResults.unmatchedChildren.every(
                    (child: any) =>
                        typeof child !== "string" &&
                        // A child with no `componentType` at all is not an
                        // internal component but a malformed one, which the
                        // author did write and does need to hear about.
                        typeof child.componentType === "string" &&
                        (child.componentType.startsWith("_") ||
                            // the `<setup>` holding the arguments of a
                            // function reference that names nothing, kept in
                            // the `_error` in its place, which is not expanded
                            // when that `_error` is left out of the document
                            // (an attribute of a tag in error): the error is
                            // the one cause (DIAG-5)
                            (parent.componentType === "_error" &&
                                child.componentType === "setup")),
                )
            ) {
                // Nothing to say: an author never writes a `_copy` or an
                // `_error`, so naming one as an invalid child sends them
                // looking for markup that is not theirs. Clear any record a
                // previous derive of this same parent left, so that "nothing to
                // say" means the map says nothing — every other branch of this
                // function either writes the entry or deletes it, and a branch
                // that did neither would let a stale message through.
                //
                // This arises when a composite child has not been given its
                // chance to expand. Every component is first derived with
                // `expandComposites: false`, and a composite is deliberately
                // not matched against `_base` so that it must expand first, so
                // the record below is made for every tree and then retracted by
                // the re-derive that `expandCompositesOfDescendants` triggers.
                // That pass reaches a component's attributes and children, but
                // an index's contents hang off `refResolution.originalPath`,
                // which is neither — so for those the record was never
                // retracted and arrived at the end of the load beside the
                // genuine diagnostic. Where a composite *does* expand, what
                // gets reported is its expansion (`<graph>`, `<p>`) rather than
                // the `_copy`, which is why suppressing this loses nothing.
                delete core.unmatchedChildren[parent.componentIdx];
            } else {
                // and those matched only as any component, which do nothing
                // here (`placedWhereNoParentUsesIt`), as when all match
                const misplacedChildrenTypes = new Set<string>(
                    childGroupResults.misplacedChildren.map(
                        (child: any) => "`<" + child.componentType + ">`",
                    ),
                );
                const rows =
                    childGroupResults.misplacedChildren.length === 0
                        ? tabularRowsReferenced(
                              parent,
                              childGroupResults.unmatchedChildren,
                          )
                        : undefined;
                core.unmatchedChildren[parent.componentIdx] = {
                    code: "doenet-w0107",
                    args: {
                        componentType: parent.componentType,
                        children: [
                            ...unmatchedChildrenTypes,
                            ...misplacedChildrenTypes,
                        ].join(", "),
                        ...(rows && {
                            rowOfTabular: "true",
                            rows: rows.join(", "),
                            numRows: rows.length,
                        }),
                    },
                    child: firstWritten([
                        ...childGroupResults.unmatchedChildren,
                        ...childGroupResults.misplacedChildren,
                    ]),
                };
            }
        }

        await core.dependencies.addBlockersFromChangedActiveChildren({
            parent,
        });

        if (parent.constructor.renderChildren) {
            let childrenUnchanged =
                previousActiveChildren &&
                previousActiveChildren.length == parent.activeChildren.length &&
                parent.activeChildren.every((child: any, ind: number) =>
                    child.componentIdx
                        ? child.componentIdx === previousActiveChildren![ind]
                        : child === previousActiveChildren![ind],
                );
            if (!childrenUnchanged) {
                core.componentsWithChangedChildrenToRender.add(
                    parent.componentIdx,
                );
            }
        }

        return childGroupResults;
    } finally {
        inProgress.delete(parent.componentIdx);
    }
}

/**
 * For each `activeChild` of `parent`, find the parent class's child
 * group that accepts the child's component type, substituting an
 * adapter if a direct match isn't available. Populates
 * `parent.childMatchesByGroup`. Returns `{ success, unmatchedChildren }`
 * where `success` is false iff any child could not be matched.
 */
export async function matchChildrenToChildGroups({
    core,
    parent,
}: {
    core: Core;
    parent: any;
}): Promise<any> {
    parent.childMatchesByGroup = {};

    for (let groupName in parent.constructor.childGroupIndsByName) {
        parent.childMatchesByGroup[groupName] = [];
    }

    let success = true;

    let unmatchedChildren: any[] = [];
    let misplacedChildren: any[] = [];

    delete parent.listChildPresentedTypes;
    delete parent.listChildrenMatchedWhole;

    for (let [ind, child] of parent.activeChildren.entries() as Iterable<
        [number, any]
    >) {
        // A list component stands in for its entries: it is matched as one
        // of them, or as what one of them adapts to.
        const listEntryType =
            typeof child === "object"
                ? child.constructor?.listEntryComponentType
                : undefined;
        // A parent that takes lists of the list's type (a `<matrix>` takes
        // its `<matrixRow>`s) takes the list itself.
        const ownGroup =
            listEntryType !== undefined
                ? findChildGroupNamingListType({
                      core,
                      componentType: child.componentType,
                      parentClass: parent.constructor,
                  })
                : undefined;
        if (ownGroup !== undefined) {
            parent.childMatchesByGroup[ownGroup].push(ind);
            if (!parent.listChildrenMatchedWhole) {
                parent.listChildrenMatchedWhole = new Set();
            }
            parent.listChildrenMatchedWhole.add(ind);
            continue;
        }
        if (listEntryType !== undefined) {
            const listResult = findChildGroupForListEntries({
                core,
                entryType: listEntryType,
                parentClass: parent.constructor,
            });
            if (listResult.success) {
                parent.childMatchesByGroup[listResult.group!].push(ind);
                if (!parent.listChildPresentedTypes) {
                    parent.listChildPresentedTypes = {};
                }
                parent.listChildPresentedTypes[ind] = {
                    componentType: listResult.componentType,
                    adapterVariable: listResult.adapterVariable,
                };
                continue;
            }
        }

        // A value reference (`_ref`) stands in for a component of its
        // presented type. `Copy.js` chose that type so that a group takes it
        // directly, and the reference has no adapters of its own, so it is
        // matched without them.
        const presentedType =
            typeof child === "object"
                ? child.presentedComponentType
                : undefined;

        let childType =
            typeof child !== "object"
                ? typeof child
                : (presentedType ?? child.componentType);

        if (childType === undefined) {
            success = false;
            unmatchedChildren.push(child);
            continue;
        }

        let result: {
            success: boolean;
            group?: string;
            adapterIndUsed?: number;
        };
        if (presentedType !== undefined) {
            result = findChildGroupNoAdapters({
                core,
                componentType: childType,
                parentClass: parent.constructor,
            });
            if (!result.success) {
                result = findChildGroupNoAdapters({
                    core,
                    componentType: childType,
                    parentClass: parent.constructor,
                    afterAdapters: true,
                });
            }
        } else {
            result = findChildGroup({
                core,
                childType,
                parentClass: parent.constructor,
            });
        }

        if (result.success) {
            parent.childMatchesByGroup[result.group!].push(ind);

            if (
                result.adapterIndUsed === undefined &&
                presentedType === undefined &&
                placedWhereNoParentUsesIt({
                    core,
                    childType,
                    parentClass: parent.constructor,
                    group: result.group!,
                }) &&
                !definedToBeReferenced({ core, child })
            ) {
                misplacedChildren.push(child);
            }

            if (result.adapterIndUsed !== undefined) {
                await substituteAdapter({
                    core,
                    parent,
                    childInd: ind,
                    adapterIndUsed: result.adapterIndUsed,
                });
            }
        } else {
            const valueGroup = await substituteValueOfReferencedInput({
                core,
                parent,
                childInd: ind,
            });
            if (valueGroup !== undefined) {
                parent.childMatchesByGroup[valueGroup].push(ind);
            } else {
                success = false;
                unmatchedChildren.push(child);
            }
        }
    }

    return { success, unmatchedChildren, misplacedChildren };
}

/**
 * Whether a child of type `childType`, matched to `parentClass`'s child group
 * `group`, is a tag that only the parents naming it in a child group use
 * (a `<series>` is read by a `<chart>`), matched here only as any component
 * (`_base`) by a parent that takes anything (`<section>`), where it does
 * nothing. Such a tag is placed where no parent uses it: the core warns of it
 * as an invalid child (`doenet-w0107`, D66 decision 4, #1886), also when a
 * composite (`<group>`, `<repeat>`) put it there.
 *
 * Those tags are the components that render nothing of their own and are
 * left out of the schema of any parent that doesn't name them
 * (`inSchemaOnlyInheritAs`), and those that say so (`usedOnlyWhereListed`:
 * an `<award>`, read by its `<answer>`).
 */
function placedWhereNoParentUsesIt({
    core,
    childType,
    parentClass,
    group,
}: {
    core: Core;
    childType: string;
    parentClass: any;
    group: string;
}): boolean {
    // An internal component, as a child or as the parent (the `_error` in
    // place of a tag in error, which keeps its children), is no tag the
    // author placed. A composite parent passes its children on to where it
    // is (they are judged there), or, a `<setup>`, holds them to be copied.
    if (
        childType.startsWith("_") ||
        parentClass.componentType?.startsWith("_") ||
        core.componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: parentClass.componentType,
            baseComponentType: "_composite",
        })
    ) {
        return false;
    }
    const childClass: any =
        core.componentInfoObjects.allComponentClasses[childType];
    if (
        !childClass ||
        !(
            childClass.usedOnlyWhereListed ||
            (childClass.inSchemaOnlyInheritAs !== undefined &&
                !childClass.rendererType)
        )
    ) {
        return false;
    }
    const groupObj = parentClass.childGroups.find(
        (candidate: any) => candidate.group === group,
    );
    if (!groupObj) {
        return false;
    }
    return !groupObj.componentTypes.some(
        (typeFromGroup: string) =>
            !ANY_COMPONENT.has(typeFromGroup) &&
            core.componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: childType,
                baseComponentType: typeFromGroup,
            }),
    );
}

/**
 * Whether `child`, or a composite that put it there
 * (`<group name="g"><when>…</when></group>`), is referenced whole elsewhere
 * (`<award copy="$aw"/>`, `<award>$g</award>`). Then it is a definition, used
 * where it is referenced: an `<award>` or `<option>` defined outside where it
 * is used and copied there gets no warning, as in a `<setup>` (D42: nothing
 * is required to be in a `<setup>`).
 */
function definedToBeReferenced({
    core,
    child,
}: {
    core: Core;
    child: any;
}): boolean {
    // a composite's replacements have it as `replacementOf`, not among
    // their ancestors
    const names: string[] = [];
    for (
        let component = child;
        component;
        component = component.replacementOf
    ) {
        if (core.componentsReferencedWhole.has(component.componentIdx)) {
            return true;
        }
        // `$r[1].aw` names, in an iteration of `r`, the tag `aw` placed by
        // it, or a composite placing it (D79, D27)
        if (
            names.some((name) =>
                core.componentsReferencedWhole.has(
                    referencedAfterIndex(component.componentIdx, name),
                ),
            )
        ) {
            return true;
        }
        const name = component.attributes?.name?.primitive?.value;
        if (typeof name === "string") {
            names.push(name);
        }
    }
    return false;
}

/**
 * The key, among `componentsReferencedWhole`, of `name` read after an index
 * into the component `componentIdx` (`$r[1].aw`).
 */
function referencedAfterIndex(componentIdx: number, name: string) {
    return `${componentIdx}.${name}`;
}

/**
 * The indices of the components the serialized `root` references whole,
 * anywhere in it (a case not shown, a repeat's template, an attribute):
 * with `$x`, `copy="$x"` or `extend="$x"`, or with only an index after the
 * name (`$r[1]`), not with a property (`$aw.awarded`), which reads a value
 * of the component rather than using the component itself.
 */
export function componentsReferencedWhole(root: any): Set<number | string> {
    const found = new Set<number | string>();
    noteReferencedWholeWithin(root, found);
    return found;
}

/**
 * Add to `found` the components that the serialized `root` references whole,
 * anywhere in it (as {@link componentsReferencedWhole}). Called also on the
 * children a component keeps serialized as it is made (a case not shown in
 * an iteration of a `<repeat>`), whose references name that
 * iteration's components, so a case not shown counts there too.
 */
export function noteReferencedWholeWithin(
    root: any,
    found: Set<number | string>,
) {
    const walk = (value: any) => {
        if (Array.isArray(value)) {
            for (const item of value) {
                walk(item);
            }
            return;
        }
        if (typeof value !== "object" || value === null) {
            return;
        }
        noteReferencedWhole(value, found);
        for (const item of Object.values(value)) {
            walk(item);
        }
    };
    walk(root);
}

/**
 * Add to `found` the component that the serialized `component` references
 * whole, if it does (as {@link componentsReferencedWhole}, for one
 * component). Called also as each component is made, so a reference made
 * after load counts: one in an iteration of a `<repeat>`, which is resolved
 * to that iteration's components, not to the template's.
 */
export function noteReferencedWhole(
    component: any,
    found: Set<number | string>,
) {
    if (component.extending && typeof component.extending === "object") {
        const reference: any = Object.values(component.extending)[0];
        if (typeof reference?.nodeIdx !== "number") {
            return;
        }
        const path: any[] = reference.unresolvedPath ?? [];
        if (path.every((part: any) => part.name === "")) {
            found.add(reference.nodeIdx);
            return;
        }
        // A name after an index (`$r[1].aw`, or `$r[1].q[2].aw` through a
        // repeat `q` in it) can name a tag in the item the index names, or a
        // property of it, which is known only as the document runs (D27);
        // read as a name, it uses the tag it names there, if one has it
        // (D79's reading of a name after an index).
        const last = path[path.length - 1];
        if (
            path.length >= 2 &&
            path.slice(0, -1).every((part: any) => part.index?.length > 0) &&
            last.name !== "" &&
            (last.index ?? []).length === 0
        ) {
            found.add(referencedAfterIndex(reference.nodeIdx, last.name));
        }
    }
}

/** The child-group types that take a component of any kind. */
const ANY_COMPONENT = new Set(["_base", "_inline", "_block"]);

/**
 * The tags of the inputs that are not built on `_input` (as
 * `reorderedItemsAtLoad.ts` lists them).
 */
const INPUTS_NOT_ON_INPUT = [
    "slider",
    "codeEditor",
    "subsetOfRealsInput",
    "orbitalDiagramInput",
];

/**
 * A reference to an input reads as the input's value (REF-1a): `$mi` in a
 * `<text>` is mi's math, shown as text. So does an input that a reference
 * to a wrapper holding it alone brings (`$g` of a `<group>` holding one
 * `<mathInput>`, `<group extend="$g"/>`, each iteration of `$r` of a
 * `<repeat>`, `$r[1]`, `$cc`: a wrapper of one stands for its component,
 * COLL-3, REF-1a as amended for #2727), in a tag that reads its children
 * rather than shows them: one whose class does not
 * render its children (a `<text>`, a `<number>`, a `<math>`, a `<sum>`, a
 * `<point>`, …). Most of these take an input already, through its adapter
 * (a `<mathInput>` adapts to the `<math>` of its value, which a `<number>`
 * takes); this is for those that take neither the input nor its adapter (a
 * `<text>` takes no `<math>`, and a `<slider>` or `<textInput>` has no
 * adapter). Such an input in the `childInd`th active child of `parent` is
 * replaced by a component of its value's type that shadows its value (its
 * `variableForImplicitProp`, as `$mi` reads), given the adapter the parent
 * needs, if any (a `<math>` adapts to a `<text>`).
 *
 * Only an input made by a reference (a shadow) is read this way: one
 * written in such a tag is an error at load (`doenet-e0100`). A tag that
 * shows its children (a `<p>`, a `<label>`) takes the input itself, which a
 * reference to a wrapper holding it shows there, linked (REF-1a). Nor an
 * input whose value is an array (a `<choiceInput>`'s `selectedValues`),
 * which has no one component type.
 *
 * Returns the child group the value is matched to, or `undefined` when it
 * is not done.
 */
async function substituteValueOfReferencedInput({
    core,
    parent,
    childInd,
}: {
    core: Core;
    parent: any;
    childInd: number;
}): Promise<string | undefined> {
    const child = parent.activeChildren[childInd];
    if (
        typeof child !== "object" ||
        child === null ||
        child.componentIdx === undefined ||
        !child.shadows ||
        parent.constructor.renderChildren
    ) {
        return undefined;
    }
    // a wrapper of one stands for its component (COLL-3); a wrapper of
    // several is content, read as is (`<text>$g</text>` of a group holding
    // an input and more stays the type mismatch it was). What it holds is
    // its active replacements: those past `replacementsToWithhold` are
    // withheld, not held (a `<conditionalContent>` in the group whose
    // condition has turned false again)
    const composite = child.replacementOf;
    const replacements: any[] = composite?.replacements ?? [];
    const active =
        composite?.replacementsToWithhold > 0
            ? replacements.slice(
                  0,
                  replacements.length - composite.replacementsToWithhold,
              )
            : replacements;
    const held = active.filter((replacement: any) =>
        typeof replacement === "string"
            ? replacement.trim() !== ""
            : replacement.componentType !== "setup" &&
              replacement.componentType !== "_repeatSetup",
    );
    if (held.length !== 1) {
        return undefined;
    }
    // Nor may a wrapper that composite is in (as the reference makes them
    // in `parent`) hold several: a group of one group of one input stands
    // for the input, but a group holding a group of one input and a
    // `<math>` is a wrapper of several, content, as it is with the input
    // written in it directly. A collection is not a wrapper: each
    // iteration of `$r` is read on its own.
    for (
        let outer = composite?.replacementOf;
        outer && outer.parentIdx === parent.componentIdx;
        outer = outer.replacementOf
    ) {
        if (isWrapperOfSeveral(outer)) {
            return undefined;
        }
    }
    const componentInfoObjects = core.componentInfoObjects;
    const isInput =
        INPUTS_NOT_ON_INPUT.includes(child.componentType) ||
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: child.componentType,
            baseComponentType: "_input",
        });
    const variable = child.constructor.variableForImplicitProp;
    if (!isInput || typeof variable !== "string") {
        return undefined;
    }
    const description =
        componentInfoObjects.publicStateVariableInfo[child.componentType]
            ?.stateVariableDescriptions[variable];
    // a `<slider>`'s `value` is of its `type`, decided when the document
    // loads (`doenetAttributes.propertyTypes`, TYPE, D45)
    const valueType =
        description?.createComponentOfType ??
        child.doenetAttributes?.propertyTypes?.[variable];
    if (!description || description.isArray || typeof valueType !== "string") {
        return undefined;
    }
    const result = findChildGroup({
        core,
        childType: valueType,
        parentClass: parent.constructor,
    });
    if (!result.success) {
        return undefined;
    }
    await substituteAdapter({
        core,
        parent,
        childInd,
        valueAdapter: { variable, componentType: valueType },
    });
    if (result.adapterIndUsed !== undefined) {
        await substituteAdapter({
            core,
            parent,
            childInd,
            adapterIndUsed: result.adapterIndUsed,
        });
    }
    return result.group;
}

/**
 * Try to match `childType` directly against `parentClass`'s child
 * groups; if no match, walk the child class's adapter list and try
 * each adapter component type in turn; finally retry with
 * `afterAdapters: true` for groups that opt into late matching.
 * Returns the matching `group` and (if applicable) `adapterIndUsed`.
 */
export function findChildGroup({
    core,
    childType,
    parentClass,
}: {
    core: Core;
    childType: string;
    parentClass: any;
}): {
    success: boolean;
    group?: string;
    adapterIndUsed?: number;
} {
    let result = findChildGroupNoAdapters({
        core,
        componentType: childType,
        parentClass,
    });

    if (result.success) {
        return result;
    } else if (childType === "string") {
        return { success: false };
    }

    // check if can match with adapters
    let childClass = core.componentInfoObjects.allComponentClasses[childType];

    // if didn't match child, attempt to match with child's adapters
    let numAdapters = childClass.numAdapters;

    for (let n = 0; n < numAdapters; n++) {
        let adapterComponentType = childClass.getAdapterComponentType(
            n,
            core.componentInfoObjects.publicStateVariableInfo,
        );

        result = findChildGroupNoAdapters({
            core,
            componentType: adapterComponentType,
            parentClass,
        });

        if (result.success) {
            (result as any).adapterIndUsed = n;
            return result;
        }
    }

    // lastly try to match with afterAdapters set to true
    return findChildGroupNoAdapters({
        core,
        componentType: childType,
        parentClass,
        afterAdapters: true,
    });
}

/**
 * The child group of `parentClass` that names a type of list component that
 * `componentType` is (`componentTypes: ["numberList"]`), so takes such a
 * list whole rather than its entries; `undefined` when there is none.
 */
function findChildGroupNamingListType({
    core,
    componentType,
    parentClass,
}: {
    core: Core;
    componentType: string;
    parentClass: any;
}): string | undefined {
    for (const group of parentClass.childGroups) {
        for (const typeFromGroup of group.componentTypes) {
            if (
                core.componentInfoObjects.allComponentClasses[typeFromGroup]
                    ?.listEntryComponentType !== undefined &&
                core.componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: componentType,
                    baseComponentType: typeFromGroup,
                })
            ) {
                return group.group;
            }
        }
    }
    return undefined;
}

/**
 * Find the child group of `parentClass` that takes the entries of a list
 * component, each of `entryType`. An entry is matched as its own type, or
 * as the type of one of its adapters, as `findChildGroup` matches a
 * component; no adapter component is made, and the entry instead presents as
 * the adapter's type and reads `adapterVariable` as its `value`.
 */
export function findChildGroupForListEntries({
    core,
    entryType,
    parentClass,
}: {
    core: Core;
    entryType: string;
    parentClass: any;
}): {
    success: boolean;
    group?: string;
    componentType?: string;
    adapterVariable?: string;
} {
    let result = findChildGroupNoAdapters({
        core,
        componentType: entryType,
        parentClass,
    });
    if (result.success) {
        return { ...result, componentType: entryType };
    }

    const entryClass = core.componentInfoObjects.allComponentClasses[entryType];

    for (let n = 0; n < entryClass.numAdapters; n++) {
        const adapter = entryClass.adapters[n];
        if (
            typeof adapter !== "string" &&
            adapter.substituteForPrimaryStateVariable
        ) {
            continue;
        }
        const adapterType = entryClass.getAdapterComponentType(
            n,
            core.componentInfoObjects.publicStateVariableInfo,
        );
        result = findChildGroupNoAdapters({
            core,
            componentType: adapterType,
            parentClass,
        });
        if (result.success) {
            return {
                ...result,
                componentType: adapterType,
                adapterVariable:
                    typeof adapter === "string"
                        ? adapter
                        : adapter.stateVariable,
            };
        }
    }

    result = findChildGroupNoAdapters({
        core,
        componentType: entryType,
        parentClass,
        afterAdapters: true,
    });
    if (result.success) {
        return { ...result, componentType: entryType };
    }

    return { success: false };
}

export function findChildGroupNoAdapters({
    core,
    componentType,
    parentClass,
    afterAdapters = false,
}: {
    core: Core;
    componentType: string;
    parentClass: any;
    afterAdapters?: boolean;
}): { success: boolean; group?: string } {
    if (parentClass.childGroupOfComponentType[componentType]) {
        return {
            success: true,
            group: parentClass.childGroupOfComponentType[componentType],
        };
    }

    for (let group of parentClass.childGroups) {
        for (let typeFromGroup of group.componentTypes) {
            if (
                core.componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: componentType,
                    baseComponentType: typeFromGroup,
                })
            ) {
                if (group.matchAfterAdapters && !afterAdapters) {
                    continue;
                }
                // don't match composites to the base component
                // so that they will expand
                if (!(
                    typeFromGroup === "_base" &&
                    core.componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: componentType,
                        baseComponentType: "_composite",
                    })
                )) {
                    parentClass.childGroupOfComponentType[componentType] =
                        group.group;

                    return {
                        success: true,
                        group: group.group,
                    };
                }
            }
        }
    }

    return { success: false };
}

/**
 * Compute which entries of `component.activeChildren` should actually
 * be passed to the renderer. Honors `numChildrenToRender`,
 * `childIndicesToRender`, per-child `hidden`, and propagates
 * `hidden` from any composite that produced a primitive child.
 */
export async function returnActiveChildrenIndicesToRender({
    core,
    component,
}: {
    core: Core;
    component: any;
}): Promise<number[]> {
    let indicesToRender: number[] = [];
    let numChildrenToRender = Infinity;
    if ("numChildrenToRender" in component.state) {
        numChildrenToRender = await component.stateValues.numChildrenToRender;
    }
    let childIndicesToRender: number[] | null = null;
    if ("childIndicesToRender" in component.state) {
        childIndicesToRender = await component.stateValues.childIndicesToRender;
        if (
            childIndicesToRender &&
            component.activeChildren.some(isListComponent)
        ) {
            childIndicesToRender = await activeIndicesOfExpandedChildren({
                component,
                expandedIndices: childIndicesToRender,
            });
        }
    }

    for (let [ind, child] of component.activeChildren.entries() as Iterable<
        [number, any]
    >) {
        if (ind >= numChildrenToRender) {
            break;
        }

        if (childIndicesToRender && !childIndicesToRender.includes(ind)) {
            continue;
        }

        if (typeof child === "object") {
            if (!(await child.stateValues.hidden)) {
                indicesToRender.push(ind);
            }
        } else {
            // if have a primitive,
            // will be hidden if a composite source is hidden
            let hidden = false;
            if (component.compositeReplacementActiveRange) {
                for (let compositeInfo of component.compositeReplacementActiveRange) {
                    let composite =
                        core._components[compositeInfo.compositeIdx];
                    if (await composite.stateValues.hidden) {
                        if (
                            compositeInfo.firstInd <= ind &&
                            compositeInfo.lastInd >= ind
                        ) {
                            hidden = true;
                            break;
                        }
                    }
                }
            }
            if (!hidden) {
                indicesToRender.push(ind);
            }
        }
    }

    return indicesToRender;
}

/**
 * The positions among `component.activeChildren` of the children at
 * `expandedIndices`, which count each list component among them as its
 * entries, as a child dependency presents them (`expandListChildren`). A
 * `childIndicesToRender` computed from a child dependency is in those
 * positions. A list is included if any of its entries is, and a list with
 * no entries is included, so that it is drawn as nothing at all, as a
 * composite with no replacements is.
 */
async function activeIndicesOfExpandedChildren({
    component,
    expandedIndices,
}: {
    component: any;
    expandedIndices: number[];
}): Promise<number[]> {
    const expanded = new Set(expandedIndices);
    const activeIndices: number[] = [];
    let expandedInd = 0;
    for (let [ind, child] of component.activeChildren.entries() as Iterable<
        [number, any]
    >) {
        let span = 1;
        if (isListComponent(child)) {
            span = await child.stateValues.numEntries;
            if (
                span === 0 &&
                (listIsReferenced(child)
                    ? compositesParametersOf(component).mustHaveAReplacement
                    : listIsWrittenInBrackets(component, child))
            ) {
                // the blank child of `ChildDependency.listMustHaveAnEntry`
                span = 1;
            }
        }
        if (span === 0) {
            activeIndices.push(ind);
        }
        for (let i = 0; i < span; i++) {
            if (expanded.has(expandedInd + i)) {
                activeIndices.push(ind);
                break;
            }
        }
        expandedInd += span;
    }
    return activeIndices;
}

function isListComponent(child: any): boolean {
    return (
        typeof child === "object" &&
        child?.constructor?.listEntryComponentType !== undefined
    );
}

/**
 * Replace `parent.activeChildren[childInd]` with the adapter selected
 * by `adapterIndUsed`, creating the adapter component if it doesn't
 * already exist or doesn't match the desired component type. With
 * `valueAdapter` instead, the adapter is a component of `valueAdapter.componentType`
 * shadowing the child's `valueAdapter.variable`, its value
 * (`substituteValueOfReferencedInput`).
 * Updates `allChildren` and `allChildrenOrdered` to reflect the swap
 * (the adapter is placed immediately after the original child in the
 * order so counters stay stable).
 */
export async function substituteAdapter({
    core,
    parent,
    childInd,
    adapterIndUsed,
    valueAdapter,
}: {
    core: Core;
    parent: any;
    childInd: number;
    adapterIndUsed?: number;
    valueAdapter?: { variable: string; componentType: string };
}): Promise<void> {
    let originalChild = parent.activeChildren[childInd];

    let newSerializedChild: any;
    if (originalChild.componentIdx != undefined) {
        newSerializedChild =
            valueAdapter !== undefined
                ? valueAdapterOf(originalChild, valueAdapter)
                : originalChild.getAdapter(adapterIndUsed);
        newSerializedChild.componentIdx = core._components.length;
        // An adapter is built here, at run time, long after the walk that
        // gives every component the document builds an identifier derived
        // from where it sits in it. Without an id of its own it falls back to
        // its build index, which moves whenever anything ahead of it does --
        // and an adapter does hold a reader's work. A `<boolean>` written in
        // a `<graph>` is adapted to a `<text>`, and a `<text>` in a graph is
        // dragged by the reader; its `anchor` is theirs, is saved, and under
        // a build index came back on nothing at all after an edit above it
        // (Doenet/DoenetML#1944).
        //
        // What identifies an adapter is the component it adapts and which of
        // that component's adapters was used -- both of which a rebuild
        // reproduces, because the adapted component is itself keyed by the
        // document. `@@adapt<n>` cannot collide with a document-derived path:
        // an attribute segment is `@<name>`, and the only other `@@` form is
        // a reference path's index, whose segment is digits and dots.
        // (a value's, `valueAdapter`, is `@@value`)
        newSerializedChild.stateId =
            valueAdapter !== undefined
                ? `${originalChild.stateId}@@value`
                : `${originalChild.stateId}@@adapt${adapterIndUsed}`;
        // An adapter of a missing component is missing too (D37): what a
        // `<p>` draws of a missing `<point>` is its missing `<coords>`.
        if (originalChild.isMissing) {
            newSerializedChild.doenetAttributes = {
                ...newSerializedChild.doenetAttributes,
                missing: true,
            };
        } else if (originalChild.canBecomeMissing) {
            // and missing while it is, for one that can be missing for a
            // while (`<number>$l[$i]</number>`, D40)
            newSerializedChild.doenetAttributes = {
                ...newSerializedChild.doenetAttributes,
                missingWhileAdaptedMissing: true,
            };
        }
        core._components[core._components.length] = undefined;
    } else {
        // XXX: how does this work with the new componentIdx approach?

        // child isn't a component, just an object with a componentType
        // Create an object that is just the componentType of the adapter
        newSerializedChild = {
            componentType: core.componentInfoObjects.allComponentClasses[
                originalChild.componentType
            ].getAdapterComponentType(
                adapterIndUsed!,
                core.componentInfoObjects.publicStateVariableInfo,
            ),
            placeholderInd: originalChild.placeholderInd + "adapt",
        };
    }

    let adapter = originalChild.adapterUsed;

    if (
        adapter === undefined ||
        adapter.componentType !== newSerializedChild.componentType
    ) {
        if (originalChild.componentIdx != undefined) {
            newSerializedChild.adaptedFrom = originalChild.componentIdx;
            assignDoenetMLRange(
                [newSerializedChild],
                originalChild.position,
                originalChild.sourceDoc,
            );
            let newChildrenResult = await createIsolatedComponents({
                core,
                serializedComponents: [newSerializedChild],
                shadow: true,
                ancestors: originalChild.ancestors,
            });

            adapter = newChildrenResult.components[0];
        } else {
            // XXX: how does this work with the new componentIdx approach?

            // didn't have a component for the original child, just a componentType
            // Adapter will also just be the componentType returned from childmatches
            newSerializedChild.adaptedFrom = originalChild;
            adapter = newSerializedChild;
        }
    }

    // Replace originalChild with its adapter in activeChildren
    parent.activeChildren.splice(childInd, 1, adapter);

    // TODO: if originalChild is a placeholder, we lose track of it
    // (other than through adaptedFrom of adapted)
    // once we splice it out of activeChildren.  Is that a problem?

    // Update allChildren to show that originalChild is no longer active
    // and that adapter is now an active child
    if (originalChild.componentIdx != undefined) {
        // ignore placeholder active children
        delete parent.allChildren[originalChild.componentIdx]
            .activeChildrenIndex;
        parent.allChildren[adapter.componentIdx] = {
            activeChildrenIndex: childInd,
            component: adapter,
        };
    }

    // find index of originalChild in allChildrenOrdered
    // and place adapter immediately afterward
    if (originalChild.componentIdx != undefined) {
        let originalInd = parent.allChildrenOrdered.indexOf(
            originalChild.componentIdx,
        );
        parent.allChildrenOrdered.splice(
            originalInd + 1,
            0,
            adapter.componentIdx,
        );
    } else {
        // adapter of placeholder
        let originalInd = parent.allChildrenOrdered.indexOf(
            originalChild.placeholderInd,
        );
        parent.allChildrenOrdered.splice(
            originalInd + 1,
            0,
            adapter.placeholderInd,
        );
    }
}

/**
 * The serialized component of `valueAdapter.componentType` shadowing the
 * `valueAdapter.variable` of `input`, made as an adapter is (`getAdapter`), with
 * the state variables that the input's own adapter of that variable shadows,
 * if it has one (a `<mathInput>`'s display settings).
 */
function valueAdapterOf(
    input: any,
    valueAdapter: { variable: string; componentType: string },
) {
    const ownAdapter = (input.constructor.adapters ?? []).find(
        (adapter: any) =>
            typeof adapter !== "string" &&
            adapter.stateVariable === valueAdapter.variable &&
            adapter.componentType === undefined,
    );
    return {
        type: "serialized",
        componentType: valueAdapter.componentType,
        attribute: {},
        children: [],
        doenetAttributes: [],
        downstreamDependencies: {
            [input.componentIdx]: [
                {
                    dependencyType: "adapter",
                    adapterVariable: valueAdapter.variable,
                    adapterTargetIdentity: {
                        componentIdx: input.componentIdx,
                        componentType: input.componentType,
                    },
                    stateVariablesToShadow: ownAdapter?.stateVariablesToShadow,
                },
            ],
        },
    } as any;
}

/**
 * Whether `child` of `parent` is a reference left unexpanded (a `_copy`) to
 * a component `parent` would take, as itself or through an adapter, so that
 * it is unmatched only because it was not expanded: in a component in
 * error, which is not expanded (`Core`, at the end of the load).
 */
export function unexpandedReferenceWouldFit({
    core,
    parent,
    child,
}: {
    core: Core;
    parent: any;
    child: any;
}): boolean {
    if (typeof child !== "object" || child.componentType !== "_copy") {
        return false;
    }
    const ref = child.refResolution;
    if (!ref || !(ref.nodeIdx >= 0) || (ref.unresolvedPath?.length ?? 0) > 0) {
        return false;
    }
    const targetType: unknown = core._components[ref.nodeIdx]?.componentType;
    if (
        typeof targetType !== "string" ||
        core.componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: targetType,
            baseComponentType: "_composite",
        })
    ) {
        return false;
    }
    return findChildGroup({
        core,
        childType: targetType,
        parentClass: parent.constructor,
    }).success;
}

/**
 * Where the first of `children` that is written somewhere is, for a
 * `doenet-w0107` on the `<document>`, written nowhere or around everything.
 */
function firstWritten(
    children: any[],
): { position?: any; sourceDoc?: number } | undefined {
    const child = children.find(
        (child) => typeof child === "object" && child?.position,
    );
    return child
        ? { position: child.position, sourceDoc: child.sourceDoc }
        : undefined;
}
