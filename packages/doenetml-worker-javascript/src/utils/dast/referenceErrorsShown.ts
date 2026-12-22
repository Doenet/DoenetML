import type { DiagnosticRecord } from "@doenet/utils";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { errorComponentState } from "./errors";
import { unwrapSource } from "./convertNormalizedDast";
import type { SerializedComponent } from "./types";

/**
 * The tags whose children are content made in their parent's place, as a
 * `<repeat>` makes its template once per iteration and a `<case>` its
 * content when it is true: an error among them is shown with that content,
 * when and as often as it is made, in the parent that shows it (DIAGNOSTICS-1.1).
 */
const CONTENT_MADE_ELSEWHERE = new Set([
    "case",
    "else",
    "option",
    "repeat",
    "repeatForSequence",
    "group",
]);

/**
 * The tags that hand on the content they make, a `<case>`'s or an
 * `<option>`'s, to their parent.
 */
const HANDING_ON = new Set(["conditionalContent", "select"]);

/** One step from a component to what it holds. */
type Step = {
    holder: SerializedComponent;
    held: SerializedComponent;
    /** `held` is among `holder`'s children, not in an attribute or a path. */
    asChild: boolean;
};

/**
 * Show the error of each reference that is an error at load (DIAGNOSTICS-2.7: a name
 * no component has or several have, `doenet-e0104`/`doenet-e0105`, a
 * property the tag of its component doesn't have, `doenet-e0106`), which
 * the load left as a blank in its place, by the blank's index in
 * `referenceErrors`.
 *
 * A tag that can't show an error among its children (a `<math>`, a list, a
 * `<line>`, an `<answer>` and its `<award>`, a `<point>`) is not made the
 * error: it is made with the blank, as before DIAGNOSTICS-2.7, and the error is shown
 * once, right after the outermost such tag, in the nearest tag that shows
 * it (`canDisplayChildErrors`: a `<p>`, a section, the document), and
 * that no tag above would be made the error for (`stepMadeError`: a `<p>`
 * in a `<feedback>` or a `<cell>` is not it; the feedback, the cell's
 * table is the outermost tag that can't show it). In a
 * `<graph>`, it is given to the graph, which leaves it out of what it draws
 * and shows it below its board (`leavesOutChildErrors`, DIAGNOSTICS-2.5). In content
 * made in its parent's place (`CONTENT_MADE_ELSEWHERE`: a case, an option,
 * a repeat's template), it is shown with that content, when that parent
 * shows errors. A blank directly among the children of the tag that shows
 * it is replaced by the error, in its place. A blank in an attribute is
 * shown after the tag that has the attribute in the same way, so `<point
 * styleNumber="$typo">` is the point, with the error after it.
 *
 * The error is reported once, at the reference, by the load; the `_error`
 * made here carries the same diagnostic, at the same place, so reports
 * nothing more when made (DIAGNOSTICS-2.4).
 */
export function showReferenceErrorsAtLoad({
    serializedComponents,
    componentInfoObjects,
    referenceErrors,
    nComponents,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    referenceErrors: Map<number, DiagnosticRecord>;
    nComponents: number;
}): { nComponents: number } {
    if (referenceErrors.size === 0) {
        return { nComponents };
    }
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;

    /** The tag `component` makes (`<math extend="$m">` makes a `<math>`). */
    function tagOf(component: SerializedComponent): string {
        const created = (component.attributes?._createComponentOfType as any)
            ?.primitive?.value;
        return component.componentType === "_copy" && created !== undefined
            ? (componentInfoObjects.componentTypeAsWritten(String(created)) ??
                  String(created))
            : component.componentType;
    }

    /** Whether `component` shows an error among its children. */
    function shows(component: SerializedComponent): boolean {
        const tag = tagOf(component);
        const componentClass = allClasses[tag];
        return Boolean(
            componentClass?.canDisplayChildErrors ||
            (componentClass?.leavesOutChildErrors &&
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: tag,
                    baseComponentType: "graph",
                })),
        );
    }

    /**
     * The step whose holder shows the error of what `steps` lead to, the
     * nearest one reached through its children: one that shows errors, or
     * content made in its parent's place whose parent, past any more such
     * content, shows them.
     */
    function stepShowing(steps: Step[]): number | undefined {
        for (let i = steps.length - 1; i >= 0; i--) {
            if (!steps[i].asChild) {
                continue;
            }
            const holder = steps[i].holder;
            if (shows(holder)) {
                return i;
            }
            if (CONTENT_MADE_ELSEWHERE.has(tagOf(holder))) {
                let j = i - 1;
                while (
                    j >= 0 &&
                    steps[j].asChild &&
                    (CONTENT_MADE_ELSEWHERE.has(tagOf(steps[j].holder)) ||
                        HANDING_ON.has(tagOf(steps[j].holder)))
                ) {
                    j--;
                }
                if (j < 0 || (steps[j].asChild && shows(steps[j].holder))) {
                    return i;
                }
            }
        }
        return undefined;
    }

    /**
     * The step, from `i` up, whose holder the builder would make the error
     * for an `_error` given to `steps[i].holder`: it hands an error made at
     * load up through the tags that show it, and makes the first one that
     * doesn't (or that holds it in an attribute) the error, unless a tag
     * that makes its children later (`keepChildrenSerialized`: a case, a
     * repeat, a copy) or leaves the error out (a graph) stops it first
     * (`ComponentBuilder`). A `<feedback>`, a `<cell>`, a `<footnote>`
     * holding a `<p>` would be lost so.
     */
    function stepMadeError(steps: Step[], i: number): number | undefined {
        for (let k = i; k >= 0; k--) {
            const holderClass = allClasses[steps[k].holder.componentType];
            if (
                holderClass?.keepChildrenSerialized ||
                holderClass?.leavesOutChildErrors
            ) {
                return undefined;
            }
            if (!steps[k].asChild || !holderClass?.canDisplayChildErrors) {
                return k;
            }
        }
        return undefined;
    }

    /**
     * The step whose holder shows the error of what `steps` lead to
     * (`stepShowing`), past any tag above it the builder would make the
     * error for it (`stepMadeError`): then after that tag, as for any tag
     * that can't show it.
     */
    function stepShowingKept(steps: Step[]): number | undefined {
        let end = steps.length;
        for (;;) {
            const i = stepShowing(steps.slice(0, end));
            if (i === undefined) {
                return undefined;
            }
            const k = stepMadeError(steps, i);
            if (k === undefined) {
                return i;
            }
            end = k;
        }
    }

    /** The errors to add after each component, in order. */
    const after = new Map<SerializedComponent, SerializedComponent[]>();
    const holders = new Set<SerializedComponent>();
    /** The indices of the blanks whose error is added after a tag. */
    const shown = new Set<number>();

    function place(
        blank: SerializedComponent,
        steps: Step[],
        errorIdx = blank.componentIdx,
    ) {
        const diagnostic = referenceErrors.get(errorIdx)!;
        const i = stepShowingKept(steps);
        if (i === undefined) {
            return;
        }
        if (i === steps.length - 1) {
            // among the children of the tag that shows it: the error, in
            // place of the blank
            const error = blank as any;
            error.componentType = "_error";
            error.state = errorComponentState(diagnostic.message, diagnostic);
            error.attributes = {};
            error.children = [];
            error.doenetAttributes = {};
            // at the reference, where the load reported it, so it is
            // reported once (a tag written with `copy="$typo"` is at the tag)
            error.position = diagnostic.position;
            error.sourceDoc = diagnostic.sourceDoc;
            delete error.extending;
            return;
        }
        // once, though the reference is kept in more than one place (an
        // index in both the path written and the path left to resolve)
        if (shown.has(errorIdx)) {
            return;
        }
        shown.add(errorIdx);
        const { holder, held } = steps[i];
        const error: SerializedComponent = {
            type: "serialized",
            componentType: "_error",
            componentIdx: nComponents++,
            state: errorComponentState(diagnostic.message, diagnostic),
            position: diagnostic.position,
            sourceDoc: diagnostic.sourceDoc,
            children: [],
            attributes: {},
            doenetAttributes: {},
        };
        after.set(held, [...(after.get(held) ?? []), error]);
        holders.add(holder);
    }

    const seen = new Set<SerializedComponent>();
    function visit(
        components: (SerializedComponent | string)[],
        steps: Step[],
        holder: SerializedComponent | undefined,
        asChild: boolean,
    ) {
        for (const component of components) {
            if (typeof component !== "object" || seen.has(component)) {
                continue;
            }
            seen.add(component);
            const here = holder
                ? [...steps, { holder, held: component, asChild }]
                : steps;
            if (referenceErrors.has(component.componentIdx)) {
                const evaluation = here[here.length - 2];
                if (
                    evaluation &&
                    !evaluation.asChild &&
                    evaluation.holder.componentType === "evaluate" &&
                    evaluation.holder.extending !== undefined
                ) {
                    // the function an `<evaluate>` made from a function
                    // reference calls (`$$f.bogus(2)`, `convertEvaluate`),
                    // held by its `function`: the reference written is the
                    // evaluation, which stands for it, so that it is in its
                    // place where `$$h(2)`, naming nothing, is
                    place(
                        evaluation.holder,
                        here.slice(0, -2),
                        component.componentIdx,
                    );
                } else {
                    place(component, here);
                }
                if (component.componentType === "_error") {
                    continue;
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component], here, component, false);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children, here, component, false);
                } else if (Array.isArray(attr.references)) {
                    visit(attr.references, here, component, false);
                }
            }
            if (component.extending) {
                const ref: any = unwrapSource(component.extending as any);
                for (const part of [
                    ...(ref?.originalPath ?? []),
                    ...(ref?.unresolvedPath ?? []),
                ]) {
                    for (const index of part?.index ?? []) {
                        visit(index.value ?? [], here, component, false);
                    }
                }
            }
            visit(component.children ?? [], here, component, true);
        }
    }
    visit(serializedComponents, [], undefined, true);

    for (const holder of holders) {
        holder.children = holder.children.flatMap((child) =>
            typeof child === "object" && after.has(child)
                ? [child, ...after.get(child)!]
                : [child],
        );
    }

    return { nComponents };
}
