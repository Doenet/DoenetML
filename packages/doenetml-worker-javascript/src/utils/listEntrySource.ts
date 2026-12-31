/**
 * How a component made from an entry of a list of points or vectors (`$c[1]`
 * in a graph, `<point extend="$c[1]"/>`) reads a variable of the entry's
 * source from the list. `Copy.js` records, on the component, the list, the
 * entry's index and the arrays of the list holding each such variable
 * (`listEntrySource`, from `listEntrySourceVariables`).
 */

type ListEntrySource = {
    componentIdx: number;
    index: number;
    variables: Record<string, string>;
    /**
     * For a variable whose array holds an entry per entry of the list
     * (`entryFixed2`), the name of the entry for `index`, read in place of
     * the whole array, so that the component reads its own entry only and
     * not every entry's source (NAMES-1.7, `listEntryVariablesByEntry`).
     */
    entryVariables?: Record<string, string>;
};

/**
 * For each of `variables` (variable to the array of the list holding it) of
 * the list component `list` whose array is an array state variable, the name
 * of its entry `index` (from 0): `entryFixed2` for `fixed` of the second entry
 * (`index` 1) of a `<mathList>`. Arrays of the list that are plain values are
 * left out, and read whole. Read from the list itself, as a list whose class
 * is chosen when it is made (a `<collect>` or a `<sort>` of points) holds them
 * as its own class does, not as its registered one.
 */
export function listEntryVariablesByEntry({
    list,
    variables,
    index,
}: {
    list: any;
    variables: Record<string, string> | undefined;
    index: number;
}): Record<string, string> | undefined {
    const entryVariables: Record<string, string> = {};
    for (const [variable, arrayName] of Object.entries(variables ?? {})) {
        const stateVarObj = list?.state?.[arrayName];
        const prefix = stateVarObj?.isArray
            ? stateVarObj.entryPrefixes?.[0]
            : undefined;
        if (prefix !== undefined) {
            entryVariables[variable] = `${prefix}${index + 1}`;
        }
    }
    return Object.keys(entryVariables).length > 0 ? entryVariables : undefined;
}

/**
 * The dependencies by which `component` reads `variable` of its entry's
 * source from the list; none for a component not made from an entry, or for
 * a list that does not hold the variable.
 */
export function listEntrySourceDependencies(
    component: { doenetAttributes?: { listEntrySource?: ListEntrySource } },
    variable: string,
) {
    const listEntrySource = component?.doenetAttributes?.listEntrySource;
    const arrayName = listEntrySource?.variables[variable];
    if (!arrayName) {
        return {};
    }
    const entryVariable = listEntrySource.entryVariables?.[variable];
    if (entryVariable !== undefined) {
        return {
            listEntryValue: {
                dependencyType: "stateVariable",
                componentIdx: listEntrySource.componentIdx,
                variableName: entryVariable,
                variablesOptional: true,
            },
        };
    }
    return {
        listEntryValues: {
            dependencyType: "stateVariable",
            componentIdx: listEntrySource.componentIdx,
            variableName: arrayName,
            variablesOptional: true,
        },
        listEntryIndex: {
            dependencyType: "value",
            value: listEntrySource.index,
        },
    };
}

/**
 * The value read by `listEntrySourceDependencies`: the source's, or `null`
 * where the source sets none or the component is not made from an entry.
 */
export function listEntrySourceValue(dependencyValues: {
    listEntryValues?: unknown[] | null;
    listEntryIndex?: number;
    listEntryValue?: unknown;
}) {
    if ("listEntryValue" in dependencyValues) {
        return dependencyValues.listEntryValue ?? null;
    }
    if (dependencyValues.listEntryIndex === undefined) {
        return null;
    }
    return (
        dependencyValues.listEntryValues?.[dependencyValues.listEntryIndex] ??
        null
    );
}
