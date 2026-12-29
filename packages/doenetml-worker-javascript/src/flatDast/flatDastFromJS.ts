import type {
    DastError,
    FlatDastElement,
    FlatDastElementContent,
    FlatDastRootWithErrors,
} from "./types";
import {
    applyCompositeListWrapping,
    type ChildContent,
    type CompositeReplacementRange,
} from "./compositeListWrapping";
import { elementRename, propRename } from "./jsRustConversions/_general-rename";
import { booleanInputJsToRust } from "./jsRustConversions/booleanInput";
import { pointJsToRust } from "./jsRustConversions/point";
import { refJsToRust } from "./jsRustConversions/ref";
import { sectionJsToRust as divisionJsToRust } from "./jsRustConversions/section";
import { figureJsToRust } from "./jsRustConversions/figure";
import { tableJsToRust } from "./jsRustConversions/table";
import { textJsToRust } from "./jsRustConversions/text";

// types for the output of the JS core
export type ComponentInstruction = {
    actions: Record<string, { actionName: string; componentIdx: number }>;
    componentIdx: number;
    componentType: string;
    effectiveIdx: number;
    id: string;
    rendererType: string;
};

export type UpdateInstruction = {
    // The JS core emits `"updateRendererStates"` for every batch, including the
    // initial render. Consumers ignore this field and read
    // `rendererStatesToUpdate` directly.
    instructionType: "updateRendererStates";
    rendererStatesToUpdate: RendererStateToUpdate[];
};

export type RendererStateToUpdate = {
    componentIdx: number;
    // The renderer type of the component. The JS core includes this on every
    // renderer-state entry, but the converters select fixups by
    // `componentIdx -> name` and never read it, so it is optional here.
    rendererType?: string;
    // The JS core pushes `null` placeholders for children that are absent
    // (e.g. an unrendered conditional branch), so entries may be `null`.
    childrenInstructions?: (ComponentInstruction | string | null)[];
    stateValues: Record<string, unknown>;
};

/**
 * Convert a single child instruction from the JS core into the
 * `FlatDastElementContent` form expected by the rust core / `doenetml-prototype`.
 *
 * Component children become `{ id, annotation: "original" }`; text children are
 * passed through as raw strings. As a side effect, any component child's string
 * id is recorded in `doenetIdToComponentIdx` so that later fixups (e.g. `ref`)
 * can map a JS string id back to its `componentIdx`.
 *
 * Shared by both the initial converter (`flatDastFromJS`) and the update
 * converter (`flatDastUpdateFromJS`) so the two paths cannot drift.
 */
export function childInstructionToContent(
    childInstruction: ComponentInstruction | string,
    doenetIdToComponentIdx: Record<string, number>,
): FlatDastElementContent {
    if (typeof childInstruction === "string") {
        return childInstruction;
    }
    doenetIdToComponentIdx[childInstruction.id] = childInstruction.componentIdx;
    return {
        id: childInstruction.componentIdx,
        annotation: "original",
    };
}

/**
 * Record on an element's `data` the component it was adapted from, when the
 * JS core draws it for another component: a child instruction's
 * `effectiveIdx` differs from its `componentIdx` (e.g. a `<function>` in a
 * graph is drawn by a `<curve>` adapted from it). Set as
 * `data.adapted_from`, and only when the two differ.
 *
 * Shared by `flatDastFromJS` and `flatDastUpdateFromJS`.
 */
export function setAdaptedFrom(
    data: FlatDastElement["data"],
    childInstruction: Pick<
        ComponentInstruction,
        "componentIdx" | "effectiveIdx"
    >,
) {
    const { componentIdx, effectiveIdx } = childInstruction;
    if (typeof effectiveIdx === "number" && effectiveIdx !== componentIdx) {
        data.adapted_from = effectiveIdx;
    } else {
        delete data.adapted_from;
    }
}

/**
 * Apply the per-component JS->Rust prop fixups to a single element, mutating
 * `element` (and its `data.props`) in place.
 *
 * The fixup is selected by the element's `name`. Factored out of
 * `flatDastFromJS` so the initial render and the update path
 * (`flatDastUpdateFromJS`) apply identical transformations and cannot drift.
 */
export function applyElementJsToRustFixups(
    element: DastError | FlatDastElement,
    doenetIdToComponentIdx: Record<string, number>,
) {
    if (element?.type !== "element" || !element.data.props) {
        return;
    }

    switch (element.name) {
        case "angle":
            propRename(element.data.props, {
                latexForRenderer: "latex",
            });
            break;
        case "cell":
            propRename(element.data.props, {
                inHeader: "header",
            });
            break;
        case "booleanInput":
            booleanInputJsToRust(element.data.props);
            break;
        case "text":
            textJsToRust(element.data.props);
            break;
        // Every sectioning component draws as a division: its kind stays
        // in `divisionType`.
        case "aside":
        case "article":
        case "section":
        case "subsection":
        case "subsubsection":
        case "problem":
        case "exercise":
        case "example":
        case "theorem":
        case "note":
        case "proof":
        case "question":
        case "activity":
        case "paragraphs":
            divisionJsToRust(element.data.props, element);
            if (element.name === "section") {
                elementRename(element, "division");
            }
            break;
        case "figure":
            figureJsToRust(element.data.props, element);
            break;
        case "table":
            tableJsToRust(element.data.props, element);
            break;
        // An endpoint and an equilibrium point are drawn by the point's
        // renderer, from the same coordinates.
        case "point":
        case "endpoint":
        case "equilibriumPoint":
            pointJsToRust(element.data.props);
            break;
        case "ref":
            refJsToRust(element.data.props, doenetIdToComponentIdx);
            break;
        case "coords":
            elementRename(element, "math");
            break;
    }
}

/**
 * Transform the initial output from the JS core, i.e., `documentToRender` and `updateInstructions`
 * into the `FlatDastRoot` structure produced by the rust core and expected by `doenetml-prototype`.
 */
export function flatDastFromJS(
    documentToRender: ComponentInstruction,
    updateInstructions: UpdateInstruction[],
): FlatDastRootWithErrors {
    const rendererStates = updateInstructions[0].rendererStatesToUpdate;

    const elements: (DastError | FlatDastElement)[] = [];

    // Elements are keyed by `componentIdx`. A component the JS core draws
    // for another (its `effectiveIdx` differs) records that component in
    // `data.adapted_from` (see `setAdaptedFrom`).

    // DAST uses componentIdx as the id for components. Doenet's JS core
    // creates strings (sometimes based on the `name` attribute given to the component)
    // We need a way to find the componentIdx from a given string id.
    const doenetIdToComponentIdx: Record<string, number> = {
        [documentToRender.id]: documentToRender.componentIdx,
    };

    elements[documentToRender.componentIdx] = {
        type: "element",
        name: documentToRender.componentType,
        attributes: {},
        children: [],
        data: {
            id: documentToRender.componentIdx,
            action_names: Object.keys(documentToRender.actions),
        },
    };

    for (const rendererState of rendererStates) {
        let element = elements[rendererState.componentIdx];

        if (!element) {
            element = elements[rendererState.componentIdx] = {
                type: "element",
                name: "",
                attributes: {},
                children: [],
                data: {
                    id: rendererState.componentIdx,
                },
            };
        }

        // XXX handle error
        if (element.type === "element") {
            element.data.props = rendererState.stateValues;

            if (rendererState.childrenInstructions) {
                // Keep child slots aligned with the child-instruction index
                // space (null placeholders included) so the
                // `_compositeReplacementActiveRange` indices line up.
                const childContents: ChildContent[] = [];

                for (const childInstruction of rendererState.childrenInstructions) {
                    if (childInstruction == null) {
                        childContents.push(null);
                        continue;
                    }

                    childContents.push(
                        childInstructionToContent(
                            childInstruction,
                            doenetIdToComponentIdx,
                        ),
                    );

                    if (typeof childInstruction === "string") {
                        continue;
                    }

                    const child = elements[childInstruction.componentIdx];

                    if (!child) {
                        const newChild: FlatDastElement = {
                            type: "element",
                            name: childInstruction.componentType,
                            attributes: {},
                            children: [],
                            data: {
                                id: childInstruction.componentIdx,
                                action_names: Object.keys(
                                    childInstruction.actions,
                                ),
                            },
                        };
                        setAdaptedFrom(newChild.data, childInstruction);
                        elements[childInstruction.componentIdx] = newChild;
                    } else if (child.type === "element") {
                        // XXX: handle DastError
                        child.name = childInstruction.componentType;
                        child.data.id = childInstruction.componentIdx;
                        child.data.action_names = Object.keys(
                            childInstruction.actions,
                        );
                        setAdaptedFrom(child.data, childInstruction);
                    }
                }

                // Wrap composite replacement ranges in synthetic `<asList>`
                // (and, where nesting requires grouping, `<_fragment>`) parents
                // so the prototype renderers reproduce the commas the doenetml
                // renderers add via `addCommasForCompositeRanges`.
                const { children, wrapperElements } =
                    applyCompositeListWrapping(
                        childContents,
                        rendererState.stateValues
                            ?._compositeReplacementActiveRange as
                            CompositeReplacementRange[] | undefined,
                    );
                element.children = children;
                for (const wrapper of wrapperElements) {
                    elements[wrapper.data.id] = wrapper;
                }
            }
        }
    }

    // Make transformations for JS data to rust data specific to particular elements
    for (const element of elements) {
        applyElementJsToRustFixups(element, doenetIdToComponentIdx);
    }

    const flat_root: FlatDastRootWithErrors = {
        type: "root",
        children: [
            { id: documentToRender.componentIdx, annotation: "original" },
        ],
        elements,
        warnings: [],
    };

    return flat_root;
}
