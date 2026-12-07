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
 * document runs; the `<mathList>` reads it then. So does a name every case
 * or option declares as a list (`$$f($cc.x)`): the shown list's items.
 * A name in an iteration of a repeat (`$$f($r[1].x)`) is the one its
 * template declares: a list there gives its items. An iteration itself
 * (`$$f($r[1])`) is a wrapper of the template, so one of several
 * components is a container, as a `<group>` of several is.
 *
 * Anything else is one argument: a math, even one whose value is a list
 * (`$$f($m)`, a math is one value), an entry (`$$f($l[1])`), a property of
 * one value (`$$f($P.x)`), a `<group>` of one (a wrapper, not a list,
 * COLL-3), an input or other value whose reference is its value (`$$f($s)`
 * of a `<slider>`). A reference that is an argument by itself to what isn't a value
 * a function takes (`$$f($c)` of a `<circle>`, a `<group>` of several,
 * which is a container and not spread, D81 item 5, or a
 * one-shown-thing that can show either, a case of several components
 * among them, a wrapper of several, COLL-3) is a type mix too,
 * `doenet-w0203` at the reference, and a blank (#2731 items 19–21).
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
import { unwrapSource } from "./convertNormalizedDast";
import { allComponents } from "./copiedAwards";
import { collectionDescriber } from "./collectionsAtLoad";
import type { DiagnosticRecord } from "@doenet/utils";
import { codedDiagnostic } from "../diagnostics";
import { kindOfComponentType } from "../componentKinds";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { literalText } from "./choiceErrorsAtLoad";
import { valueTypeKey } from "./typeChangeAtLoad";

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
    // only references in an input, or in an argument, may name a list or
    // be an argument by themselves
    if (
        !evaluates.some((evaluate) =>
            inputOf(evaluate)!.children.some(
                (child) =>
                    typeof child === "object" &&
                    (child.componentType === "_copy" ||
                        (child.children ?? []).some(
                            (grandchild) =>
                                typeof grandchild === "object" &&
                                grandchild.componentType === "_copy",
                        )),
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
    const collections = collectionDescriber({
        componentInfoObjects,
        referents,
    });
    const { namesList } = collections;

    for (const evaluate of marked) {
        const input = inputOf(evaluate)!;
        noteArgumentListProperty(evaluate, input);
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
            return typeof reference === "object" &&
                (namesList(reference) ||
                    namedListsInBranches(reference) !== undefined ||
                    namedListInIteration(reference) !== undefined ||
                    standsForList(reference))
                ? reference
                : child;
        });
    }

    /**
     * Whether `copy` names a `<group>` that stands for one list (COLL-3):
     * a group of one component, a collection (`<group><mathList>1
     * 2</mathList></group>`) or a reference to one (`<group>$ml</group>`),
     * also through a group inside. It is given as the list is, so
     * `$$f($g)` is `$$f($ml)` (#2794).
     */
    function standsForList(copy: SerializedComponent): boolean {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return false;
        }
        const group = collections.componentAt(ref.nodeIdx);
        if (group?.componentType !== "group") {
            return false;
        }
        const standsFor = collections.standsFor(group);
        if (standsFor?.length !== 1 || !("componentType" in standsFor[0])) {
            return false;
        }
        const only = standsFor[0] as SerializedComponent;
        return only.componentType === "_copy"
            ? namesList(only, false)
            : collections.isCollection(only);
    }

    /**
     * For a function call of one argument that is a reference by name
     * alone to a point, a vector or a math (`$$f($P)`), whether its entries
     * can be named (`argumentNamesEntries`: `$P.x`, `$P[1]`), and the
     * property listing them, if it has one (`argumentListProperty`: `xs` of
     * a point, `list` of a math), so that a message about an argument count
     * the function doesn't take can suggest them (`$$f($P.x, $P.y)`,
     * `$$f($P.xs)`, `Evaluate.js`). A property (`$P.coords`) names no
     * component, and `$P.coords.x` names nothing, so it is not marked.
     */
    function noteArgumentListProperty(
        evaluate: SerializedComponent,
        input: { children: (SerializedComponent | string)[] },
    ) {
        const args = input.children.filter(
            (child) => typeof child === "object",
        ) as SerializedComponent[];
        if (
            args.length !== 1 ||
            args[0].doenetAttributes?.functionCallArgument !== true
        ) {
            return;
        }
        const references = (args[0].children ?? []).filter(
            (grandchild) => typeof grandchild === "object",
        ) as SerializedComponent[];
        const ref: any =
            references.length === 1 && references[0].extending
                ? unwrapSource(references[0].extending as any)
                : undefined;
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return;
        }
        const type = referents.referentType(ref.nodeIdx);
        const isOfType = (baseComponentType: string) =>
            type !== undefined &&
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: type,
                baseComponentType,
            });
        if (!isOfType("point") && !isOfType("vector") && !isOfType("math")) {
            return;
        }
        // (a vector has no such property: `$v.xs` names nothing, and
        // `$v.displacement` is one value)
        const property = isOfType("point")
            ? "xs"
            : type === "math"
              ? "list"
              : undefined;
        evaluate.doenetAttributes = {
            ...evaluate.doenetAttributes,
            argumentNamesEntries: true,
            ...(property ? { argumentListProperty: property } : {}),
        };
    }

    /**
     * The lists `copy` names when it is a name that every case or option
     * of the one-shown-thing it follows declares as a list (`$cc.x`,
     * `$s.x`), so the shown one's items are the arguments, as `<evaluate
     * input="$cc.x">` reads them; `undefined` otherwise, as for a name
     * declared twice in a branch, or as something else in any, or as lists
     * whose items are of types that differ (a list of maths in one case and
     * of circles in another), which is the every-branch error
     * (`doenet-e0094`, `typeChangeAtLoad.ts`), as for the reference alone.
     */
    function namedListsInBranches(
        copy: SerializedComponent,
    ): SerializedComponent[] | undefined {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        const path: any[] = ref?.unresolvedPath ?? [];
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            path.length !== 1 ||
            typeof path[0].name !== "string" ||
            path[0].name === "" ||
            (path[0].index ?? []).length > 0
        ) {
            return undefined;
        }
        const owner = collections.componentAt(ref.nodeIdx);
        if (!owner || !collections.showsOne(owner)) {
            return undefined;
        }
        const lists: SerializedComponent[] = [];
        for (const branch of owner.children ?? []) {
            if (typeof branch !== "object") {
                continue;
            }
            if (!BRANCHES.includes(branch.componentType)) {
                return undefined;
            }
            const named = namedIn(branch.children ?? [], path[0].name);
            if (named.length !== 1 || !collections.isCollection(named[0])) {
                return undefined;
            }
            lists.push(named[0]);
        }
        const itemTypes = lists.map((list) => {
            const itemType = collections.itemTypeOf(list);
            return itemType === undefined ? undefined : valueTypeKey(itemType);
        });
        if (
            itemTypes.every((itemType) => itemType !== undefined) &&
            new Set(itemTypes).size > 1
        ) {
            return undefined;
        }
        return lists.length > 0 ? lists : undefined;
    }

    /**
     * What `copy` names in an iteration of a `<repeat>` or
     * `<repeatForSequence>` (`$r[1]`, `$r[1].x`, whatever the index): every
     * iteration holds what its template holds, so `$r[1]` is a wrapper of
     * the template (`iteration`, the repeat, whose items are one
     * iteration's), and `$r[1].x` the component of that name written there
     * (`named`), not in a repeat inside, whose names are its own (NAME-3).
     * `undefined` for any other reference, or a name written there other
     * than once.
     */
    function inIteration(
        copy: SerializedComponent,
    ):
        | { iteration: SerializedComponent }
        | { named: SerializedComponent }
        | undefined {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        const path: any[] = ref?.unresolvedPath ?? [];
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            path[0]?.name !== "" ||
            (path[0].index ?? []).length !== 1
        ) {
            return undefined;
        }
        const repeat = collections.componentAt(ref.nodeIdx);
        if (
            !repeat ||
            repeat.extending !== undefined ||
            !["repeat", "repeatForSequence"].includes(repeat.componentType)
        ) {
            return undefined;
        }
        if (path.length === 1) {
            return { iteration: repeat };
        }
        if (
            path.length !== 2 ||
            typeof path[1].name !== "string" ||
            path[1].name === "" ||
            (path[1].index ?? []).length > 0
        ) {
            return undefined;
        }
        const named = namedIn(
            (repeat.children ?? []).filter(
                (child) =>
                    typeof child !== "object" ||
                    child.componentType !== "_repeatSetup",
            ),
            path[1].name,
        );
        return named.length === 1 ? { named: named[0] } : undefined;
    }

    /**
     * The list `copy` names in an iteration of a repeat (`$$f($r[1].x)` of
     * a `<mathList name="x">` in its template), whose items are the
     * arguments, as `<evaluate input="$r[1].x">` reads them; `undefined`
     * otherwise.
     */
    function namedListInIteration(
        copy: SerializedComponent,
    ): SerializedComponent | undefined {
        const found = inIteration(copy);
        return found &&
            "named" in found &&
            collections.isCollection(found.named)
            ? found.named
            : undefined;
    }

    const reader = collections.reader;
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

    /**
     * Whether a reference by itself to the one component `item` gives its
     * value, of a type a function takes: an input or other value whose
     * reference is its value (`variableForImplicitProp`, the copy's
     * `implicitProp`), as `$$f($s)` of a `<slider>` or `<choiceInput>` is
     * given its value. A value whose type is decided only as the document
     * runs is given as it is.
     */
    function givesItsValue(item: { tag: string; propertyTypes?: any }) {
        const itemClass = allClasses[item.tag];
        const implicitProp = itemClass?.variableForImplicitProp;
        if (!itemClass?.isValue || typeof implicitProp !== "string") {
            return false;
        }
        const valueType =
            item.propertyTypes?.[implicitProp] ??
            componentInfoObjects.publicStateVariableInfo[item.tag]
                ?.stateVariableDescriptions[implicitProp]
                ?.createComponentOfType;
        return (
            typeof valueType !== "string" ||
            allClasses[valueType] === undefined ||
            takes(valueType) ||
            standsInAs(valueType, "boolean")
        );
    }

    // A list whose items a function doesn't take, or a reference that is
    // an argument by itself to what isn't a value (see above).
    for (const evaluate of evaluates) {
        for (const { child, form } of argumentReferences(
            inputOf(evaluate)!.children,
        )) {
            const lists = namedListsInBranches(child);
            // in an iteration of a repeat: the items of the component of
            // that name written in its template, or of one iteration, a
            // wrapper of the template (an iteration of several is one
            // item of several, as a `<group>` of several is)
            const iterated = inIteration(child);
            const { items, unknown } = lists
                ? {
                      items: lists.flatMap(
                          (list) => reader.itemsOf(list, new Set()).items,
                      ),
                      unknown: lists.some(
                          (list) => reader.itemsOf(list, new Set()).unknown,
                      ),
                  }
                : iterated
                  ? reader.itemsOf(
                        "named" in iterated
                            ? iterated.named
                            : iterated.iteration,
                        new Set(),
                    )
                  : reader.itemsOf(child, new Set());
            if (unknown) {
                continue;
            }
            const notTaken = items.find((item) =>
                item.kind === "several"
                    ? // several components are a container, not spread
                      // (D81 item 5): a `<group>` of several, and a case or
                      // option of several, a wrapper of several (COLL-3)
                      // as what a one-shown-thing shows. A list it shows is
                      // one item, a list, and spreads.
                      form !== "shown" || item.how !== "emptyContent"
                    : allClasses[item.tag] !== undefined &&
                      !(form !== "list" && givesItsValue(item)) &&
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
                        form,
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

    /**
     * The references among `children`, an `<evaluate>`'s inputs, read as
     * arguments: one naming a list (`$$f($l)`, `input="$l"`, also in
     * brackets, `$$f(($l))`), and one that is an argument by itself
     * (`$$f($c)`, `input="$c"`), which may name one component or what a
     * one-shown-thing shows (`form`).
     */
    function argumentReferences(children: (SerializedComponent | string)[]) {
        const found: {
            child: SerializedComponent;
            form: "list" | "one" | "shown";
        }[] = [];
        const add = (child: SerializedComponent, alone: boolean) => {
            if (child.componentType !== "_copy") {
                return;
            }
            if (
                namesList(child, false) ||
                namedListsInBranches(child) !== undefined ||
                namedListInIteration(child) !== undefined
            ) {
                found.push({ child, form: "list" });
            } else if (alone) {
                const ref: any = unwrapSource(child.extending as any);
                const shown =
                    ref &&
                    ref.nodeIdx >= 0 &&
                    (ref.unresolvedPath ?? []).length === 0 &&
                    collections.showsOne(collections.componentAt(ref.nodeIdx));
                found.push({ child, form: shown ? "shown" : "one" });
            }
        };
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            if (child.componentType === "_copy") {
                add(child, true);
                continue;
            }
            const inner = (child.children ?? []).filter(
                (grandchild): grandchild is SerializedComponent =>
                    typeof grandchild === "object",
            );
            for (const grandchild of inner) {
                add(
                    grandchild,
                    child.doenetAttributes?.functionCallArgument === true,
                );
            }
        }
        return found;
    }
}

/** The branches of a one-shown-thing. */
const BRANCHES = ["case", "else", "option"];

/**
 * The components named `name` written in `components`, outside the
 * template of a repeat there, whose names are its own.
 */
function namedIn(
    components: (SerializedComponent | string)[],
    name: string,
): SerializedComponent[] {
    const found: SerializedComponent[] = [];
    for (const component of components) {
        if (typeof component !== "object") {
            continue;
        }
        const nameAttribute = component.attributes?.name;
        if (nameAttribute && literalText(nameAttribute) === name) {
            found.push(component);
        } else if (
            component.componentType !== "repeat" &&
            component.componentType !== "repeatForSequence"
        ) {
            found.push(...namedIn(component.children ?? [], name));
        }
    }
    return found;
}

/** The `<mathList>` an `<evaluate>` reads its inputs from, if any. */
function inputOf(evaluate: SerializedComponent) {
    const input: any = evaluate.attributes?.input;
    return input?.type === "component" && typeof input.component === "object"
        ? (input.component as SerializedComponent)
        : undefined;
}
