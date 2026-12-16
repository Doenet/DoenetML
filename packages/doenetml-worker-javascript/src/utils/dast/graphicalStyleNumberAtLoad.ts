/**
 * What a `styleNumber` written on a graphical object does, decided when the
 * document loads (INHERITANCE-1.5, #2695):
 *
 * - `doenet-e0108`, an error at the attribute: `styleNumber="0"` on a
 *   component that draws in a style's colors (`drawsInStyleColors`). Style 0
 *   is the page's text, which draws no graphics. The attribute is left out,
 *   so the object has its default, style 1 (a 0 set around it isn't
 *   inherited either, `utils/defaultStyleNumber.ts`).
 * - `doenet-i0067`, an info at the attribute: a `styleNumber` written on an
 *   object that is drawn as text where it is written, outside a graph
 *   (`drawnAsTextOutsideGraph`: a point's coordinates, a vector, a line's
 *   equation, an angle, a function's formula). That text is in its container's text color, as a `<text>`
 *   there would be, so the style number doesn't color it; a `<text
 *   styleNumber>` around it does. Only where it is written: a reference such
 *   as `$P` that carries its source's `styleNumber` says nothing.
 *
 * What is in a `<setup>` isn't drawn, so it gets no info. A `styleNumber`
 * written with a reference decides nothing at load for the error.
 */
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { UnflattenedComponent } from "./intermediateTypes";
import type { ComponentInfoObjects } from "../componentInfoObjects";

export function graphicalStyleNumberAtLoad({
    components,
    componentInfoObjects,
}: {
    components: (UnflattenedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}): DiagnosticRecord[] {
    const diagnostics: DiagnosticRecord[] = [];

    const isOfType = (componentType: string, baseComponentType: string) =>
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType,
        });

    function visit(
        component: UnflattenedComponent,
        inGraph: boolean,
        inSetup: boolean,
    ) {
        const componentClass: any =
            componentInfoObjects.allComponentClasses[component.componentType];
        const attribute = Object.prototype.hasOwnProperty.call(
            component.attributes,
            "styleNumber",
        )
            ? component.attributes.styleNumber
            : undefined;

        if (componentClass && attribute) {
            const literal = attribute.children.every(
                (child) => typeof child === "string",
            )
                ? attribute.children.join("").trim()
                : undefined;

            if (
                componentClass.drawsInStyleColors &&
                literal !== undefined &&
                literal !== "" &&
                Number.isFinite(Number(literal)) &&
                Math.round(Number(literal)) === 0
            ) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "error",
                        code: "doenet-e0108",
                        args: {
                            componentType:
                                component.authoredComponentType ??
                                component.componentType,
                        },
                        position: attribute.position,
                        sourceDoc: attribute.sourceDoc,
                    }),
                );
                delete component.attributes.styleNumber;
            } else if (
                componentClass.drawnAsTextOutsideGraph &&
                !inGraph &&
                !inSetup
            ) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "info",
                        code: "doenet-i0067",
                        args: {
                            componentType:
                                component.authoredComponentType ??
                                component.componentType,
                            styleNumber: literal || "…",
                        },
                        position: attribute.position,
                        sourceDoc: attribute.sourceDoc,
                    }),
                );
            }
        }

        const childInGraph =
            inGraph || isOfType(component.componentType, "graph");
        const childInSetup =
            inSetup || isOfType(component.componentType, "setup");
        for (const child of component.children) {
            if (typeof child !== "string") {
                visit(child, childInGraph, childInSetup);
            }
        }
    }

    for (const component of components) {
        if (typeof component !== "string") {
            visit(component, false, false);
        }
    }

    return diagnostics;
}
