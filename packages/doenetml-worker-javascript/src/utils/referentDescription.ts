/**
 * What a value reference (`_ref`, see `components/abstract/ValueRef.js`)
 * needs to know about the state variable it reads on its referent. Part of
 * Doenet/DoenetML#2128.
 *
 * Computed from a live component by the `referent` dependency when a
 * reference resolves itself, and by `Copy.js` when a copy fixes a
 * reference's target as it expands.
 */

import { isListEntryArrayVariable } from "./listEntryReference";
import { listEntryVariablesByEntry } from "./listEntrySource";

export type ReferentDescription = {
    componentIdx: number;
    componentType: string;
    /** The variable's name on the referent, aliases and indices resolved. */
    variableName: string;
    /** The type a component holding this variable's value is made as. */
    createComponentOfType?: string;
    /**
     * Whether the variable is the referent's own value (`value`, or its
     * implicit prop), so that what the referent says about its value holds
     * for the reference too.
     */
    isPrimaryValue: boolean;
    /**
     * The referent's variables that travel with the referenced one, by the
     * name a parent asks for: `fixed` and the display settings with a
     * number's `value`, through the variable's
     * `addStateVariablesShadowingStateVariables` and
     * `addAttributeComponentsShadowingStateVariables` (an array entry's are
     * its array's). Only variables the referent has, and no arrays.
     */
    companions: Record<string, string>;
    /**
     * Whether the variable is a location (`isLocation`, a point's `coords`),
     * which the referent's `fixLocation` keeps from changing.
     */
    isLocation: boolean;
    /**
     * For an entry of a list component (`number3` of a `<numberList>`,
     * `isListEntryArrayVariable`), its position in the list, 1 for the
     * first. The list holds the entry while its `listEntryCountVariable` is
     * at least that.
     */
    listEntryPosition?: number;
    /**
     * For such an entry, the entries of the list's arrays holding `fixed`
     * and `fixLocation` of each entry's source (`listEntryContextArrays`)
     * that are its own (`entryFixed3`), where the list holds them entry by
     * entry (`listEntryVariablesByEntry`, NAMES-1.7).
     */
    listEntryContextVariables?: Record<string, string>;
    /**
     * Whether the variable holds `null` for having no value (`nullIsMissing`,
     * as `maxNumber` of a `<collect>` with no limit, or an `<award>`'s
     * `feedbackText` with none), so that a reference reading `null` from it
     * is missing (VALUES-1.2, VALUES-2.3). Every variable but one that opts out
     * (`nullMeansMissing`).
     */
    nullIsMissing?: boolean;
};

/**
 * Describe `variableName` of `component` for a value reference, or `null`
 * when the component has no such variable or it is a whole array (not one
 * value).
 */
export function describeReferentVariable(
    component: any,
    variableName: string,
): ReferentDescription | null {
    const stateVarObj = component?.state[variableName];
    // An entry of an array is made when first read, so one not read yet is
    // described by its array (`x1` of a `<point>` by `xs`).
    const arrayOfEntry = stateVarObj
        ? undefined
        : arrayOfUnmadeEntry(component, variableName);
    if ((!stateVarObj && !arrayOfEntry) || stateVarObj?.isArray) {
        return null;
    }

    const arrayStateVarObj = arrayOfEntry
        ? arrayOfEntry
        : stateVarObj.isArrayEntry
          ? component.state[stateVarObj.arrayStateVariable]
          : stateVarObj;
    const instructions = arrayStateVarObj?.shadowingInstructions ?? {};

    const companions: Record<string, string> = {};
    for (const shadowing of [
        instructions.addStateVariablesShadowingStateVariables,
        instructions.addAttributeComponentsShadowingStateVariables,
    ]) {
        for (const name in shadowing ?? {}) {
            const target = shadowing[name].stateVariableToShadow;
            if (name in companions || !component.state[target]) {
                continue;
            }
            if (!component.state[target].isArray) {
                companions[name] = target;
            } else if (component.state[target].companionOfEachEntry) {
                // an array holding the companion of each entry (the display
                // settings of each entry of a list): the entry's own
                const entryName = sameEntryOfArray(
                    arrayStateVarObj,
                    component.state[target],
                    variableName,
                );
                if (entryName !== undefined) {
                    companions[name] = entryName;
                }
            }
        }
    }

    // An array entry's own `createComponentOfType` is per key (an array), so
    // the type of an entry is read from its array.
    const arrayType = instructions.createComponentOfType;
    const ownType = stateVarObj?.shadowingInstructions?.createComponentOfType;
    const createComponentOfType =
        typeof arrayType === "string"
            ? arrayType
            : typeof ownType === "string"
              ? ownType
              : undefined;

    const listEntryPosition = listEntryPositionOf(
        component,
        variableName,
        stateVarObj,
        arrayStateVarObj,
    );

    return {
        componentIdx: component.componentIdx,
        componentType: component.componentType,
        variableName,
        createComponentOfType,
        isPrimaryValue:
            variableName === "value" ||
            variableName === component.constructor.variableForImplicitProp,
        companions,
        isLocation: Boolean(arrayStateVarObj?.isLocation),
        ...(listEntryPosition === undefined
            ? {}
            : {
                  listEntryPosition,
                  ...listEntryContextVariablesOf(component, listEntryPosition),
              }),
        ...(nullMeansMissing(stateVarObj) ? { nullIsMissing: true } : {}),
    };
}

/**
 * `listEntryContextVariables` of the entry at `position` (from 1) of the list
 * component `component`, when it has any.
 */
function listEntryContextVariablesOf(component: any, position: number) {
    const listEntryContextVariables = listEntryVariablesByEntry({
        list: component,
        variables: component.constructor.listEntryContextArrays,
        index: position - 1,
    });
    return listEntryContextVariables ? { listEntryContextVariables } : {};
}

/**
 * The position of `variableName` among the entries of the list component
 * `component`, when it is an entry of one of the list's arrays with one
 * value per entry; `undefined` otherwise.
 */
function listEntryPositionOf(
    component: any,
    variableName: string,
    stateVarObj: any,
    arrayStateVarObj: any,
): number | undefined {
    if (
        component.constructor.listEntryCountVariable === undefined ||
        arrayStateVarObj === stateVarObj ||
        !isListEntryArrayVariable(component, variableName)
    ) {
        return undefined;
    }
    const prefix = [...(arrayStateVarObj.entryPrefixes ?? [])]
        .sort((a: string, b: string) => b.length - a.length)
        .find((prefix: string) => variableName.startsWith(prefix));
    const varEnding =
        prefix === undefined ? "" : variableName.slice(prefix.length);
    return /^[1-9]\d*$/.test(varEnding) ? Number(varEnding) : undefined;
}

/**
 * The value of `variableName` of `component` now: the variable's, or, for
 * an entry of a one-dimensional array that has not been read yet
 * (`entryDisplayDigits2`), that entry of its array. `undefined` when the
 * component has neither.
 */
export async function currentReferentValue(
    component: any,
    variableName: string,
): Promise<any> {
    if (component?.state[variableName]) {
        return await component.stateValues[variableName];
    }
    const prefixes: Record<string, string> =
        component?.arrayEntryPrefixes ?? {};
    const prefix = Object.keys(prefixes)
        .sort((a, b) => b.length - a.length)
        .find((prefix) => variableName.startsWith(prefix));
    const index = prefix === undefined ? "" : variableName.slice(prefix.length);
    const arrayName = prefix === undefined ? undefined : prefixes[prefix];
    if (
        arrayName === undefined ||
        !/^[1-9]\d*$/.test(index) ||
        (component.state[arrayName]?.numDimensions ?? 1) !== 1
    ) {
        return undefined;
    }
    const values = await component.stateValues[arrayName];
    return Array.isArray(values) ? values[Number(index) - 1] : undefined;
}

/**
 * The array state variable of `component` that `variableName` names an
 * entry of, by the longest entry prefix it begins with, when that entry has
 * not been made yet; `undefined` otherwise.
 */
function arrayOfUnmadeEntry(component: any, variableName: string) {
    const prefixes: Record<string, string> =
        component?.arrayEntryPrefixes ?? {};
    const prefix = Object.keys(prefixes)
        .sort((a, b) => b.length - a.length)
        .find(
            (prefix) =>
                variableName.startsWith(prefix) &&
                variableName.length > prefix.length,
        );
    return prefix === undefined ? undefined : component.state[prefixes[prefix]];
}

/**
 * The name of the entry of the one-dimensional array `otherArray` at the
 * index that `variableName`, an entry of `array`, has (`entryDisplayDigits2`
 * for `math2`); `undefined` when `variableName` is not such an entry.
 */
function sameEntryOfArray(
    array: any,
    otherArray: any,
    variableName: string,
): string | undefined {
    const prefix = (array?.entryPrefixes ?? []).find((prefix: string) =>
        variableName.startsWith(prefix),
    );
    const index = prefix === undefined ? "" : variableName.slice(prefix.length);
    const otherPrefix = otherArray.entryPrefixes?.[0];
    if (!/^[1-9]\d*$/.test(index) || otherPrefix === undefined) {
        return undefined;
    }
    return `${otherPrefix}${index}`;
}

/**
 * Whether a variable holding `null` has no value, so a reference reading
 * `null` from it is missing, `＿` (VALUES-2.3, VALUES-1.2, #2460): `null` is never shown
 * to an author, and where it means "no value" the value is missing. #2483's
 * `nullIsMissing`, once an opt-in for `maxNumber` alone, is the rule: it
 * holds for every variable but one whose definition sets it to `false`.
 */
export function nullMeansMissing(stateVarObj: any): boolean {
    return Boolean(stateVarObj) && stateVarObj.nullIsMissing !== false;
}
