/**
 * The count of the items of a property that holds several values, made on
 * demand when a reference reads it (`$P.xs.numItems`,
 * `$poly.vertices.numItems`). Such a property is a list (D46 part 1 item 3,
 * LISTS-2.3), whose own property `numItems` counts its items, as a `<list
 * extend="$P.xs"/>` counts them.
 */
import { addStateVariablePlaceholder } from "./StateVariableInitializer";

/** The prefix of the variable holding the count of an array's items. */
export const PROPERTY_COUNT_PREFIX = "__numItemsOf_";

/** Whether `name` is a variable made here. */
export function isPropertyCountVariable(name: unknown) {
    return typeof name === "string" && name.startsWith(PROPERTY_COUNT_PREFIX);
}

/**
 * The type of the items of the array `arrayName` of `component`, when it
 * holds several values along one dimension (see
 * `ensurePropertyCountVariable`): the component that wraps each (a point of
 * `vertices`), else the type its class declares (a math of `xs`).
 * `undefined` otherwise.
 */
export function propertyItemType(
    component: any,
    arrayName: string,
): string | undefined {
    const array = component?.state?.[arrayName];
    const wrapped = array?.isArray ? wrappedDimensions(array) : undefined;
    if (wrapped === undefined || (array.numDimensions ?? 1) - wrapped !== 1) {
        return undefined;
    }
    const type =
        wrapped > 0
            ? array.wrappingComponents[wrapped - 1][0]
            : array.shadowingInstructions?.createComponentOfType;
    const componentType = typeof type === "string" ? type : type?.componentType;
    return typeof componentType === "string" ? componentType : undefined;
}

/**
 * The most dimensions of the entries of `array` that are wrapped into one
 * component (`wrappingComponents`, whose entry `k - 1` wraps what has `k`
 * dimensions), `0` for none.
 */
function wrappedDimensions(array: any): number {
    const wrapping: unknown[][] = array.wrappingComponents ?? [];
    for (
        let dimensions = array.numDimensions ?? 1;
        dimensions >= 1;
        dimensions--
    ) {
        if (wrapping[dimensions - 1]?.[0] !== undefined) {
            return dimensions;
        }
    }
    return 0;
}

/**
 * Give `component` the variable counting the items of its array
 * `arrayName`, if it doesn't have it yet, and return its name. The items are
 * its entries along its one dimension that isn't wrapped into a component:
 * the maths of `xs`, the points of `vertices` (each wrapping the
 * coordinates of one vertex). `undefined` for what isn't such an array: one
 * value, a property whose entries are all wrapped into one component (a
 * circle's `center`), or an array of more dimensions of items (a matrix).
 */
export function ensurePropertyCountVariable({
    core,
    component,
    arrayName,
}: {
    core: any;
    component: any;
    arrayName: string;
}): string | undefined {
    const array = component.state[arrayName];
    if (!array?.isArray) {
        return undefined;
    }
    if ((array.numDimensions ?? 1) - wrappedDimensions(array) !== 1) {
        return undefined;
    }
    const name = `${PROPERTY_COUNT_PREFIX}${arrayName}`;
    if (!(name in component.state)) {
        addStateVariablePlaceholder({
            core,
            component,
            stateVariable: name,
            definition: {
                shadowingInstructions: { createComponentOfType: "integer" },
                returnDependencies: () => ({
                    size: {
                        dependencyType: "stateVariableArraySize",
                        variableName: arrayName,
                    },
                }),
                definition: ({ dependencyValues }: any) => {
                    const size = dependencyValues.size;
                    return {
                        setValue: {
                            [name]: (Array.isArray(size) ? size[0] : size) ?? 0,
                        },
                    };
                },
            },
        });
    }
    return name;
}
