/**
 * A list given to a function call gives its items as the arguments (D81):
 * `$$f($l)` is `$$f(2, 5)` for a list `l` of `2` and `5`, as `<evaluate
 * input="$l">` reads it. A list here is what is many things (COLL-1): a
 * `<list>` or a typed list, a `<sequence>`, a `<collect>`, a `<sort>`, a
 * `<shuffle>`, a `<repeat>`, a chooser or sampler of several; and a property
 * holding several values (`$P.xs`), which is a list too (D46 part 1 item 3:
 * `<list extend="$P.xs"/>` is a list).
 *
 * Anything else is one argument: a math, even one whose value is a list
 * (`$$f($m)`, a math is one value), an entry (`$$f($l[1])`), a property of
 * one value (`$$f($P.x)`), a `<group>` (a wrapper, not a list, COLL-3).
 *
 * `convertEvaluate` (`convertToCopy.ts`) wraps each argument in a `<math>`,
 * one input of the `<evaluate>`'s `input`, a `<mathList>`, and marks one
 * that is only a reference (`functionCallArgument`). Whether what it names
 * is a list is decided here, from the DoenetML, once the `<list>`s are
 * typed: an argument naming a list is given as the reference, unwrapped, so
 * the `<mathList>` holds the list's items.
 *
 * Runs after `decideListTypesAtLoad`, before the sugar.
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { documentReferents } from "./valueReferences";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { allComponents } from "./copiedAwards";
import { collectionTagAsWritten } from "./namesAfterCollectionsAtLoad";
import { LIST_TYPES } from "../listTypes";

/**
 * Give each argument of a function call in `serializedComponents` that is
 * only a reference to a list as that reference, so its items are the
 * arguments (see above).
 */
export function spreadListArgumentsAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const marked = allComponents(serializedComponents).filter(
        (component) =>
            component.componentType === "evaluate" &&
            inputOf(component)?.children.some(
                (child) =>
                    typeof child === "object" &&
                    child.doenetAttributes?.functionCallArgument === true,
            ),
    );
    if (marked.length === 0) {
        return;
    }

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { componentsByIdx, copiesByCreatedIdx } = referents;
    const componentAt = (idx: number) =>
        componentsByIdx.get(idx) ?? copiesByCreatedIdx.get(idx);
    const properties = propertyTypeReader({ componentInfoObjects, referents });

    /**
     * Whether `copy`, a reference, names a list: a collection (COLL-1), or
     * a property holding several values, or a list as one value.
     */
    function namesList(copy: SerializedComponent) {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        if (!ref || ref.nodeIdx < 0) {
            return false;
        }
        const path: any[] = ref.unresolvedPath ?? [];
        if (path.length === 0) {
            return (
                collectionTagAsWritten(
                    copy,
                    componentAt,
                    componentInfoObjects,
                ) !== undefined
            );
        }
        if (
            path.length !== 1 ||
            typeof path[0].name !== "string" ||
            path[0].name === ""
        ) {
            return false;
        }
        const componentType = referents.referentType(ref.nodeIdx);
        if (
            componentType === undefined ||
            componentInfoObjects.isCompositeComponent({
                componentType,
                includeNonStandard: true,
            })
        ) {
            return false;
        }
        const owner = componentAt(ref.nodeIdx);
        const property = properties.propertyTypeOf({
            componentType,
            node: owner?.componentType === "_placeholder" ? undefined : owner,
            name: path[0].name,
            numIndices: path[0].index?.length ?? 0,
        });
        if (!property || "undecided" in property) {
            return false;
        }
        return (
            property.several ||
            Object.values(LIST_TYPES).some((listType) =>
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: property.type,
                    baseComponentType: listType,
                }),
            )
        );
    }

    for (const evaluate of marked) {
        const input = inputOf(evaluate)!;
        input.children = input.children.map((child) => {
            if (
                typeof child !== "object" ||
                child.doenetAttributes?.functionCallArgument !== true
            ) {
                return child;
            }
            const reference = child.children.find(
                (grandchild) => typeof grandchild === "object",
            );
            return typeof reference === "object" && namesList(reference)
                ? reference
                : child;
        });
    }
}

/** The `<mathList>` an `<evaluate>` reads its inputs from, if any. */
function inputOf(evaluate: SerializedComponent) {
    const input: any = evaluate.attributes?.input;
    return input?.type === "component" && typeof input.component === "object"
        ? (input.component as SerializedComponent)
        : undefined;
}
