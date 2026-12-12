/**
 * The dependency through which an `<answer>` finds the source of a field of
 * its record of responses (ANSWERS-1.2): the component a path reaches, resolved by
 * the reference resolver from a component (`origin`, the answer), as a
 * reference written there would be (NAME). `$a.submittedResponses.r[2].mi`
 * reads the response whose source is what `r[2].mi` reaches from `a`.
 */

import { Dependency } from "./Dependency";
import { resolutionErrorName } from "../../utils/dast/responseRecordAtLoad";

export class ComponentAtPathDependency extends Dependency {
    static dependencyType = "componentAtPath";

    origin!: number;
    compositesWatched: number[] = [];
    componentsAwaited: number[] = [];

    setUpParameters() {
        this.origin = this.definition.origin ?? this.upstreamComponentIdx;
        this.returnSingleComponent = true;
    }

    /**
     * The component `definition.path` reaches from `origin`, or none when it
     * names nothing now: no component, more than one, an index past what a
     * composite made, or a component not made (in a case not shown). Each
     * composite the path passes through is watched, so the path is resolved
     * again when what it made changes (a `<repeat>` with more iterations),
     * and one not expanded is waited for, as a reference waits for it.
     */
    async determineDownstreamComponents() {
        const core = this.dependencyHandler.core;
        const components = this.dependencyHandler._components;

        this.deleteFromUpdateTriggers();
        this.compositesWatched = [];
        this.componentsAwaited = [];

        const none = {
            success: true,
            downstreamComponentIndices: [],
            downstreamComponentTypes: [],
        };

        // Within the origin first: an answer made with `extend` or `copy`
        // holds components of its own named as its source's are, which a
        // search that may leave the origin finds in the source instead
        // (`$a2.submittedResponses.mi` of `<answer name="a2" extend="$a"/>`
        // reads `a2`'s `mi`, not `a`'s); then as a reference written in the
        // origin would be.
        let resolution: any;
        for (const skipParentSearch of [true, false]) {
            try {
                resolution = core.resolvePath!(
                    { path: this.definition.path },
                    this.origin,
                    skipParentSearch,
                );
                if (skipParentSearch && resolution.nodeIdx === this.origin) {
                    // nothing within the origin by that name
                    resolution = undefined;
                    continue;
                }
                break;
            } catch (err) {
                const name = resolutionErrorName(err);
                if (name.includes("NonUniqueReferent")) {
                    return none;
                }
                if (!name.includes("NoReferent")) {
                    throw err;
                }
            }
        }
        if (resolution === undefined) {
            return none;
        }

        const watch = (indices: number[]) => {
            const composites = indices.filter((idx) => {
                const component = components[idx];
                return (
                    component &&
                    this.dependencyHandler.componentInfoObjects.isCompositeComponent(
                        {
                            componentType: component.componentType,
                            includeNonStandard: true,
                        },
                    )
                );
            });
            this.compositesWatched.push(...composites);
            this.addUpdateTriggersForCompositeReplacements(composites);
        };
        watch(resolution.nodesInResolvedPath ?? []);

        const unresolved = resolution.unresolvedPath ?? [];
        if (unresolved.length > 0) {
            const composite = components[resolution.nodeIdx];
            if (
                composite &&
                unresolved[0].name === "" &&
                this.dependencyHandler.componentInfoObjects.isCompositeComponent(
                    {
                        componentType: composite.componentType,
                        includeNonStandard: true,
                    },
                )
            ) {
                watch([composite.componentIdx]);
                if (!composite.isExpanded) {
                    await this.addBlockerForUnexpandedComposite(composite);
                    return {
                        success: false,
                        downstreamComponentIndices: [],
                        downstreamComponentTypes: [],
                    };
                }
            }
            // an index past what the composite made, or a property
            return none;
        }

        const component = components[resolution.nodeIdx];
        if (!component) {
            // not made now (in a case not shown): resolved again once it is
            this.componentsAwaited.push(resolution.nodeIdx);
            await this.addUpdateTriggerForMissingComponent(resolution.nodeIdx);
            return none;
        }

        return {
            success: true,
            downstreamComponentIndices: [component.componentIdx],
            downstreamComponentTypes: [component.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        this.deleteUpdateTriggersForCompositeReplacements(
            this.compositesWatched ?? [],
        );
        for (const idx of this.componentsAwaited ?? []) {
            // synchronous in effect: it only edits the update triggers
            this.deleteUpdateTriggerForMissingComponent(idx).catch((err) =>
                console.error(err),
            );
        }
    }
}
