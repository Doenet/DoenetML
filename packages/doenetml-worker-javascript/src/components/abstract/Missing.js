import InlineComponent from "./InlineComponent";
import me from "math-expressions";
import { BLANK_RENDERER_TYPE, MISSING_TEXT } from "../../utils/missing";

/**
 * What is missing where there is no type to be missing as (VALUES-1.2): a bare
 * reference with no referent (`$nothing`), which is a blank with the same
 * warning as `<T extend="$nothing"/>` (REFERENCES-1.2), and a `<group>` whose source
 * is missing, which holds this in place of what it would hold. It is drawn
 * as a blank (`＿` inline, not drawn in a graph), reads as a blank in its
 * parent's text, and is missing (`valueMissing`), so it never equals
 * anything. A tag of a type whose source is missing is a missing component
 * of that type instead (`BaseComponent.isMissing`).
 */
export default class Missing extends InlineComponent {
    static componentType = "_missing";
    static rendererType = BLANK_RENDERER_TYPE;
    static excludeFromSchema = true;

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.valueMissing = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { valueMissing: true } }),
        };

        // It names nothing, as a missing component made for a reference
        // does (`BaseComponent`, `doenetAttributes.missing`), so a point,
        // vector or shape holding it alone is missing
        // (`contentNamesNothingDefinition`): an iteration of a `<repeat>`
        // copies `<point>$nothing</point>` with this in it, not a missing
        // point (VALUES-2.6, #2596).
        stateVariableDefinitions.namesNothing = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { namesNothing: true } }),
        };

        stateVariableDefinitions.text = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { text: MISSING_TEXT } }),
        };

        // What an operator reads of it among its operands (a `<sum>` or an
        // `<and>`, which take it as a blank, REFERENCES-1.1): the blank math that
        // `<math extend="$nothing"/>` holds. It can't be changed
        // (`canBeModified`), so an operator writes to its other operands.
        // (`<math extend="$nothing"/>` itself takes a written value and
        // stays missing.)
        stateVariableDefinitions.value = {
            returnDependencies: () => ({}),
            definition: () => ({
                setValue: { value: me.fromAst(MISSING_TEXT) },
            }),
        };
        stateVariableDefinitions.canBeModified = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { canBeModified: false } }),
        };
        stateVariableDefinitions.unordered = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { unordered: false } }),
        };

        return stateVariableDefinitions;
    }
}
