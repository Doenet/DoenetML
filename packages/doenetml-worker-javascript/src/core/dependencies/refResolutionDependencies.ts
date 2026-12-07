/**
 * Dependency subclasses that resolve string-style component references
 * (e.g. `<copy target="…">`) and the attribute-ref machinery used by
 * those references.
 */

import { Dependency, inErrorAtLoad } from "./Dependency";
import { showsOneThing } from "../../utils/numItems";
import { codedDiagnostic } from "../../utils/diagnostics";
import {
    branchCanChange,
    canChange,
    caseShownCanChange,
    changeContext,
    numReplacementsCanChange,
    pathHasIndexThatCanChange,
} from "../../utils/decidedByDoenetML";
import {
    doenetMLArgumentsForReference,
    doenetMLDollarsForReference,
    doenetMLReferenceAsWritten,
} from "../../utils/sourceLocation";
import { listEntryAtResolverNode } from "../listEntryResolverNodes";
import { listEntryTargetOfResolution } from "../listEntryTargets";
import { refResolutionAt } from "../../utils/referenceSlot";
import {
    holderReference,
    instanceKindOf,
    referencedIndexable,
} from "../../utils/indexInstances";

/**
 * The same path with every index emptied.
 *
 * A path that has been through `resolveComponentsInPathIndices` holds only
 * strings in its indices; one that has not holds the components the author
 * wrote between the brackets. The second kind must not be handed on as a
 * resolution result: it ends up in `compositeReplacementRange`, which
 * `childDependencies.ts` round-trips through `JSON.stringify`, and a live
 * component is circular.
 */
function dropPathIndices(path: any[]): any[] {
    return path.map((pathPart) => ({ ...pathPart, index: [] }));
}

/**
 * The unresolved path a reference reads, `unresolvedPath` as the resolver
 * gives it: for a field of an `<answer>`'s record of responses
 * (`$a.submittedResponses.mi`, D84), decided when the document loaded to be
 * the answer's field slot `responseSlot` (`responseRecordAtLoad.ts`), the
 * path to that slot (`_submittedResponseFields[k]`), which the answer reads
 * by resolving the field's path from itself.
 */
function responseSlotPath(refResolution: any, unresolvedPath: any) {
    const slot = refResolution?.responseSlot as
        { record: string; variable: string; slot: number } | undefined;
    if (
        !slot ||
        !Array.isArray(unresolvedPath) ||
        unresolvedPath[0]?.name !== slot.record
    ) {
        return unresolvedPath;
    }
    return [
        {
            ...unresolvedPath[0],
            name: slot.variable,
            index: [{ value: [String(slot.slot)] }],
        },
    ];
}

/**
 * Whether `component`, written between the brackets of a reference's path,
 * gives the index: an `integer`, or a value reference presenting as one
 * (`$i` of `$l[$i]`, `utils/dast/valueReferences.ts`).
 */
function isIndexComponent(component: any): boolean {
    return (
        component.componentType === "integer" ||
        (component.componentType === "_ref" &&
            component.presentedComponentType === "integer")
    );
}

/**
 * The index that `component` (see `isIndexComponent`) gives when its
 * `value` is `value`, as the literal string the resolver takes. A value
 * reference reads its referent's number as it is, so it is rounded here,
 * as the `integer` a copy would have made from it rounds.
 */
function indexFromValue(component: any, value: any): string {
    return (
        component.componentType === "_ref" ? Math.round(value) : value
    ).toString();
}

export class RefResolutionIndexDependencies extends Dependency {
    static dependencyType = "refResolutionIndexDependencies";

    setUpParameters() {
        if (this.definition.compositeIdx != undefined) {
            this.compositeIdx = this.definition.compositeIdx;
            this.specifiedComponentName = this.compositeIdx;
        } else {
            this.compositeIdx = this.upstreamComponentIdx;
        }

        // the reference of an attribute's slot, or the component's own
        this.slot = this.definition.slot;

        this.missingComponentBlockers = [];
    }

    /**
     * The reference this dependency resolves on `component`: its slot's
     * (`refResolutionAt`), or the component's own.
     */
    refResolutionOf(component: any) {
        return refResolutionAt(component, this.slot);
    }

    async determineDownstreamComponents() {
        this.compositeReplacementDependencies = [];

        let composite = this.dependencyHandler._components[this.compositeIdx];

        if (!composite) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.compositeIdx,
            );
            this.missingComponentBlockers.push(this.compositeIdx);

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        this.componentList = [];

        const gatherResult = await this.gatherComponentsInPath(
            this.refResolutionOf(composite).originalPath,
        );

        if (gatherResult.success) {
            this.componentList = gatherResult.componentList;
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        } else {
            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }
    }

    // Iterate through the index of all parts of `originalPath`.
    // If encounter unexpanded composites, set up resolve blockers
    // so that this dependency will be resolved again once the composites are expanded.
    // Otherwise, gather all the component indices of the index components (`isIndexComponent`) into `componentList`.
    // If encountered unexpanded composites, return
    // - success: false
    // If successfully found all index components return
    // - success: true,
    // - componentList: a list of the component indices of the index components found in the unresolved path
    //
    // An index that did not come out as a single index component is simply left
    // out of `componentList`. It used to throw, which blanked the document
    // (#1917): the index of a component that had already been turned into an
    // `_error` is not an integer, so an ordinary authoring slip -- a mistyped
    // attribute on an `<indexOf>` -- took down the page and the diagnostic about
    // that slip with it. `resolveComponentsInPathIndices` sees the same component
    // and is the single place that decides the reference is dead, so there is
    // nothing to report from here.
    async gatherComponentsInPath(originalPath: any) {
        const componentList = [];
        let foundUnexpanded = false;
        for (const path_part of originalPath) {
            for (const index_part of path_part.index) {
                if (typeof index_part.value[0] !== "string") {
                    let indexComponent = index_part.value[0];

                    const haveComposite =
                        this.dependencyHandler.componentInfoObjects.isCompositeComponent(
                            {
                                componentType: indexComponent.componentType,
                                includeNonStandard: true,
                            },
                        );

                    if (haveComposite) {
                        if (!indexComponent.isExpanded) {
                            await this.addBlockerForUnexpandedComposite(
                                indexComponent,
                            );

                            foundUnexpanded = true;
                        } else {
                            this.addUpdateTriggersForCompositeReplacements([
                                indexComponent.componentIdx,
                            ]);
                            this.compositeReplacementDependencies.push(
                                indexComponent.componentIdx,
                            );

                            if (indexComponent.replacements.length !== 1) {
                                continue;
                            }
                            indexComponent = indexComponent.replacements[0];
                        }
                    }

                    if (!foundUnexpanded && !isIndexComponent(indexComponent)) {
                        continue;
                    }

                    componentList.push(indexComponent.componentIdx);
                }
            }
        }

        if (foundUnexpanded) {
            return { success: false };
        } else {
            return {
                success: true,
                componentList,
            };
        }
    }

    async getValue({ consumeChanges = true } = {}) {
        const result = await super.getValue({ consumeChanges });

        result.value = this.componentList;

        // since value was not determined using actual `downstreamComponentIndices`
        // we need to manually mark it as changed each time it is computed.
        result.changes.componentIdentitiesChanged = true;

        return result;
    }

    deleteFromUpdateTriggers() {
        for (const componentIdx of this.missingComponentBlockers) {
            this.deleteUpdateTriggerForMissingComponent(componentIdx);
        }

        this.deleteUpdateTriggersForCompositeReplacements(
            this.compositeReplacementDependencies,
        );
    }
}

/**
 * The number of instances an expanded `composite` has, i.e., of its
 * replacements an index counts (all but blank strings) that it has not
 * withheld.
 */
function numInstances(composite: any): number {
    const counted = (composite.replacements ?? []).filter(
        (replacement: any) =>
            typeof replacement !== "string" || replacement.trim() !== "",
    ).length;
    return Math.max(0, counted - (composite.replacementsToWithhold ?? 0));
}

/**
 * Whether `replacement` is one of the replacements `composite` withholds
 * now (`replacementsToWithhold`, the last ones).
 */
function isWithheldReplacement(composite: any, replacement: any): boolean {
    const replacements: any[] = composite.replacements ?? [];
    const position = replacements.indexOf(replacement);
    return (
        position >= 0 &&
        position >=
            replacements.length - (composite.replacementsToWithhold ?? 0)
    );
}

/**
 * The component `component` is a copy of, through the copies on the way
 * (`shadows`), or `component` itself: a repeat reached through a reference
 * to the group holding it (`<group name="g">$g2</group>`) is a copy, whose
 * attributes shadow the original's, so whether its number of iterations can
 * change is asked of the original (#2520 item 3).
 */
function shadowedOriginal(component: any, components: Record<number, any>) {
    const seen = new Set<number>();
    let current = component;
    while (
        current?.shadows &&
        current.shadows.propVariable === undefined &&
        !seen.has(current.componentIdx)
    ) {
        seen.add(current.componentIdx);
        const next = components[current.shadows.componentIdx];
        if (!next) {
            break;
        }
        current = next;
    }
    return current;
}

/**
 * The name an author gave `component`, or `undefined` if it has none. The
 * names the parser makes up for compatibility start with `_`.
 */
function authoredName(component: any): string | undefined {
    const name = component?.attributes?.name?.primitive?.value;
    return typeof name === "string" && name !== "" && !name.startsWith("_")
        ? name
        : undefined;
}

/**
 * What the `<group>` an index selected a child of was written as, given the
 * type of the component that made it (`_instanceOf`, see
 * `utils/indexInstances.ts`): an `iteration` of a repeat, a `pick` of a
 * select, the `case` a `<conditionalContent>` shows, or a `group` written as
 * one. (Only a repeat, a select and a `<conditionalContent>` make such a
 * group.)
 */
function containerKind(instanceOf: string | undefined): string {
    if (instanceOf === "conditionalContent") {
        return "case";
    }
    const kind = instanceKindOf(instanceOf);
    return kind === "iteration" || kind === "pick" ? kind : "group";
}

/**
 * A dependency that attempts to resolve the `originalPath` of a `refResolution` on a composite component.
 *
 * If `refResolution.nodeIdx` has any composite descendants
 * or any indices of the path have composites, these composites are first expanded.
 * Then, the `originalPath` path is resolved from the first of the candidate origins that
 * `originsToResolveFrom` yields (normally the first node of `refResolution.nodesInResolvedPath`);
 * `nodeIdx` is updated to the matched component, and `unresolvedPath` is updated to any remaining unresolved path.
 *
 * If an index is encountered (which halts the rust resolver), then
 * - if the current `nodeIdx` is a composite, then `nodeIdx` is set to the corresponding replacement of the composite
 *   and the algorithm recurses
 * - else, the algorithm terminates with the current `nodeIdx` and `unresolvedPath`.
 *
 * The dependency value returned is
 * - extendIdx: the resulting `nodeIdx`
 * - unresolvedPath: any remaining `unresolvedPath`
 * - originalPath: the original path
 */
export class RefResolutionDependency extends Dependency {
    static dependencyType = "refResolution";

    setUpParameters() {
        if (this.definition.compositeIdx != undefined) {
            this.compositeIdx = this.definition.compositeIdx;
            this.specifiedComponentName = this.compositeIdx;
        } else {
            this.compositeIdx = this.upstreamComponentIdx;
        }

        this.indexDependencyValues = this.definition.indexDependencyValues;
        // the reference of an attribute's slot, or the component's own
        this.slot = this.definition.slot;

        this.missingComponentBlockers = [];
    }

    /**
     * The origins to re-resolve `composite`'s reference from, best first.
     *
     * A reference is normally re-resolved from where it now sits, which is what lets a
     * copied reference find a copied referent: every iteration of a `<repeat>` supplies
     * its own `valueName`, so the copy of `$i` in each iteration must resolve against
     * that iteration and not the template.
     *
     * A copy can also land where the name it references is not in scope at all, though.
     * `$r[3]` on `<repeat name="r" valueName="i"><number>$i</number></repeat>` copies
     * the `<number>` and the `$i` inside it to wherever the reference appears, and `i`
     * lives inside the repeat, invisible from there. Such a copy shadows the component
     * it was copied from, and still refers to whatever that one refers to, so fall back
     * on resolving the reference where the shadowed component sits.
     *
     * A shadowing copy is a structural duplicate of what it shadows: its `refResolution`
     * is serialized from the shadowed component's, so the two carry the same reference —
     * the same path resolved from a different place — which is what makes their origins
     * interchangeable candidates. That is why the walk stops at the first link with no
     * `refResolution` of its own: a component whose reference did not come from the one
     * it shadows says nothing about where this reference should resolve.
     */
    *originsToResolveFrom(composite: any): Generator<number> {
        // Guards against a cycle in the `shadows` chain, so the walk terminates even if
        // the chain does not.
        const visitedSources = new Set<number>();
        // Two components in the chain can share an origin; resolving from the same place
        // a second time would only repeat the same failure.
        const yieldedOrigins = new Set<number>();

        let source = composite;

        while (
            this.refResolutionOf(source) &&
            !visitedSources.has(source.componentIdx)
        ) {
            visitedSources.add(source.componentIdx);

            const origin = this.refResolutionOf(source).nodesInResolvedPath[0];

            if (origin != undefined && !yieldedOrigins.has(origin)) {
                yieldedOrigins.add(origin);
                yield origin;
            }

            // A component that shadows nothing, or whose source is gone, ends the chain.
            source =
                this.dependencyHandler._components[
                    source.shadows?.componentIdx
                ];
        }
    }

    /**
     * Whether `resolution` landed on the reference itself or on a component containing it.
     *
     * A reference can legitimately point at its own container — `$P` inside `P`'s label
     * is how a label says "my own value" — so such a resolution is used when it is the
     * only one on offer. It is not what a *copy* wants, though. A composite that names
     * the item it creates, as `<repeat valueName="i">` does, hands that name to the copy
     * itself, so a `$i` that the copied content already carried now finds the copy rather
     * than what it named in the original. Preferring a candidate origin that resolves
     * outside the reference keeps the copied `$i` pointing where the original one did.
     */
    resolvesIntoOwnAncestry(composite: any, resolution: any) {
        const nodeIdx = resolution.nodeIdx;

        return (
            nodeIdx === composite.componentIdx ||
            (composite.ancestors?.some(
                (ancestor: any) => ancestor.componentIdx === nodeIdx,
            ) ??
                false)
        );
    }

    /**
     * The reference this dependency resolves on `component`: its slot's
     * (`refResolutionAt`), or the component's own.
     */
    refResolutionOf(component: any) {
        return refResolutionAt(component, this.slot);
    }

    /**
     * Whether an index of the reference on `composite`, as written, can
     * change (`$r[$k]` with `k` an input), so an index that names nothing
     * is an info rather than a warning (DIAG-2).
     */
    indexFromValue(composite: any): boolean {
        const originalPath = this.refResolutionOf(composite)?.originalPath;
        const ctx = changeContext(this.dependencyHandler.core);
        return (
            pathHasIndexThatCanChange(originalPath, ctx) ||
            this.indexFromIterationThatCanGo(originalPath, ctx)
        );
    }

    /**
     * Whether an index in `path` is read from an index or value name of a
     * repeat whose number of iterations can change (`$s[$i]` in
     * `<repeatForSequence to="$mi" indexName="i">`). Within an iteration
     * `i` is fixed, but whether the iteration is there follows the value,
     * so what the index names in it is value-driven too (DIAG-2): an info
     * that goes with the iteration, as a reload without it shows none
     * (DIAG-6).
     */
    indexFromIterationThatCanGo(path: any, ctx: any): boolean {
        const components = this.dependencyHandler._components;
        return (path ?? []).some((part: any) =>
            (part?.index ?? []).some((indexPart: any) =>
                (indexPart?.value ?? []).some((value: any) => {
                    if (typeof value === "string") {
                        return false;
                    }
                    const seen = new Set<number>();
                    let current: any = components[value?.componentIdx];
                    while (current && !seen.has(current.componentIdx)) {
                        seen.add(current.componentIdx);
                        if (
                            current.componentType === "repeat" ||
                            current.componentType === "repeatForSequence"
                        ) {
                            return numReplacementsCanChange(current, ctx);
                        }
                        current =
                            current.replacementOf ??
                            (current.parentIdx == undefined
                                ? undefined
                                : components[current.parentIdx]);
                    }
                    return false;
                }),
            ),
        );
    }

    /**
     * The condition of `composite` that the index of its reference names
     * nothing now, one per slot.
     */
    indexNamesNothingCondition(): string {
        return `refIndexNamesNothing:${this.slot ? `${this.slot.attributeName}[${this.slot.index}]` : ""}`;
    }

    /**
     * Report that `reference`, whose index comes from a value, names nothing
     * now (`doenet-w0104` at info level), as a condition of `composite`
     * that lasts while it does: the reference is resolved again when the
     * index changes, which withdraws it ({@link withdrawIndexNamesNothing})
     * or reports it again (B33, DIAG-2).
     */
    reportIndexNamesNothing(composite: any, reference: string) {
        if (inErrorAtLoad(composite)) {
            // a tag in error at load reports that error alone (DIAG-5)
            return;
        }
        this.dependencyHandler.core.diagnosticsManager.setConditionDiagnostics(
            composite.componentIdx,
            this.indexNamesNothingCondition(),
            [
                codedDiagnostic({
                    type: "info",
                    code: "doenet-w0104",
                    args: { reference },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
            ],
        );
    }

    /**
     * Report `diagnostic`, a warning that the reference on `composite`
     * names nothing: as it is, and kept, when it is decided by the DoenetML
     * (`decidedByDoenetML`); otherwise, as an info, as the condition of
     * `composite` that {@link reportIndexNamesNothing} reports, which the
     * reference decides again when what it goes through changes, so it
     * lasts while the reference names nothing (DIAG-2, B33). A reload, which
     * resolves the reference once, then reports the same (DIAG-6, #2506).
     */
    reportNamesNothing(
        composite: any,
        diagnostic: ReturnType<typeof codedDiagnostic>,
        decidedByDoenetML: boolean,
    ) {
        if (inErrorAtLoad(composite)) {
            // a tag in error at load reports that error alone (DIAG-5)
            return;
        }
        if (decidedByDoenetML) {
            this.dependencyHandler.core.addDiagnostic(diagnostic);
            return;
        }
        this.dependencyHandler.core.diagnosticsManager.setConditionDiagnostics(
            composite.componentIdx,
            this.indexNamesNothingCondition(),
            [{ ...diagnostic, type: "info" }],
        );
    }

    /** Withdraw what {@link reportIndexNamesNothing} reported. */
    withdrawIndexNamesNothing(composite: any) {
        this.dependencyHandler.core.diagnosticsManager.setConditionDiagnostics(
            composite.componentIdx,
            this.indexNamesNothingCondition(),
            [],
        );
    }

    /**
     * Wait for the `_copy` children that fill the list at `listIdx`
     * (`listCopiesOf`) to expand, and update when they change. Returns
     * `false` if one has not expanded yet (a blocker was added).
     *
     * Not the `_copy` `composite` belongs to, or one holding it: a list that
     * copies itself (`<mathList name="c" copy="$c"/>`) would wait on itself,
     * where it should report the cycle.
     */
    async waitForListCopies(listIdx: number, composite: any) {
        const listCopies = listCopiesOf(
            this.dependencyHandler._components[listIdx],
        ).filter(
            (copy) =>
                copy.componentIdx !== composite.componentIdx &&
                !composite.ancestors?.some(
                    (ancestor: any) =>
                        ancestor.componentIdx === copy.componentIdx,
                ),
        );
        const unexpandedListCopy = listCopies.find((copy) => !copy.isExpanded);
        if (unexpandedListCopy) {
            await this.addBlockerForUnexpandedComposite(unexpandedListCopy);
            return false;
        }
        if (listCopies.length > 0) {
            const indices = listCopies.map((copy) => copy.componentIdx);
            this.compositeReplacementDependencies.push(...indices);
            this.addUpdateTriggersForCompositeReplacements(indices);
        }
        return true;
    }

    async determineDownstreamComponents({ force = false } = {}) {
        this.compositeReplacementDependencies = [];

        let composite = this.dependencyHandler._components[this.compositeIdx];

        if (!composite) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.compositeIdx,
            );
            this.missingComponentBlockers.push(this.compositeIdx);

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let nodeIdx = this.refResolutionOf(composite).nodeIdx;

        // If `nodeIdx` is a component that was created via an `extend` or `copy` attribute,
        // then it was (or will be) created from a copy that has a `_createComponentIdx` attribute
        // set to `nodeIdx`. In this case, we find that copy using the `createComponentIdxMapping`
        // and create blockers/triggers to potentially postpone creating this dependency
        // and update it when `nodeIdx` is created or updated.
        const componentCreatingExtendIdx =
            this.dependencyHandler.core.createComponentIdxMapping[nodeIdx];

        if (componentCreatingExtendIdx != null) {
            const compositeCreating =
                this.dependencyHandler._components[componentCreatingExtendIdx];

            if (!compositeCreating) {
                this.addUpdateTriggerForMissingComponent(
                    componentCreatingExtendIdx,
                );
                this.missingComponentBlockers.push(componentCreatingExtendIdx);

                return {
                    success: false,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }

            if (!compositeCreating.isExpanded) {
                await this.addBlockerForUnexpandedComposite(compositeCreating);

                return {
                    success: false,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }

            this.compositeReplacementDependencies.push(
                compositeCreating.componentIdx,
            );
            this.addUpdateTriggersForCompositeReplacements([
                compositeCreating.componentIdx,
            ]);
            // The composite making `nodeIdx` can itself be made again, in
            // the same update as this resolution, after it (a `$cc.x` in
            // the iteration `<math name="e2" extend="$r[1]"/>` copies,
            // when the case changes), so the triggers just above are on one
            // that is about to be deleted. Resolve again when `nodeIdx` is
            // made anew (Doenet/DoenetML#2654 item 4), so `$e2[2]` doesn't
            // keep the blank it found while `nodeIdx` was gone.
            this.addUpdateTriggerForMissingComponent(nodeIdx);
        }

        // A list made by a `copy` or `extend` (`convertToCopy.ts`) has its
        // children made by a `_copy` child (`forList`), and the resolver
        // learns their names only once it expands -- in a copy of a copy, a
        // `_copy` inside what that one made, too. Wait for them, as for a copy
        // made with `_createComponentIdx` above, so that `$c.h` finds the
        // copy's `h` wherever it is written (NAME-2).
        if (!(await this.waitForListCopies(nodeIdx, composite))) {
            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        // Resolve all components in the path indices to integer values
        const resolveComponentResult =
            await this.resolveComponentsInPathIndices(
                this.refResolutionOf(composite).originalPath,
                force,
            );

        if (resolveComponentResult.indexIsNotANumber) {
            // The reference cannot be resolved, but it is an authoring mistake
            // rather than a broken invariant, so it reports and renders as
            // nothing -- the same as a reference whose referent is missing. The
            // component sitting in the index has almost always reported an error
            // of its own already, and that is the one the author needs; this says
            // why the reference then came up empty (#1917).
            this.dependencyHandler.core.addDiagnostic(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0163",
                    args: {
                        reference: doenetMLReferenceAsWritten(
                            this.refResolutionOf(composite).originalPath,
                            this.dependencyHandler.core.allDoenetMLs,
                        ),
                    },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
            );

            this.extendIdx = -1;
            // Without the index. Every other branch that gives up hands back a
            // path whose indices are the literal strings
            // `resolveComponentsInPathIndices` produced, and we never got one --
            // so what is left in there is the live component the index was
            // written from. That path reaches `compositeReplacementRange`, which
            // is round-tripped through `JSON.stringify` in
            // `childDependencies.ts`, and a component graph does not survive
            // that: the reference blanked the document all over again as soon as
            // anything followed it in the same parent. Nothing can resolve
            // through an index we could not work out anyway, and the names and
            // positions the reporting paths read are all still here.
            this.originalPath = dropPathIndices(
                this.refResolutionOf(composite).originalPath,
            );
            this.unresolvedPath = this.originalPath;
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (!resolveComponentResult.success) {
            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        this.originalPath = resolveComponentResult.path;

        // Decided again below, with the index as it is now
        this.withdrawIndexNamesNothing(composite);

        const refComponent = this.dependencyHandler._components[nodeIdx];

        if (!refComponent) {
            this.addUpdateTriggerForMissingComponent(nodeIdx);
            this.missingComponentBlockers.push(nodeIdx);

            // Written inside a composite that hasn't expanded (`$g.n`
            // before `<group name="g">` is there): resolved once it has,
            // rather than as nothing before and again after (#2553).
            if (await this.addBlockerForCompositeHolding(nodeIdx)) {
                return {
                    success: false,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }

            this.extendIdx = -1;
            this.unresolvedPath = this.originalPath;

            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        const haveComposite =
            this.dependencyHandler.componentInfoObjects.isCompositeComponent({
                componentType: refComponent.componentType,
                includeNonStandard: true,
            });

        if (haveComposite) {
            // make sure that the composite refComponent is expanded
            if (!refComponent.isExpanded) {
                await this.addBlockerForUnexpandedComposite(refComponent);

                return {
                    success: false,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }

            this.compositeReplacementDependencies.push(
                refComponent.componentIdx,
            );
            this.addUpdateTriggersForCompositeReplacements([
                refComponent.componentIdx,
            ]);
        }

        /**
         * The reference as the author wrote it, from the ref resolution
         * `this.refResolutionOf(composite)`: its `$` or `$$`, its path, and
         * the arguments of a function reference (`$$f[2](2)`, #2434).
         */
        const getReferenceAsWritten = () =>
            doenetMLReferenceAsWritten(
                this.refResolutionOf(composite).originalPath,
                this.dependencyHandler.core.allDoenetMLs,
            );

        // A name written inside the collection a `<group>` or a reference
        // stands for (`$g.P` of `<group name="g">$pl</group>`), decided at
        // load (`standInAsWritten` in `namesAfterCollectionsAtLoad.ts`): the
        // rest of the path is resolved from that collection, as for `$pl.P`.
        const standIn = this.refResolutionOf(composite).standIn as
            { origin: number; from: number } | undefined;
        const pathToResolve = standIn
            ? resolveComponentResult.path.slice(standIn.from)
            : resolveComponentResult.path;

        // We skip parent search only if we start with no path,
        // which will happen from references to items created in a repeat
        const skip_parent_search =
            standIn !== undefined || pathToResolve[0].name === "";

        // console.log(
        //     "resolve path",
        //     { path: resolveComponentResult.path },
        //     [...this.originsToResolveFrom(composite)],
        //     skip_parent_search,
        // );

        // The resolution from the first candidate origin that produced one; left
        // `undefined` if every candidate failed (or if there was no candidate to try).
        let refResolution;

        // A resolution that landed on the reference itself or on a component containing
        // it, kept aside in case no candidate origin does better.
        // See `resolvesIntoOwnAncestry`.
        let selfReferentialResolution;

        // The failure reported if no candidate origin resolves. It is the failure of the
        // first candidate — the reference's own position — since that is the one that
        // describes the document the author wrote; later candidates are only fallbacks.
        let firstResolutionError:
            "NonUniqueReferent" | "NoReferent" | undefined;

        for (const origin of standIn
            ? [standIn.origin]
            : this.originsToResolveFrom(composite)) {
            try {
                const candidateResolution = this.dependencyHandler.core
                    .resolvePath!(
                    { path: pathToResolve },
                    origin,
                    skip_parent_search,
                );

                if (
                    this.resolvesIntoOwnAncestry(composite, candidateResolution)
                ) {
                    selfReferentialResolution ??= candidateResolution;
                    continue;
                }

                refResolution = candidateResolution;
                break;
            } catch (e) {
                // console.log("resolve error", e);
                if (e === "NonUniqueReferent" || e === "NoReferent") {
                    firstResolutionError ??= e;
                } else {
                    throw e;
                }
            }
        }

        refResolution ??= selfReferentialResolution;

        if (refResolution === undefined) {
            // A component in error is reported where it is, and a reference
            // into it reports nothing more (DIAG-5): `$r[1].hidden` of a
            // `<repeat>` in `doenet-e0005`.
            const inError =
                this.dependencyHandler._components[nodeIdx]?.componentType ===
                "_error";
            // A reference written as a tag whose index is not a positive
            // integer now (`<math extend="$r[$k]"/>` while `k` is blank or
            // 0) names nothing, and says so itself, as an info that lasts
            // while it does (`doenet-i0054`, `indexNamesNothing` in
            // `Copy.js`), as for an index past what a composite made
            // (below).
            const reportedByCopy =
                firstResolutionError === "NoReferent" &&
                this.isScalarTag(composite) &&
                resolveComponentResult.path.some((part: any) =>
                    part.index.some(
                        (index: any) =>
                            !/^[1-9]\d*$/.test(String(index.value[0])),
                    ),
                );

            // TODO: these message match the messages from `format_error_message` of `ref_resolve.ts`.
            // Rather than duplicating code to make the messages,
            // we could make sure that `ref_resolve` formats the messages in this case, too.
            if (inError) {
                // nothing more
            } else if (
                !reportedByCopy &&
                firstResolutionError === "NoReferent" &&
                this.indexFromValue(composite)
            ) {
                // `$r[$k]` while `k` is blank or 0: an info while the index
                // names nothing (DIAG-2)
                this.reportIndexNamesNothing(
                    composite,
                    getReferenceAsWritten(),
                );
            } else if (!reportedByCopy) {
                this.dependencyHandler.core.addDiagnostic(
                    codedDiagnostic({
                        type: "warning",
                        // Spread rather than a ternary on the value: the
                        // code has to sit next to `code:` as a literal, or
                        // `lint:i18n` reads it as a code nothing raises.
                        ...(firstResolutionError === "NonUniqueReferent"
                            ? { code: "doenet-w0105" as const }
                            : { code: "doenet-w0104" as const }),
                        args: {
                            reference: getReferenceAsWritten(),
                        },
                        position: composite.position,
                        sourceDoc: composite.sourceDoc,
                    }),
                );
            }

            this.extendIdx = -1;
            this.unresolvedPath = this.originalPath;
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (refResolution.childIndex) {
            // An index after a `<group>` holding several components, or none,
            // or only text, does not select one of its children (D27,
            // NAME-2): the reference names nothing, and is a blank (D37). The
            // resolver stops at the group, giving the child the index would
            // have selected, which the warning names.
            this.addDependenciesOnCompositesInPath(
                refResolution.nodesInResolvedPath,
            );
            this.reportChildIndex(composite, refResolution.childIndex);

            this.extendIdx = -1;
            this.unresolvedPath = this.originalPath;
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        // An entry of a list component that a composite is indexed by is a
        // node of the resolver with no component
        // (`listEntryResolverNodes.ts`); it is read as an index into the
        // list, as `$l[2]` is.
        const listEntry = listEntryAtResolverNode(
            this.dependencyHandler.core,
            refResolution.nodeIdx,
        );
        if (listEntry) {
            const entryIndex = {
                value: [String(listEntry.entryIndex + 1)],
            };
            // An index after the entry (`$g[2][1]` of `<group
            // name="g">$ml</group>`) is left by the resolver as a path part
            // with no name, which goes with the entry's index into one part,
            // as for `$ml[2][1]`, rather than read as a property.
            const [next, ...rest] = refResolution.unresolvedPath ?? [];
            refResolution = {
                ...refResolution,
                nodeIdx: listEntry.listIdx,
                unresolvedPath:
                    next?.name === ""
                        ? [
                              { ...next, index: [entryIndex, ...next.index] },
                              ...rest,
                          ]
                        : [
                              { name: "", index: [entryIndex] },
                              ...(refResolution.unresolvedPath ?? []),
                          ],
            };
        }

        // A chooser written to pick one that makes a list of values
        // (`<selectFromSequence>`, `<selectRandomNumbers>`, …) is not a
        // collection (D72): it stands for its one value, so an index after it
        // reaches into that value (`$s[k]` is `$s[1][k]`), and its `numItems`
        // is the value's, which has none.
        refResolution = this.intoOnePickValue(refResolution, listEntry);
        if (refResolution.numItemsNotOwn) {
            // `$s.numItems` of a one-pick chooser of values: its one value
            // has no count, so it names nothing (D72)
            this.dependencyHandler.core.addDiagnostic(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0104",
                    args: { reference: getReferenceAsWritten() },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
            );
            this.extendIdx = -1;
            this.unresolvedPath = this.originalPath;
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        // A value reference (`_ref`) a reference made in place of a value,
        // reached with an index left over, as an index after a group holding
        // only `$m` passes to what `$m` made (`$g[2]` of `<group
        // name="g">$m</group>`, NAME-2): the index goes to the value it
        // reads, as for `$m[2]`.
        const valueReference =
            refResolution.unresolvedPath?.[0]?.name === ""
                ? this.dependencyHandler._components[refResolution.nodeIdx]
                : undefined;
        // A value with no entries (`$P.x`) takes no index, which the copy
        // reports as for any value reference (`diagnosticForUnusedIndex`).
        const fixedReferent =
            valueReference?.componentType === "_ref"
                ? valueReference.doenetAttributes?.fixedReferent
                : undefined;
        if (
            fixedReferent &&
            (fixedReferent.referencedPrimaryValue ||
                this.dependencyHandler._components[fixedReferent.componentIdx]
                    ?.state?.[fixedReferent.referencedVariable]?.isArray)
        ) {
            refResolution = {
                ...refResolution,
                nodeIdx: fixedReferent.componentIdx,
                nodesInResolvedPath: [
                    ...refResolution.nodesInResolvedPath,
                    fixedReferent.componentIdx,
                ],
                unresolvedPath: fixedReferent.referencedPrimaryValue
                    ? refResolution.unresolvedPath
                    : [
                          {
                              name: fixedReferent.referencedVariable,
                              index: [],
                          },
                          ...refResolution.unresolvedPath,
                      ],
            };
        }

        // The name was resolved to a list made inside a copy (`$E.e.h` for
        // an `extend` `E` of a component holding `<mathList name="e"
        // extend="$l"/>`), whose children are again made by a `_copy` child
        // that may not have expanded yet. Wait for it, as for the list the
        // reference starts at (above), so that `h` is not read as a property.
        if (
            refResolution.unresolvedPath !== null &&
            refResolution.nodeIdx !== nodeIdx &&
            !(await this.waitForListCopies(refResolution.nodeIdx, composite))
        ) {
            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        // Resolved through a composite to a component written inside a
        // composite it made that hasn't expanded (`$cc.n` of a case holding
        // `n`): resolved again once that one has, as above (#2553).
        if (
            !this.dependencyHandler._components[refResolution.nodeIdx] &&
            (await this.addBlockerForCompositeHolding(refResolution.nodeIdx))
        ) {
            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        this.extendIdx = refResolution.nodeIdx;
        this.unresolvedPath = responseSlotPath(
            this.refResolutionOf(composite),
            refResolution.unresolvedPath,
        );

        // console.log({ refResolution });

        this.addDependenciesOnCompositesInPath(
            refResolution.nodesInResolvedPath,
        );

        // An index after a `<conditionalContent>` or a one-pick chooser
        // passes through what it shows (D72), which the resolver keeps in
        // place once it is withheld (a case no longer shown): the index
        // names nothing then, as while no case is shown, and is reported so
        // (DIAG-2, DIAG-6).
        const withheldShown = this.withheldShownOnPath(refResolution);
        if (withheldShown) {
            this.reportIndexPastComposite(
                composite,
                withheldShown,
                getReferenceAsWritten(),
                [],
            );
        }

        if (refResolution.unresolvedPath === null) {
            // No unresolved path left, so we're done. An index that reached
            // a replacement its composite now withholds (an iteration past
            // a repeat's count after it shrank, the content of a case no
            // longer shown) names nothing as one past the end does, and is
            // reported as that (#2520 items 2 and 3, DIAG-6): the resolver
            // keeps withheld replacements' places.
            const lastPart =
                refResolution.originalPath?.[
                    refResolution.originalPath.length - 1
                ];
            const target =
                this.dependencyHandler._components[refResolution.nodeIdx];
            const holder = target?.replacementOf;
            if (
                lastPart?.index?.length > 0 &&
                holder &&
                isWithheldReplacement(holder, target)
            ) {
                this.reportIndexPastComposite(
                    composite,
                    holder,
                    getReferenceAsWritten(),
                    [
                        {
                            name: "",
                            index: [lastPart.index[lastPart.index.length - 1]],
                        },
                    ],
                );
            }

            return this.foundExtend();
        }

        if (refResolution.unresolvedPath[0].name !== "") {
            // We stopped matching on a name.
            // This name must match a prop.
            // Return the result.
            // An index before it that reached a replacement its composite
            // now withholds (`$r[1].x` once the repeat has no iterations)
            // names nothing as one past the end does, as when nothing
            // follows the index (above), and as a reload reports it
            // (#2548 item 7, DIAG-6).
            const originalPath = refResolution.originalPath ?? [];
            const indexedPart =
                originalPath[
                    originalPath.length -
                        refResolution.unresolvedPath.length -
                        1
                ];
            const target =
                this.dependencyHandler._components[refResolution.nodeIdx];
            const holder = target?.replacementOf;
            if (
                indexedPart?.index?.length > 0 &&
                holder &&
                isWithheldReplacement(holder, target)
            ) {
                this.reportIndexPastComposite(
                    composite,
                    holder,
                    getReferenceAsWritten(),
                    [
                        {
                            name: "",
                            index: [
                                indexedPart.index[indexedPart.index.length - 1],
                            ],
                        },
                    ],
                );
            }

            return this.foundExtend();
        }

        // We stopped matching on an index of refResolution.nodeIdx
        nodeIdx = refResolution.nodeIdx;

        // Make sure the node we stopped on exists
        const newRefComponent = this.dependencyHandler._components[nodeIdx];

        if (!newRefComponent) {
            this.addUpdateTriggerForMissingComponent(nodeIdx);
            this.missingComponentBlockers.push(nodeIdx);

            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (
            this.dependencyHandler.componentInfoObjects.isCompositeComponent({
                componentType: newRefComponent.componentType,
                includeNonStandard: true,
            })
        ) {
            // We ended on a composite component with the next unresolved path being an index.
            // If the composite isn't expanded, that's the next blocker for resolving the reference.
            if (!newRefComponent.isExpanded) {
                await this.addBlockerForUnexpandedComposite(newRefComponent);

                return {
                    success: false,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }

            // If the composite is expanded and yet the index did not match one of the composite's replacements,
            // then there is no replacement at that index, and we obtained no referent for the reference.
            this.reportIndexPastComposite(
                composite,
                newRefComponent,
                getReferenceAsWritten(),
                refResolution.unresolvedPath,
            );

            this.compositeReplacementDependencies.push(
                newRefComponent.componentIdx,
            );
            this.addUpdateTriggersForCompositeReplacements([
                newRefComponent.componentIdx,
            ]);
        }

        return this.foundExtend();
    }

    /**
     * The `<conditionalContent>` or one-pick chooser (`showsOneThing`) whose
     * shown case or pick `refResolution` passed through, when that is a
     * replacement it now withholds (a case no longer shown), else
     * `undefined`.
     */
    withheldShownOnPath(refResolution: any) {
        const path: number[] = refResolution.nodesInResolvedPath ?? [];
        for (const [ind, idx] of path.entries()) {
            const component = this.dependencyHandler._components[idx];
            const holder = component?.replacementOf;
            if (
                holder &&
                // reached from the holder, by an index after it
                path[ind - 1] === holder.componentIdx &&
                showsOneThing(holder) &&
                isWithheldReplacement(holder, component)
            ) {
                return holder;
            }
        }
        return undefined;
    }

    /**
     * `refResolution`, read as it is after a chooser that picks one and
     * makes a list of values (`onePick`, D72): an index right after the
     * chooser reaches into its one value, as `[1]` before it would, and its
     * `numItems` names nothing (`numItemsNotOwn`). `listEntry` is the entry of a list the
     * resolution reached (`listEntryAtResolverNode`), whose index was
     * written right after the list, if any. Any other resolution is returned
     * as it is.
     */
    intoOnePickValue(refResolution: any, listEntry: any) {
        const first = { value: ["1"] };
        if (listEntry) {
            const list = this.dependencyHandler._components[listEntry.listIdx];
            if (!list?.doenetAttributes?.onePick) {
                return refResolution;
            }
            // `refResolution` already reads the entry as an index after the
            // list (above): the index written is the one after `[1]`
            const [part, ...rest] = refResolution.unresolvedPath;
            return {
                ...refResolution,
                unresolvedPath: [
                    { ...part, index: [first, ...part.index] },
                    ...rest,
                ],
            };
        }
        const target =
            this.dependencyHandler._components[refResolution.nodeIdx];
        if (
            !target?.doenetAttributes?.onePick ||
            (target.constructor as any).listEntryComponentType === undefined
        ) {
            return refResolution;
        }
        const [part, ...rest] = refResolution.unresolvedPath ?? [];
        if (part?.name === "" && part.index?.length > 0) {
            return {
                ...refResolution,
                unresolvedPath: [
                    { ...part, index: [first, ...part.index] },
                    ...rest,
                ],
            };
        }
        if (
            typeof part?.name === "string" &&
            part.name.toLowerCase() === "numitems"
        ) {
            return { ...refResolution, numItemsNotOwn: true };
        }
        return refResolution;
    }

    /**
     * Report that the index left on the reference of `composite`, which
     * stopped at the expanded composite `newRefComponent`, names nothing:
     * past the instances it made (`doenet-w0181`), or past what a group
     * holding one reference made, or after a `<conditionalContent>` while
     * it shows no case (`doenet-w0104`), at the level of what decides it
     * (DIAG-2).
     * `unresolvedPath` is what is left of the reference, starting with the
     * index.
     */
    reportIndexPastComposite(
        composite: any,
        newRefComponent: any,
        reference: string,
        unresolvedPath: any[],
    ) {
        // A group holding only a reference to a list or to a composite
        // with instances is indexed as that list or composite
        // (`referencedIndexable`): past a list's entries is silent
        // (#1499), and past a composite's instances says how many it made.
        const referenced = referencedIndexable(
            this.dependencyHandler._components,
            newRefComponent.componentIdx,
            this.dependencyHandler.componentInfoObjects,
        );
        const indexedComponent = referenced ?? newRefComponent;
        if (indexedComponent.doenetAttributes?.reorderErrorAtLoad) {
            // A `<sort>` or `<shuffle>` whose items are not of one type
            // shows its error in place of them: an index into it is a
            // reference to a component in error, which reports nothing
            // more (DIAG-5), not the one `_error` it shows as an item.
            return;
        }
        const instanceKind = instanceKindOf(indexedComponent.componentType);

        // A composite that produces instances says how many it made
        // (`doenet-w0181`), naming what the author wrote (D27).
        if (this.isScalarTag(composite)) {
            // Reported by the copy as an info that lasts while the
            // index names nothing (`doenet-i0054`), or, for a literal
            // index past what a selector picks, as an error when the
            // document loaded (D36, `typeChangeAtLoad.ts`).
        } else if (instanceKind) {
            // Past what the author wrote (`for="1 2"`) a warning; past
            // what a value gives (an index from an input, a repeat in a
            // case shown by one) an info while it lasts (DIAG-2, #2506)
            const ctx = changeContext(this.dependencyHandler.core);
            this.reportNamesNothing(
                composite,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0181",
                    args: {
                        reference,
                        component: indexedComponent.componentType,
                        kind: instanceKind,
                        count: numInstances(indexedComponent),
                    },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
                !this.indexFromValue(composite) &&
                    !numReplacementsCanChange(
                        shadowedOriginal(
                            indexedComponent,
                            this.dependencyHandler._components,
                        ),
                        ctx,
                    ),
            );
        } else if (
            !referenced &&
            newRefComponent.componentType === "conditionalContent" &&
            !this.indexFromValue(composite)
        ) {
            // A `<conditionalContent>` stands for what it shows (D72): an
            // index after it reaches into the shown case, and names nothing
            // only while no case is shown, which a value can decide (an
            // input in a condition): then an info while it lasts (DIAG-2),
            // so a reload agrees (DIAG-6).
            this.reportNamesNothing(
                composite,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0104",
                    args: { reference },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
                !caseShownCanChange(
                    newRefComponent,
                    changeContext(this.dependencyHandler.core),
                ),
            );
        } else if (!referenced && this.indexFromValue(composite)) {
            // past the end of what a composite made, by an index from a
            // value: an info while it lasts (DIAG-2)
            this.reportIndexNamesNothing(composite, reference);
        } else if (!referenced) {
            // Past what a group holding one reference made: decided by
            // the DoenetML unless what that reference names can change
            // (`$cc.x`, a list in each case, held by an iteration or an
            // extend of one), when it is an info while it lasts (DIAG-2,
            // #2520 item 5)
            const ctx = changeContext(this.dependencyHandler.core);
            const held = holderReference(newRefComponent);
            this.reportNamesNothing(
                composite,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0104",
                    args: { reference },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
                !(held && canChange(held, ctx, true)) &&
                    !numReplacementsCanChange(newRefComponent, ctx),
            );
        }
    }

    /**
     * Whether `composite` is a reference written as a tag that is not a list
     * or a `<group>` (`<math extend="$r[1]"/>`), which always makes that tag
     * (D36): it is `<T/>` while its index names nothing, and says so itself
     * (`indexNamesNothing` in `Copy.js`).
     */
    isScalarTag(composite: any) {
        const written =
            composite.attributes?._createComponentOfType?.primitive?.value;
        if (
            !written ||
            !composite.attributes?._copyInChildren?.primitive?.value ||
            composite.doenetAttributes?.forList !== undefined
        ) {
            return false;
        }
        const componentInfoObjects =
            this.dependencyHandler.componentInfoObjects;
        const writtenType =
            componentInfoObjects.componentTypeAsWritten(written);
        const writtenClass = componentInfoObjects.allComponentClasses[
            writtenType
        ] as any;
        return Boolean(
            writtenClass &&
            writtenClass.listEntryComponentType === undefined &&
            writtenType !== "group" &&
            !componentInfoObjects.isCompositeComponent({
                componentType: writtenType,
            }),
        );
    }

    /**
     * Depend on the replacements of each composite a resolution went through,
     * `nodesInResolvedPath`, so that the reference is resolved again when
     * they change.
     */
    addDependenciesOnCompositesInPath(nodesInResolvedPath: number[]) {
        for (const idx of nodesInResolvedPath) {
            const componentInvolved = this.dependencyHandler._components[idx];
            if (
                idx !== this.compositeIdx &&
                // Not the component the composite makes in its place
                // (`<group extend="$cc.x"/>` makes the `<group>` its
                // reference starts from): updating the composite's
                // replacements makes that one again, which would update
                // the composite again, without end (Doenet/DoenetML#2453).
                this.dependencyHandler.core.createComponentIdxMapping[idx] !==
                    this.compositeIdx &&
                componentInvolved &&
                this.dependencyHandler.componentInfoObjects.isCompositeComponent(
                    {
                        componentType: componentInvolved.componentType,
                        includeNonStandard: true,
                    },
                )
            ) {
                this.compositeReplacementDependencies.push(
                    componentInvolved.componentIdx,
                );
                this.addUpdateTriggersForCompositeReplacements([
                    componentInvolved.componentIdx,
                ]);
            }
        }
    }

    /**
     * For an index after a `<group>` that holds nothing now only because the
     * one reference it holds (`holderReference`, `<group>$cc</group>`) names
     * what shows nothing now (a `<conditionalContent>` with no case shown,
     * or a one-pick `<select>` that made no pick), report what the index
     * after that reports (`$cc[1]`, D73; `$s[1]`): `w0104`, or for the
     * select `w0181`, an info while what the reference names can change
     * (DIAG-2), and, for a tag, nothing here, as the tag says so itself
     * (`doenet-i0054`). Returns whether it reported (or left it to the tag).
     */
    reportHolderShowsNothing(composite: any, childIndex: any): boolean {
        if ((childIndex.count ?? 0) !== 0) {
            return false;
        }
        const container =
            this.dependencyHandler._components[childIndex.containerIdx];
        const held = holderReference(container);
        const shown =
            held &&
            oneShownThingNamed(held, this.dependencyHandler._components);
        if (!shown) {
            return false;
        }
        if (this.isScalarTag(composite)) {
            return true;
        }
        const core = this.dependencyHandler.core;
        const reference = doenetMLReferenceAsWritten(
            this.refResolutionOf(composite).originalPath,
            core.allDoenetMLs,
        );
        if (shown.componentType !== "conditionalContent") {
            // as `$s[1]` reports it (`reportIndexPastComposite`)
            this.reportNamesNothing(
                composite,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0181",
                    args: {
                        reference,
                        component: shown.componentType,
                        kind: instanceKindOf(shown.componentType),
                        count: numInstances(shown),
                    },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
                !this.indexFromValue(composite) &&
                    !numReplacementsCanChange(
                        shadowedOriginal(
                            shown,
                            this.dependencyHandler._components,
                        ),
                        changeContext(core),
                    ),
            );
            return true;
        }
        this.reportNamesNothing(
            composite,
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0104",
                args: { reference },
                position: composite.position,
                sourceDoc: composite.sourceDoc,
            }),
            !this.indexFromValue(composite) &&
                !canChange(held, changeContext(core), true),
        );
        return true;
    }

    /**
     * Warn that the reference names nothing because an index came after a
     * `<group>` holding several components or none (`childIndex` of the
     * resolution), or one that is text, which takes no index (`w0100`): such
     * a group does not pass the index on to one component (NAME-2), and an
     * index never selects a child of a container (D27). The
     * warning quotes the reference up to that index, says how many components
     * the group holds (`count`), and shows the form to write instead, which
     * names the child the index would have selected (`childIdx`), if there is
     * one.
     *
     * A reference resolved again, or in a copy of the component holding it,
     * raises the same warning at the same place, which is kept only once.
     */
    reportChildIndex(composite: any, childIndex: any) {
        const core = this.dependencyHandler.core;
        if (this.reportHolderShowsNothing(composite, childIndex)) {
            return;
        }
        const originalPath = this.refResolutionOf(composite).originalPath;
        const start = originalPath?.[0]?.position?.start.offset;
        const source = core.allDoenetMLs?.[originalPath?.[0]?.sourceDoc ?? 0];
        const indexStart = childIndex.position?.start.offset;
        const indexEnd = childIndex.position?.end.offset;
        const instanceOf =
            this.dependencyHandler._components[childIndex.containerIdx]
                ?.attributes?._instanceOf?.primitive?.value;
        const child =
            childIndex.childIdx == undefined
                ? undefined
                : this.dependencyHandler._components[childIndex.childIdx];
        // What a reference written as the child (`<group>$x</group>`) made has
        // the name of what it copies, which is not a name of the group's
        // child: `$g.x` would not reach it.
        const madeByBareReference =
            child?.replacementOf?.componentType === "_copy" &&
            !child.replacementOf.attributes?._createComponentIdx;
        const childName = madeByBareReference ? undefined : authoredName(child);
        const childArg =
            childIndex.childIdx == undefined
                ? "none"
                : childName === undefined
                  ? "unnamed"
                  : "named";

        let reference = doenetMLReferenceAsWritten(
            originalPath,
            core.allDoenetMLs,
        );
        let suggestion = "";
        if (
            start != undefined &&
            source != undefined &&
            indexStart != undefined &&
            indexEnd != undefined
        ) {
            const dollars = doenetMLDollarsForReference(
                originalPath,
                core.allDoenetMLs,
            );
            // The arguments of a function reference (`(2)` of `$$g[1](2)`),
            // quoted after an index that ends the path, and so ends what is
            // quoted (#2434).
            const pathEnd =
                originalPath?.[originalPath.length - 1]?.position?.end.offset;
            const args =
                indexEnd === pathEnd
                    ? doenetMLArgumentsForReference(
                          originalPath,
                          core.allDoenetMLs,
                      )
                    : "";
            const before = `${dollars}${source.substring(start, indexStart)}`;
            reference = `${dollars}${source.substring(start, indexEnd)}${args}`;
            suggestion = `${before}.${childName ?? "x"}${args}`;
        }

        // How the group is written decides it, a warning, unless the
        // reference can come to reach a group written otherwise, as one in
        // a case shown by an input, an info while it lasts (DIAG-2, #2506)
        const container =
            this.dependencyHandler._components[childIndex.containerIdx];
        // After a `<select>` or `<conditionalContent>` whose every option or
        // case holds several, it was reported at load (`doenet-w0191`); when
        // only some do, which is picked or shown now is a value: an info
        // (`severalAtLoad`, `checkCollectionItems` in `typeChangeAtLoad.ts`,
        // DIAG-7)
        const severalAtLoad = composite.doenetAttributes?.severalAtLoad;
        if (severalAtLoad === "every") {
            return;
        }
        const decidedByDoenetML =
            severalAtLoad !== "some" &&
            !this.indexFromValue(composite) &&
            !(container && branchCanChange(container, changeContext(core)));

        if (childIndex.count === 1) {
            // The one component is text (the resolver counts text as a
            // component but passes no index to it): it stands for the group,
            // and takes no index, as a `<text>` does not.
            this.reportNamesNothing(
                composite,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0100",
                    args: { reference },
                    position: composite.position,
                    sourceDoc: composite.sourceDoc,
                }),
                decidedByDoenetML,
            );
            return;
        }

        this.reportNamesNothing(
            composite,
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0188",
                args: {
                    reference,
                    suggestion,
                    child: childArg,
                    container: containerKind(instanceOf),
                    component: instanceOf ?? "group",
                    count: childIndex.count ?? 0,
                },
                position: composite.position,
                sourceDoc: composite.sourceDoc,
            }),
            decidedByDoenetML,
        );
    }

    /**
     * Given that we've successfully resolved the reference
     * and set `this.extendIdx` to the resulting node,
     * finish the determination of downstream components by
     * - checking if the component `this.extendIdx` exist and setting up a blocker if it doesn't,
     * - setting the downstream component data to that component if it does exist.
     */

    foundExtend() {
        let extendedComponent =
            this.dependencyHandler._components[this.extendIdx];

        if (!extendedComponent) {
            this.addUpdateTriggerForMissingComponent(this.extendIdx);
            this.missingComponentBlockers.push(this.extendIdx);

            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (extendedComponent.constructor.resolveToParent) {
            // replace the extended component with its parent
            this.extendIdx = extendedComponent.parentIdx;

            extendedComponent =
                this.dependencyHandler._components[this.extendIdx];

            if (!extendedComponent) {
                this.addUpdateTriggerForMissingComponent(this.extendIdx);
                this.missingComponentBlockers.push(this.extendIdx);

                return {
                    success: true,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }
        }

        return {
            success: true,
            downstreamComponentIndices: [this.extendIdx],
            downstreamComponentTypes: [extendedComponent.componentType],
        };
    }

    /**
     * Iterate through the index of all parts of `path`.
     * If any component is found, it must be an index component
     * (`isIndexComponent`), and its `value`, rounded where it is not an
     * `integer`'s (`indexFromValue`), replaces it as a string.
     *
     * A component that is not an index component -- or a composite that did not produce
     * exactly one replacement -- means the index cannot be worked out at all.
     * That returns `indexIsNotANumber`, and the caller reports it and leaves the
     * reference resolving to nothing. It used to throw, and since nothing between
     * here and the worker catches, the whole document went blank (#1917).
     *
     * Note: we use strings rather than numbers for the literal indices
     * so that the unresolved path follows the `FlatPathPart` assumed by the resolver.
     */
    async resolveComponentsInPathIndices(
        path: any,
        _force?: boolean,
    ): Promise<any> {
        const pathWithResolvedIndexComponents = [];
        for (const path_part of path) {
            let index = [];
            for (const index_part of path_part.index) {
                if (typeof index_part.value[0] === "string") {
                    index.push(index_part);
                } else {
                    let indexComponent = index_part.value[0];

                    const haveComposite =
                        this.dependencyHandler.componentInfoObjects.isCompositeComponent(
                            {
                                componentType: indexComponent.componentType,
                                includeNonStandard: true,
                            },
                        );

                    if (haveComposite) {
                        if (!indexComponent.isExpanded) {
                            await this.addBlockerForUnexpandedComposite(
                                indexComponent,
                            );

                            return {
                                success: false,
                            };
                        }

                        this.addUpdateTriggersForCompositeReplacements([
                            indexComponent.componentIdx,
                        ]);
                        this.compositeReplacementDependencies.push(
                            indexComponent.componentIdx,
                        );

                        if (indexComponent.replacements.length !== 1) {
                            return { success: true, indexIsNotANumber: true };
                        }
                        indexComponent = indexComponent.replacements[0];
                    }

                    if (!isIndexComponent(indexComponent)) {
                        return { success: true, indexIsNotANumber: true };
                    }

                    // save index as a literal string
                    index.push({
                        value: [
                            indexFromValue(
                                indexComponent,
                                this.indexDependencyValues[
                                    indexComponent.componentIdx
                                ],
                            ),
                        ],
                        position: index_part.position,
                        sourceDoc: index_part.sourceDoc,
                    });
                }
            }

            pathWithResolvedIndexComponents.push({
                name: path_part.name,
                index,
                position: path_part.position,
                sourceDoc: path_part.sourceDoc,
            });
        }

        return {
            success: true,
            path: pathWithResolvedIndexComponents,
        };
    }

    async getValue({ consumeChanges = true } = {}) {
        const result = await super.getValue({ consumeChanges });

        result.value = {
            extendIdx: this.extendIdx ?? -1,
            unresolvedPath: this.unresolvedPath,
            originalPath: this.originalPath,
        };

        return result;
    }

    deleteFromUpdateTriggers() {
        for (const componentIdx of this.missingComponentBlockers) {
            this.deleteUpdateTriggerForMissingComponent(componentIdx);
        }

        this.deleteUpdateTriggersForCompositeReplacements(
            this.compositeReplacementDependencies,
        );
    }
}

/**
 * A dependency that gives the resolutions of references from an attribute
 * that was marked `createReferences: true`.
 *
 * Any plain strings in the attribute are ignored. Returns an array
 * with an entry for each reference, such as `$x`, found in the attribute.
 * Each entry has the fields:
 * - componentIdx: the index of the component that the reference resolved to,
 *   or `undefined` if no referent was found
 * - unresolvedPath: any unresolved path remaining after `componentIdx` was resolved
 * - originalPath: the original path corresponding to the given reference
 * - listEntry: when the reference names one entry of a list component
 *   (`$pl[2]`), which has no component, the entry as a target
 *   (`listEntryTargetOfResolution`): the renderer index reserved for it, with
 *   the list and the entry's index; `undefined` otherwise. A consumer that
 *   needs a component as a target takes `componentIdx` when `unresolvedPath`
 *   is `null`, and otherwise this entry's `componentIdx`, if there is one.
 */
export class AttributeRefResolutions extends Dependency {
    static dependencyType = "attributeRefResolutions";

    setUpParameters() {
        if (this.definition.parentIdx != undefined) {
            this.parentIdx = this.definition.parentIdx;
            this.specifiedComponentName = this.parentIdx;
        } else {
            this.parentIdx = this.upstreamComponentIdx;
        }

        this.attributeName = this.definition.attributeName;

        // Also give each piece of plain text written in the attribute, as an
        // entry `{ componentIdx: -1, unresolvedPath: null, stringChild }`,
        // for a consumer that must not take text the author meant as a
        // reference for nothing (`<block dependsOn>`).
        this.includeStringChildren = Boolean(
            this.definition.includeStringChildren,
        );

        this.originalDownstreamVariableNames = [
            "extendIdx",
            "unresolvedPath",
            "originalPath",
        ];

        this.missingComponentBlockers = [];

        this.extendIndicesResolved = [];
    }

    async determineDownstreamComponents() {
        let parent = this.dependencyHandler._components[this.parentIdx];

        if (!parent) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.parentIdx,
            );
            this.missingComponentBlockers.push(this.parentIdx);

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let attribute = parent.attributes[this.attributeName];

        if (attribute?.references) {
            this.foundAttribute = true;
            return {
                success: true,
                downstreamComponentIndices: attribute.references.map(
                    (comp: any) => comp.componentIdx,
                ),
                downstreamComponentTypes: attribute.references.map(
                    (comp: any) => comp.componentType,
                ),
            };
        } else {
            this.foundAttribute = false;
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }
    }
    async getValue({ consumeChanges = true } = {}) {
        const result = await super.getValue({ consumeChanges });

        const newValue = [];

        for (const comp of result.value) {
            const extendIdx = comp.stateValues.extendIdx;
            const unresolvedPath = comp.stateValues.unresolvedPath;

            newValue.push({
                componentIdx: extendIdx,
                unresolvedPath,
                originalPath: comp.stateValues.originalPath,
                position: comp.position,
                sourceDoc: comp.sourceDoc,
                listEntry:
                    extendIdx === -1
                        ? undefined
                        : listEntryTargetOfResolution(
                              this.dependencyHandler.core,
                              { componentIdx: extendIdx, unresolvedPath },
                          ),
            });

            if (extendIdx !== -1) {
                if (!this.extendIndicesResolved.includes(extendIdx)) {
                    this.extendIndicesResolved.push(extendIdx);

                    // add this dependency to the list of attributeRefResolution dependencies
                    // for the referenced component
                    let attributeRefResolutionDeps =
                        this.dependencyHandler
                            .attributeRefResolutionDependenciesByReferenced[
                            extendIdx
                        ];
                    if (!attributeRefResolutionDeps) {
                        attributeRefResolutionDeps =
                            this.dependencyHandler.attributeRefResolutionDependenciesByReferenced[
                                extendIdx
                            ] = [];
                    }
                    attributeRefResolutionDeps.push({
                        dependency: this,
                        composite: comp,
                    });
                }

                // if any componentsReferencingAttribute dependencies exist for this extendIdx,
                // then add blockers to recalculate them
                if (
                    this.dependencyHandler.updateTriggers
                        .componentsReferencingAttributeByReferenced[extendIdx]
                ) {
                    for (let dep of this.dependencyHandler.updateTriggers
                        .componentsReferencingAttributeByReferenced[
                        extendIdx
                    ]) {
                        for (let varName of dep.upstreamVariableNames) {
                            await this.dependencyHandler.addBlocker({
                                blockerComponentIdx: dep.upstreamComponentIdx,
                                blockerType: "recalculateDownstreamComponents",
                                blockerStateVariable: varName,
                                blockerDependency: dep.dependencyName,
                                componentIdxBlocked: dep.upstreamComponentIdx,
                                typeBlocked: "stateVariable",
                                stateVariableBlocked: varName,
                            });
                        }
                        await this.dependencyHandler.addBlockersFromChangedStateVariableDependencies(
                            {
                                componentIdx: dep.upstreamComponentIdx,
                                stateVariables: dep.upstreamVariableNames,
                            },
                        );
                    }
                }
            }
        }

        if (this.includeStringChildren) {
            const attribute =
                this.dependencyHandler._components[this.parentIdx]?.attributes[
                    this.attributeName
                ];
            for (const stringChild of attribute?.stringChildren ?? []) {
                newValue.push({
                    componentIdx: -1,
                    unresolvedPath: null,
                    stringChild,
                    position: attribute.position,
                    sourceDoc: attribute.sourceDoc,
                });
            }
        }

        result.value = newValue;
        result.usedDefault = !this.foundAttribute;

        return result;
    }

    deleteFromUpdateTriggers() {
        for (const componentIdx of this.missingComponentBlockers) {
            this.deleteUpdateTriggerForMissingComponent(componentIdx);
        }

        // delete this dependency from the list of attributeRefResolution dependencies
        // for each referenced component
        for (const extendIdx of this.extendIndicesResolved) {
            let attributeRefResolutionDeps =
                this.dependencyHandler
                    .attributeRefResolutionDependenciesByReferenced[extendIdx];
            if (attributeRefResolutionDeps) {
                let ind = attributeRefResolutionDeps.findIndex(
                    (entry: any) => entry.dependency === this,
                );
                if (ind !== -1) {
                    attributeRefResolutionDeps.splice(ind, 1);
                }
            }
        }
    }
}

/**
 * A dependency that gives the list of components that reference
 * a given component via an attribute that was marked `createReferences: true`.
 *
 * Any plain strings in the attribute are ignored. Returns an array
 * with an entry for each component that references the given component.
 */
export class ComponentsReferencingAttributeDependency extends Dependency {
    static dependencyType = "componentsReferencingAttribute";

    setUpParameters() {
        if (this.definition.referencedIdx != undefined) {
            this.referencedIdx = this.definition.referencedIdx;
            this.specifiedComponentName = this.referencedIdx;
        } else {
            this.referencedIdx = this.upstreamComponentIdx;
        }

        this.attributeName = this.definition.attributeName;

        this.allowUnresolvedPath = this.definition.allowUnresolvedPath || false;

        this.missingComponentBlockers = [];
    }

    async determineDownstreamComponents() {
        let referencedComponent =
            this.dependencyHandler._components[this.referencedIdx];

        if (!referencedComponent) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.referencedIdx,
            );
            this.missingComponentBlockers.push(this.referencedIdx);

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (
            !this.dependencyHandler.updateTriggers
                .componentsReferencingAttributeByReferenced[this.referencedIdx]
        ) {
            this.dependencyHandler.updateTriggers.componentsReferencingAttributeByReferenced[
                this.referencedIdx
            ] = [];
        }
        this.dependencyHandler.updateTriggers.componentsReferencingAttributeByReferenced[
            this.referencedIdx
        ].push(this);

        let attributeRefResolutionDeps =
            this.dependencyHandler
                .attributeRefResolutionDependenciesByReferenced[
                this.referencedIdx
            ];

        if (attributeRefResolutionDeps) {
            if (!this.allowUnresolvedPath) {
                attributeRefResolutionDeps = attributeRefResolutionDeps.filter(
                    (entry: any) =>
                        entry.composite.stateValues.unresolvedPath === null,
                );
            }

            if (this.attributeName) {
                attributeRefResolutionDeps = attributeRefResolutionDeps.filter(
                    (entry: any) =>
                        entry.dependency.attributeName === this.attributeName,
                );
            }

            const downstreamComponentIndices = [];
            const downstreamComponentTypes = [];

            for (const entry of attributeRefResolutionDeps) {
                const parentIdx = entry.dependency.parentIdx;
                const parent = this.dependencyHandler._components[parentIdx];
                if (parent) {
                    downstreamComponentIndices.push(parentIdx);
                    downstreamComponentTypes.push(parent.componentType);
                }
            }

            return {
                success: true,
                downstreamComponentIndices: downstreamComponentIndices,
                downstreamComponentTypes: downstreamComponentTypes,
            };
        }

        return {
            success: false,
            downstreamComponentIndices: [],
            downstreamComponentTypes: [],
        };
    }

    deleteFromUpdateTriggers() {
        for (const componentIdx of this.missingComponentBlockers) {
            this.deleteUpdateTriggerForMissingComponent(componentIdx);
        }
    }
}

/**
 * A dependency that gives the (non-blank) strings from an attribute
 * that was marked `createReferences: true`.
 *
 * Such a attribute is generally used to extract references such as `$x`.
 * However, in some cases, one may want to use the same attribute for references
 * or for other string content. For such a case, this `StringsFromReferenceAttribute`
 * will give the strings that were added to the attribute, ignoring any references.
 */
export class StringsFromReferenceAttribute extends Dependency {
    static dependencyType = "stringsFromReferenceAttribute";

    setUpParameters() {
        if (this.definition.parentIdx != undefined) {
            this.parentIdx = this.definition.parentIdx;
            this.specifiedComponentName = this.parentIdx;
        } else {
            this.parentIdx = this.upstreamComponentIdx;
        }

        this.attributeName = this.definition.attributeName;

        this.missingComponentBlockers = [];
    }

    async determineDownstreamComponents() {
        let parent = this.dependencyHandler._components[this.parentIdx];

        if (!parent) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.parentIdx,
            );
            this.missingComponentBlockers.push(this.parentIdx);

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let attribute = parent.attributes[this.attributeName];

        if (attribute?.references) {
            this.attributeStrings = [...attribute.stringChildren];
        } else {
            this.attributeStrings = null;
        }
        return {
            success: true,
            downstreamComponentIndices: [],
            downstreamComponentTypes: [],
        };
    }

    async getValue() {
        return {
            value: this.attributeStrings,
            changes: {},
        };
    }

    deleteFromUpdateTriggers() {
        for (const componentIdx of this.missingComponentBlockers) {
            this.deleteUpdateTriggerForMissingComponent(componentIdx);
        }
    }
}

/**
 * A dependency that gives the `rendererId` of the specified component,
 * where `rendererId` is the `rootName` of the component, if it exists,
 * else "_id_" followed by the `componentIdx` as a string.
 *
 * The `rootName` is the simplest unique reference to the component
 * when the document root is the origin. As `rootName` is designed to be
 * a HTML id, indices are represented with `:`. For example,
 * if `$a.b[2][3].c` is the simplest reference to a component from the root,
 * then its root name will be `a.b:2:3.c`.
 *
 * If a component was adapted from another component,
 * then the `renderedId` of the original component is used instead,
 * as that corresponds to the component that was authored.
 */
export class RendererId extends Dependency {
    static dependencyType = "rendererId";

    setUpParameters() {
        this.componentIdx = this.definition.componentIdx;
        this.specifiedComponentName = this.componentIdx;

        this.missingComponentBlockers = [];
    }

    async determineDownstreamComponents() {
        this.component = this.dependencyHandler._components[this.componentIdx];

        if (!this.component) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.componentIdx,
            );
            this.missingComponentBlockers.push(this.componentIdx);

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        return {
            success: true,
            downstreamComponentIndices: [],
            downstreamComponentTypes: [],
        };
    }

    async getValue() {
        if (this.component) {
            return {
                value: this.dependencyHandler.core.getRendererId(
                    this.component,
                ),
                changes: {},
            };
        } else {
            return {
                value: "",
                changes: {},
            };
        }
    }

    deleteFromUpdateTriggers() {
        for (const componentIdx of this.missingComponentBlockers) {
            this.deleteUpdateTriggerForMissingComponent(componentIdx);
        }
    }
}

/**
 * The `_copy` components (`forList`) that make the children of `list`, a list
 * written with `copy` or `extend`, and, once one has expanded, those that
 * make the children of the lists it made, as in a copy of a copy of a list.
 * Empty for any other component.
 */
function listCopiesOf(list: any): any[] {
    const copies: any[] = [];
    const visit = (component: any) => {
        for (const child of component?.definingChildren ?? []) {
            if (
                child?.componentType === "_copy" &&
                child.doenetAttributes?.forList !== undefined
            ) {
                copies.push(child);
                if (child.isExpanded) {
                    for (const replacement of child.replacements ?? []) {
                        visit(replacement);
                    }
                }
            }
        }
    };
    visit(list);
    return copies;
}

/**
 * The whole `<conditionalContent>` or one-pick `<select>` (`showsOneThing`)
 * that `reference`, a reference a `<group>` holds as its whole content
 * (`holderReference`), names, directly or through a group whose whole
 * content is such a reference in turn (`<group name="h">$g</group>`, `g`
 * holding `$cc`), or `undefined`. An index after such a group, when it holds
 * nothing, reports what one after the conditionalContent or select does
 * (`reportHolderShowsNothing`); one after a group holding anything else that
 * holds nothing (`$e` of an empty group) reports that the group holds no
 * components, as an index after that does.
 */
function oneShownThingNamed(
    reference: any,
    components: Record<number, any>,
    seen: Set<number> = new Set(),
): any {
    const resolution = refResolutionAt(reference);
    if (
        !resolution ||
        resolution.unresolvedPath !== null ||
        seen.has(resolution.nodeIdx)
    ) {
        return undefined;
    }
    seen.add(resolution.nodeIdx);
    const referent = components[resolution.nodeIdx];
    if (
        referent?.componentType === "conditionalContent" ||
        (referent?.componentType === "select" && showsOneThing(referent))
    ) {
        return referent;
    }
    const held = holderReference(referent);
    return held === undefined
        ? undefined
        : oneShownThingNamed(held, components, seen);
}
