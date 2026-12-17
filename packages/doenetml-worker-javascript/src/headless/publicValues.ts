/**
 * What the headless core reads of a component as an author would: its type
 * and its properties (public state variables). Shared by `readProperties`
 * (`./javascriptHeadlessCore.ts`) and `showReference` (`./showReference.ts`).
 */
import { removeFunctionsMathExpressionClass } from "../utils/math";

/**
 * The component a value reference (`$P.x` drawn where only its value is
 * read, `components/abstract/ValueRef.js`) is: the JavaScript core's own
 * stand-in for a component of the type it presents as.
 */
export const VALUE_REFERENCE = "_ref";

/** A component's type as an author knows it: a value reference is a
 * component of the type it presents as (`presentedComponentType`). */
export function publicComponentType(component: any): string {
    return component.componentType === VALUE_REFERENCE
        ? (component.presentedComponentType ?? component.componentType)
        : component.componentType;
}

/**
 * Whether `name` is a property of `component`: a state variable its class
 * marks public. A value reference's `value` is its referent's, and public as
 * the value of the type it presents as.
 */
export function isProperty(component: any, name: string): boolean {
    return (
        component.state[name]?.public === true ||
        (component.componentType === VALUE_REFERENCE &&
            name === "value" &&
            Boolean(component.state.value))
    );
}

/** The current value of the property `name` of `component`, as a caller
 * receives it (a math as its tree). */
export async function propertyValue(
    component: any,
    name: string,
): Promise<unknown> {
    return removeFunctionsMathExpressionClass(
        await component.stateValues[name],
    );
}
