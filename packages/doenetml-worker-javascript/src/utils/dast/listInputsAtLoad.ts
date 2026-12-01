/**
 * `list` on a `<mathInput>` is a literal attribute, decided when the
 * document loads (TYPE-1, D81 item 3, #2709 item 2): a `<mathInput list>`
 * is made a `_mathListInput` (`MathListInput.js`), whose value is a list of
 * maths, marked as written as `<mathInput>` (`doenetAttributes.writtenAs`),
 * so messages name the tag the author wrote. `list="false"` is a plain
 * `<mathInput>`. A reference in `list` is `doenet-e0090` when the attribute
 * is read, as for any literal attribute, and the input is a plain one.
 *
 * First, before anything reads what type an input's value is.
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { attributeOf } from "./choiceErrorsAtLoad";

export function convertListInputsAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    function visit(component: SerializedComponent) {
        if (component.componentType === "mathInput") {
            const attribute: any = attributeOf(component, "list");
            if (
                attribute?.type === "primitive" &&
                attribute.primitive?.value === true
            ) {
                component.componentType = "_mathListInput";
                component.doenetAttributes = {
                    ...component.doenetAttributes,
                    writtenAs: "mathInput",
                };
            }
        }
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                visit(child);
            }
        }
        for (const attribute of Object.values(component.attributes ?? {})) {
            if (attribute.type === "component") {
                visit(attribute.component);
            }
        }
    }
    void componentInfoObjects;
    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component);
        }
    }
}
