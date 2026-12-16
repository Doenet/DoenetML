/**
 * The one place that decides a component's `styleNumber` when none is written
 * on it or around it (INHERITANCE-1.5, #2695).
 *
 * The default is by tag, wherever the component is: style 1 for a component
 * that draws in a style's line, marker or fill colors (a class that sets
 * `static drawsInStyleColors = true`: graphical objects, charts, buttons),
 * and style 0, the page's text, for everything else.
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
 */
export function returnWhereDrawnStateVariableDefinitions() {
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
