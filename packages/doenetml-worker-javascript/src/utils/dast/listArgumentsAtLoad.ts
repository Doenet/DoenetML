/**
 * A list given to a function call gives its items as the arguments (D81):
 * `$$f($l)` is `$$f(2, 5)` for a list `l` of `2` and `5`, as `<evaluate
 * input="$l">` reads it. A list here is what is many things (COLL-1): a
 * `<list>` or a typed list, a `<sequence>`, a `<collect>`, a `<sort>`, a
 * `<shuffle>`, a `<repeat>`, a chooser or sampler of several; and a property
 * holding several values (`$P.xs`), which is a list too (D46 part 1 item 3:
 * `<list extend="$P.xs"/>` is a list).
 *
 * A one-shown-thing (a `<conditionalContent>`, or a `<select>` or other
 * chooser written to pick one) stands for what it shows (COLL-1, D72), so it
 * is given as the reference too, as `<evaluate input="$cc">` reads it: a list
 * shown gives its items, one value is one argument, and nothing shown (no
 * case, or an empty one, D73) gives none. Which it shows can change as the
 * document runs; the `<mathList>` reads it then.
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
 * A list whose items aren't values a function takes (`<circle>`s, `<p>`s,
 * a `<group>` of several: what the `<mathList>` takes neither as itself nor
 * through an adapter, D69) is a type mix (D47, D81 item 5): the argument is a
 * blank, with `doenet-w0203`, given as a function call's argument
 * (`$$f($cl)`) or in an `<evaluate>`'s `input` (`input="$cl"`). A list of
 * objects that stand in as a math (`<atom>`s, `<point>`s, `<line>`s) gives
 * their maths, as one of them does (`$$f($a)`). A list of booleans is left to
 * `booleanNumberMixAtLoad.ts` (`booleanAsNumber`): they are values, not
 * numbers.
 *
 * Runs after `decideListTypesAtLoad`, before the sugar.
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { documentReferents } from "./valueReferences";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { allComponents } from "./copiedAwards";
import {
    collectionTagAsWritten,
    isOnePickChooserWritten,
} from "./namesAfterCollectionsAtLoad";
import { literalText } from "./choiceErrorsAtLoad";
import { LIST_TYPES } from "../listTypes";
import type { DiagnosticRecord } from "@doenet/utils";
import { codedDiagnostic } from "../diagnostics";
import { itemReader } from "./reorderedItemsAtLoad";
import { kindOfComponentType } from "../componentKinds";
import { doenetMLReferenceAsWritten } from "../sourceLocation";

/**
 * Give each argument of a function call in `serializedComponents` that is
 * only a reference to a list as that reference, so its items are the
 * arguments (see above).
 */
export function spreadListArgumentsAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    sources?: readonly string[];
}): DiagnosticRecord[] {
    const evaluates = allComponents(serializedComponents).filter(
        (component) =>
            component.componentType === "evaluate" &&
            inputOf(component) !== undefined,
    );
    const marked = evaluates.filter((component) =>
        inputOf(component)!.children.some(
            (child) =>
                typeof child === "object" &&
                child.doenetAttributes?.functionCallArgument === true,
        ),
    );
    const diagnostics: DiagnosticRecord[] = [];
    // only references in an input may name a list
    if (
        !evaluates.some((evaluate) =>
            inputOf(evaluate)!.children.some(
                (child) =>
                    typeof child === "object" &&
                    (child.componentType === "_copy" ||
                        child.doenetAttributes?.functionCallArgument === true),
            ),
        )
    ) {
        return diagnostics;
    }

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { namesList } = listReferenceReader({
        componentInfoObjects,
        referents,
    });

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

    const reader = itemReader({ componentInfoObjects, referents });
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;
    const mathListClass = allClasses.mathList;
    const inherits = (type: string, base: string) =>
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: type,
            baseComponentType: base,
        });
    /**
     * Whether the `<mathList>` of an input takes a component of
     * `componentType`, as itself or through an adapter (D69), as its child
     * groups match it (`ChildMatcher`).
     */
    function takes(componentType: string) {
        return (mathListClass.childGroups ?? []).some((group: any) =>
            group.componentTypes.some((base: string) =>
                standsInAs(componentType, base),
            ),
        );
    }

    /**
     * Whether a component of `componentType` is a `base`, as itself or
     * through an adapter (a `<booleanInput>` is a boolean).
     */
    function standsInAs(componentType: string, base: string) {
        if (inherits(componentType, base)) {
            return true;
        }
        const childClass = allClasses[componentType];
        for (let n = 0; n < (childClass?.numAdapters ?? 0); n++) {
            const adapterType = childClass.getAdapterComponentType(
                n,
                componentInfoObjects.publicStateVariableInfo,
            );
            if (adapterType && inherits(adapterType, base)) {
                return true;
            }
        }
        return false;
    }

    // A list whose items a function doesn't take (see above).
    for (const evaluate of evaluates) {
        for (const child of inputOf(evaluate)!.children) {
            if (
                typeof child !== "object" ||
                child.componentType !== "_copy" ||
                // what a one-shown-thing shows is its own: a `<group>` of
                // several shown spreads, as in `input="$cc"`
                !namesList(child, false)
            ) {
                continue;
            }
            const { items, unknown } = reader.itemsOf(child, new Set());
            if (unknown) {
                continue;
            }
            const notTaken = items.find((item) =>
                item.kind === "several"
                    ? true
                    : allClasses[item.tag] !== undefined &&
                      !takes(item.tag) &&
                      // values that are true or false are values: a list of
                      // them is `booleanNumberMixAtLoad.ts`'s
                      // `booleanAsNumber`, which says how to count one
                      !standsInAs(item.tag, "boolean"),
            );
            if (notTaken === undefined) {
                continue;
            }
            const ref: any = unwrapSource(child.extending as any);
            const source = doenetMLReferenceAsWritten(
                ref?.originalPath,
                sources,
            );
            // an item of several components (a `<group>` of several, an
            // iteration of a `<repeat>` holding several) is its own case:
            // `$l[1]` is the whole item, which passes no property or index
            // on (COLL-3), so the message can't suggest one
            const itemType =
                notTaken.kind === "several"
                    ? "several"
                    : kindOfComponentType(notTaken.tag, componentInfoObjects)
                            ?.kind === "content"
                      ? "content"
                      : notTaken.tag;
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0203",
                    args: {
                        reason: "functionGivenNotValues",
                        source,
                        itemType,
                    },
                    position: child.position,
                    sourceDoc: child.sourceDoc,
                }),
            );
            // a blank in its place (VAL-5), as for any type mix
            // (`booleanNumberMixAtLoad.ts`)
            const blanked = child as any;
            blanked.attributes = {};
            blanked.children = [];
            blanked.state = {};
            blanked.doenetAttributes = {
                noReferent: true,
                typeMixAtLoad: true,
                typeMixSource: source,
            };
            blanked.extending = {
                Ref: {
                    nodeIdx: -1,
                    unresolvedPath: null,
                    originalPath: ref?.originalPath ?? [],
                    nodesInResolvedPath: [],
                },
            };
        }
    }
    return diagnostics;
}

/**
 * What a reference names, read from the DoenetML once the `<list>`s are
 * typed (`referents`, from `documentReferents` with `typeRepeatValues`):
 *
 * - `namesList(copy, orShowsOne)`: whether `copy`, a reference, names a
 *   list: a collection (COLL-1), a property holding several values
 *   (`$P.xs`), a list as one value, or the value of an input that is a list
 *   (`<mathInput list>`, REF-1a); or, unless `orShowsOne` is false, a
 *   one-shown-thing (D72).
 * - `showsOne(node)`: whether `node` is a one-shown-thing.
 *
 * Shared with `listsInMathAtLoad.ts`, which finds a list in a `<math>`.
 */
export function listReferenceReader({
    componentInfoObjects,
    referents,
}: {
    componentInfoObjects: ComponentInfoObjects;
    referents: ReturnType<typeof documentReferents>;
}) {
    const { componentsByIdx, copiesByCreatedIdx } = referents;
    const componentAt = (idx: number) =>
        componentsByIdx.get(idx) ?? copiesByCreatedIdx.get(idx);
    const properties = propertyTypeReader({ componentInfoObjects, referents });

    /**
     * Whether `copy`, a reference, names a list: a collection (COLL-1), or
     * a property holding several values, or a list as one value; or, unless
     * `orShowsOne` is false, a one-shown-thing (D72).
     */
    function namesList(copy: SerializedComponent, orShowsOne = true) {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        if (!ref || ref.nodeIdx < 0) {
            return false;
        }
        const path: any[] = ref.unresolvedPath ?? [];
        if (path.length === 0) {
            // an input whose value is a list (`<mathInput list>`, REF-1a)
            const referentType = referents.referentType(ref.nodeIdx);
            if (
                referentType !== undefined &&
                (
                    componentInfoObjects.allComponentClasses as Record<
                        string,
                        any
                    >
                )[referentType]?.valueListEntryType !== undefined
            ) {
                return true;
            }
            return (
                collectionTagAsWritten(
                    copy,
                    componentAt,
                    componentInfoObjects,
                ) !== undefined ||
                (orShowsOne && showsOne(componentAt(ref.nodeIdx)))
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

    /**
     * Whether `node` is a one-shown-thing (D72): a `<conditionalContent>`,
     * or a chooser written to pick one, or a reference with nothing after
     * the name to one.
     */
    function showsOne(
        node: SerializedComponent | undefined,
        seen: Set<number> = new Set(),
    ): boolean {
        if (node === undefined || seen.has(node.componentIdx)) {
            return false;
        }
        seen.add(node.componentIdx);
        if (node.componentType !== "_copy") {
            return (
                node.componentType === "conditionalContent" ||
                isOnePickChooserWritten(node, componentInfoObjects)
            );
        }
        const ref: any = node.extending
            ? unwrapSource(node.extending as any)
            : undefined;
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath ?? []).length > 0 ||
            // a copy of a chooser may pick more than one (`numToSelect`)
            node.attributes?._createComponentOfType === undefined ||
            literalText(node.attributes._createComponentOfType) !==
                "conditionalContent"
        ) {
            return false;
        }
        return showsOne(componentAt(ref.nodeIdx), seen);
    }

    return { namesList, showsOne };
}

/** The `<mathList>` an `<evaluate>` reads its inputs from, if any. */
function inputOf(evaluate: SerializedComponent) {
    const input: any = evaluate.attributes?.input;
    return input?.type === "component" && typeof input.component === "object"
        ? (input.component as SerializedComponent)
        : undefined;
}
