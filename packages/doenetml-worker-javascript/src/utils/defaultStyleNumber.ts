/**
 * The one place that decides a component's `styleNumber` when none is written
 * on it or around it (INHERITANCE-1.5, #2695).
 *
 * The default is by tag, wherever the component is: style 1 for a component
 * that draws in a style's line, marker or fill colors (a class that sets
 * `static drawsInStyleColors = true`: graphical objects, functions, charts,
 * buttons), and style 0, the page's text, for everything else.
 *
 * Style 0 draws no graphics, so such a component doesn't inherit it: a 0 set
 * around it stops there, and it takes its own default, 1. (A `styleNumber="0"`
 * written on it is an error at load, `graphicalStyleNumberAtLoad.ts`.)
 */
import { returnTextStyleWhereDrawnStateVariableDefinition } from "@doenet/utils";

export const PAGE_TEXT_STYLE = 0;
export const GRAPHICAL_DEFAULT_STYLE = 1;

export function defaultStyleNumber(componentClass: {
    drawsInStyleColors?: boolean;
}): number {
    return componentClass.drawsInStyleColors
        ? GRAPHICAL_DEFAULT_STYLE
        : PAGE_TEXT_STYLE;
}

/**
 * The style numbers a component doesn't inherit from around it
 * (`fallBackIgnoresValues` of its `styleNumber` attribute).
 */
export function styleNumbersNotInherited(componentClass: {
    drawsInStyleColors?: boolean;
}): number[] {
    return componentClass.drawsInStyleColors ? [PAGE_TEXT_STYLE] : [];
}

/**
 * `styleNumberWhereDrawn` and `textStyleWhereDrawn`, of a graphical object
 * drawn as text outside a graph (`drawnAsTextOutsideGraph`) and of a list of
 * them, whose entries are drawn so: that text is in the text color of its
 * container's style, as a `<text>` there would be, the style number a
 * `<text>` in its place would have. Its own `styleNumber`, written or
 * default, doesn't color that text (INHERITANCE-1.5, #2695).
 *
 * They aren't among the class's state variables: a component gets them on
 * demand (`whereDrawnStateVariablesOnDemand`), only where they are read, so
 * an object in a graph has neither them nor their dependencies.
 */
function returnWhereDrawnStateVariableDefinitions(): Record<string, any> {
    return {
        styleNumberWhereDrawn: {
            returnDependencies: () => ({
                // A reference (`$P`) or an `extend` is a `_copy`, which has
                // no style number: read the container it is in.
                sourceCompositeStyleNumber: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "styleNumber",
                    throughCopies: true,
                },
                parentStyleNumber: {
                    dependencyType: "parentStateVariable",
                    variableName: "styleNumber",
                },
            }),
            definition({
                dependencyValues,
                usedDefault,
            }: {
                dependencyValues: Record<string, number | null | undefined>;
                usedDefault: Record<string, boolean>;
            }) {
                let styleNumberWhereDrawn = PAGE_TEXT_STYLE;
                if (
                    dependencyValues.sourceCompositeStyleNumber != null &&
                    !usedDefault.sourceCompositeStyleNumber
                ) {
                    styleNumberWhereDrawn =
                        dependencyValues.sourceCompositeStyleNumber;
                } else if (
                    dependencyValues.parentStyleNumber != null &&
                    !usedDefault.parentStyleNumber
                ) {
                    styleNumberWhereDrawn = dependencyValues.parentStyleNumber;
                }
                return { setValue: { styleNumberWhereDrawn } };
            },
        },
        ...returnTextStyleWhereDrawnStateVariableDefinition(),
    };
}

type DrawnAsTextClass = {
    drawnAsTextOutsideGraph?: boolean;
    entriesDrawnAsTextOutsideGraph?: boolean;
};

/**
 * Whether a component of `componentClass`, or each entry of a list of that
 * class (`entriesDrawnAsTextOutsideGraph`), is drawn as text outside a graph.
 */
function hasTextDrawnOutsideGraph(componentClass: DrawnAsTextClass) {
    return Boolean(
        componentClass.drawnAsTextOutsideGraph ||
        componentClass.entriesDrawnAsTextOutsideGraph,
    );
}

const WHERE_DRAWN_STATE_VARIABLES = [
    "styleNumberWhereDrawn",
    "textStyleWhereDrawn",
];

/**
 * The definition of `stateVariable`, when it is one of the where-drawn state
 * variables and `componentClass` is drawn as text outside a graph, as
 * `createOnDemandStateVariableDefinitions` returns it; otherwise none. It is
 * made when something reads it: the renderer of an object drawn as text
 * (`rendererVariablesOnDemand`), or the component that stands for the object
 * in prose (an adapter, `createAdapterStateVariableDefinitions`).
 */
export function whereDrawnStateVariablesOnDemand(
    componentClass: DrawnAsTextClass,
    stateVariable: string,
): [string, Record<string, any>][] {
    if (
        !hasTextDrawnOutsideGraph(componentClass) ||
        !WHERE_DRAWN_STATE_VARIABLES.includes(stateVariable)
    ) {
        return [];
    }
    return [
        [
            stateVariable,
            returnWhereDrawnStateVariableDefinitions()[stateVariable],
        ],
    ];
}

/**
 * Whether `component`, of a class drawn as text outside a graph (or a list
 * whose entries are), is drawn as text where it is: it isn't inside a
 * `<graph>`, as `doenet-i0067` decides at load
 * (`graphicalStyleNumberAtLoad.ts`).
 */
export function isDrawnAsText(component: any): boolean {
    if (!hasTextDrawnOutsideGraph(component.constructor)) {
        return false;
    }
    if (component._isDrawnAsText === undefined) {
        component._isDrawnAsText = !(component.ancestors ?? []).some(
            (ancestor: any) =>
                component.componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType:
                        ancestor.componentClass.componentType,
                    baseComponentType: "graph",
                }),
        );
    }
    return component._isDrawnAsText;
}

/**
 * The state variables the renderer of `component` reads that it makes on
 * demand (`RendererInstructionBuilder`): `textStyleWhereDrawn` where it is
 * drawn as text, none in a graph.
 */
export function whereDrawnRendererVariablesOnDemand(component: any): string[] {
    return isDrawnAsText(component) ? ["textStyleWhereDrawn"] : [];
}

const rendererVariablesOfClass = new WeakMap<object, Record<string, any>>();

/**
 * The variables whose change queues an update of the renderer of a component
 * of `componentClass` (`Core.rendererVariablesOf`): its class's renderer
 * variables and `onDemand`, the ones it makes on demand where its renderer
 * reads them (`textStyleWhereDrawn` where it is drawn as text,
 * `labelTextStyle` where it has a label). `onDemand` is the same for every
 * component of a class.
 */
export function rendererVariablesWithOnDemand(
    componentClass: any,
    onDemand: string[],
) {
    const cached = rendererVariablesOfClass.get(componentClass);
    if (cached !== undefined) {
        return cached;
    }
    const variables: Record<string, any> = {
        ...componentClass.returnStateVariableInfo({
            onlyForRenderer: true,
        }).stateVariableDescriptions,
    };
    for (const name of onDemand) {
        variables[name] = true;
    }
    rendererVariablesOfClass.set(componentClass, variables);
    return variables;
}

/**
 * {@link rendererVariablesWithOnDemand} of a class whose renderer reads
 * `textStyleWhereDrawn`, which it has only where it is drawn as text.
 */
export function rendererVariablesWithWhereDrawn(componentClass: any) {
    return rendererVariablesWithOnDemand(componentClass, [
        "textStyleWhereDrawn",
    ]);
}
