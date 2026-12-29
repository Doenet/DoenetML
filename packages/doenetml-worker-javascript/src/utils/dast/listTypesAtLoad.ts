/**
 * The entry type of each `<list>`, decided from the DoenetML when the
 * document loads (LISTS-1.8, TYPES-1.1), before the sugar, which
 * splits a list's text by its type:
 *
 * 1. a literal `type`, matched exactly (TYPES-2.5), naming (LISTS-2.8,
 *    `listTypeNamed`) a value type (`math`, `number`, `text`, `boolean`),
 *    the tag of an object (`point`, `polygon`, `atom`), or `content`. A value
 *    type says how the entries are read and held: integer, number and math
 *    are one type (LISTS-2.5), so a `<number>` in a math list, or a `<math>` in a
 *    number list (holding its numerical value), is no error. An object tag
 *    admits that tag and the tags built on it, by the tag written (TYPES-2.1):
 *    a list of `polygon`s takes a `<triangle>`, a list of `triangle`s no
 *    `<polygon>`. `content` admits any content (LISTS-2.5);
 * 2. else the components in it (`<list><point/>…</list>`, `<list>$P
 *    $Q</list>`, a list or a collection flattened into its items, as a
 *    `<shuffle>` reads them, `reorderedItemsAtLoad.ts`), with text beside
 *    them read as their type: maths, or maths beside numbers, are a math
 *    list, and numbers alone a number list;
 * 3. else math, for text alone (`<list>1, 2, 3</list>`, TYPES-2.6), and
 *    for items whose type can't be read here (a name in a repeat inside a
 *    repeat, `$r[1].inner[1].a`), with a warning naming the first such item
 *    and suggesting `type` (`doenet-w0213`). Not for an item that is a
 *    diagnostic of its own (a property that doesn't exist, a name the
 *    branches declare with different tags, `doenet-e0094`), which gives no
 *    items here, nor for an entry of a list being decided (`$l[1]` in `l`,
 *    or two lists reading each other's): a list whose items are only text
 *    and such entries waits for the lists it reads, and takes their type.
 *
 * A reference in a list to a `<slider>` or `<choiceInput>` is read with
 * the type of its value (`$s` a `<number>`, REFERENCES-1.3), decided here as the
 * pass after the sugar decides it (`propertyTypesAtLoad.ts`, TYPES-2.1), once
 * the lists it holds are decided. An input written in a list is not a
 * value but an error, made so before this pass
 * (`inputsWrittenWhereNotShownAtLoad`, `doenet-e0100`), which gives the
 * list no type and nothing more to report. Every list has a type, also
 * when empty (`<list/>` is a list of maths, LISTS-1.8): an empty list adds no
 * items, but takes part in the type of a list holding it with its type
 * (`<list>$tl <math>1</math></list>` of an empty `<textList>` is
 * `doenet-e0076`). A `<list>` with no `type` and nothing written in it,
 * written directly as an item of a `<list>` or typed list, takes that
 * list's type instead (LISTS-1.8, #2735), also
 * through other such lists, waiting for it as above: `<list>$a $b <list
 * name="l2"/></list>` of texts makes `l2` a list of texts, to append to.
 * Not through a reference (`$l2`, TYPES-2.1), where `doenet-e0076` suggests
 * writing `type` on it, nor in other surroundings (an operator, a
 * `<sort>`, an attribute).
 * (The pass may not yet read an input whose value the sugar decides: a
 * `<choiceInput>` holding a response of an `<answer>` whose input the sugar
 * makes is unread here, with `doenet-w0213`.)
 *
 * A `<list>` made with `extend` or `copy` (`<list extend="$P.xs"/>`) holds
 * what it is made from as a child (`convertRefsToCopies`), so takes its
 * type, where the DoenetML decides it, as it takes any child's. An extend
 * of a list whose type is written takes that type, and reads its added
 * children with it (`typeOfSource`, LISTS-2.8); `type` on an extend is an
 * error at the attribute, whatever its value (`doenet-e0056`,
 * REFERENCES-1.9), as an extend holds its source's entries as the source
 * reads them.
 *
 * The `<list>` is then made the typed list of that type (`<mathList>`,
 * `<pointList>`, …), marked `doenetAttributes.writtenAs` `list`, so that
 * every behavior is that list's (D-A of PR 69), and messages name `<list>`.
 * A `<list>` it holds or names is decided first, so that it is read as the
 * typed list it is made.
 *
 * With a value, point, vector or interval `type` written, an item of
 * another type is read as if wrapped in the type's tag (LISTS-2.8): a value
 * (an input as its value), a point, a vector or an interval, and an object
 * the tag reads as it does its child (`tagReads`: an `<angle>`, or a
 * `<label>`, `<line>` or `<m>` in a value tag that takes what it stands in
 * as). One the typed list doesn't take as it is (a point in a list of
 * vectors) is wrapped here in the tag (`wrapEntries`), so that it is what
 * the tag makes of it; the parser has wrapped a point written in a list of
 * vectors already (its `<list>` sugar).
 *
 * An error making the `<list>` an `_error` in its place: `doenet-e0076`,
 * items of more than one type (LISTS-2.5), or, with `type` written, an item
 * the type's tag can't read: another object, or content, or one the tag
 * leaves out or makes a blank as what it can't read
 * (`<number>$line</number>`).
 *
 * An attribute that the list of the decided type doesn't take (DIAGNOSTICS-2.8), such
 * as `displayDigits` on a text list, is `doenet-e0004` at the attribute, and
 * the list is made as if it weren't written (DIAGNOSTICS-2.8).
 *
 * A `type` naming no type of list is an error (`doenet-e0099`, DIAGNOSTICS-2.8), and
 * is ignored: the type is decided from the items. So are `integer`,
 * suggesting `type="number"`, a content tag (`p`, `section`), suggesting
 * `type="content"`, and a tag that is neither a value type nor an object
 * (`group`, an input, a composite) (LISTS-2.8). `content` in another case is
 * applied with `doenet-w0197`, as a tag in another case is before the
 * document loads (`valueNamesComponentType`). An `<li>` written
 * directly in a `<list>` is left out, with a warning suggesting `<ul>` or
 * `<ol>` (`doenet-w0212`, LISTS-1.8).
 *
 * A `<list>` of components with no typed list (objects such as `<atom>`s or
 * `<line>`s, content such as `<p>`s, or groups of several kept whole as
 * records), from its items or a `type` naming them (`type="atom"`,
 * `type="content"`, LISTS-2.8), stays a `<list>`, the collection `List.js` is
 * (D-B of PR 69). An empty one with such a `type` is of that type where it
 * is an item (`doenetAttributes.emptyCollectionOf`, LISTS-1.8).
 * Text beside its items only separates them (commas and blanks, left out);
 * other text is an item of another type, `doenet-e0076`. It takes only the
 * attributes every component has, `type` and `asList` (others are
 * `doenet-e0004`), and shows content one item after another (`asList`
 * false, unless written; LISTS-1.8).
 *
 * Two hints, as infos, for a `<list>` with no `type` written as text alone,
 * so a list of maths (LISTS-1.8): `doenet-i0062` when its pieces are
 * runs of letters that math reads as products (`red, green`), suggesting
 * `type="text"`; `doenet-i0063` when they are tuples and the list is in a
 * `<graph>`, where a list of maths draws nothing, suggesting
 * `type="point"`. Where a list sits never changes its type (TYPES-2.1).
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { documentReferents } from "./valueReferences";
import { collectionDescriber } from "./collectionsAtLoad";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import { codedDiagnostic, DiagnosticError } from "../diagnostics";
import { convertToErrorComponent } from "./errors";
import { allComponents } from "./copiedAwards";
import {
    LIST_TYPES,
    LIST_VALUE_TYPES,
    listTypeNamed,
    type ListTypeNamed,
} from "../listTypes";
import { nameDifferingOnlyInCase, suggestionArgs } from "./nameCase";
import { splitListEntries } from "../../components/commonsugar/lists";
import {
    bracketsBalance,
    LIST_CLOSERS,
    LIST_OPENERS,
} from "@doenet/parser/list-separation";
import { textToAst } from "../math";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { adapterTypesOf, standsInAsValueOnly } from "../typeChange";

/** The type of each typed list class (`textList` is `text`). */
const TYPE_OF_LIST_TAG: ReadonlyMap<string, string> = new Map(
    Object.entries(LIST_TYPES).map(([type, tag]) => [tag, type]),
);

/** The attributes of every tag, which no class lists. */
const ATTRIBUTES_OF_EVERY_TAG = ["name", "extend", "copy", "copyWithState"];

/**
 * Decide the type of each `<list>` in `serializedComponents` (see above),
 * making each the typed list of its type, or its error, and return the
 * diagnostics. Runs before the sugar.
 */
export function decideListTypesAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
    nComponents,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    /** the DoenetML of each source, to name a reference as written */
    sources?: readonly string[];
    /** the number of components so far, to number those made here */
    nComponents: number;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];

    const lists = allComponents(serializedComponents).filter(
        (component) => component.componentType === "list",
    );
    if (lists.length === 0) {
        return { diagnostics, nComponents };
    }

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { componentsByIdx, copiesByCreatedIdx, parentByIdx } = referents;
    // what each item is (LISTS-2.5), as every pass reads it
    const description = collectionDescriber({
        componentInfoObjects,
        referents,
    });
    const reader = description.reader;
    type Item = Parameters<typeof reader.typeOf>[0];
    /**
     * A `type` naming an object with no typed list, or `content` (LISTS-2.8): the
     * list stays a `<list>` of it, and admits only items of it.
     */
    type WrittenCollection = {
        /** as written: the object's tag, or `content` */
        type: string;
        /**
         * the item an empty list of it is, read where it is an item
         * (LISTS-1.8)
         */
        item: Item;
        /**
         * whether it admits `item`: an object, by the tag written, that tag
         * and the tags built on it (never by value, TYPES-2.1); content, any
         * content (LISTS-2.5)
         */
        admits: (item: Item) => boolean;
    };
    /**
     * An empty list of content (an empty `<list type="content">`, or an
     * empty `<list>` with no `type` written in one, #2735), read where it is
     * an item: content, holding no components.
     */
    const EMPTY_CONTENT_ITEM: Item = {
        kind: "several",
        tag: "list",
        count: 0,
        how: "emptyContent",
        children: [],
    };
    const properties = propertyTypeReader({ componentInfoObjects, referents });
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    /**
     * Whether each list is being decided, is decided, or waits for a list
     * being decided that it reads (`deferred`, with those lists in
     * `waitsFor`).
     */
    const decided = new Map<
        SerializedComponent,
        "deciding" | "deferred" | "done"
    >();
    const waitsFor = new Map<SerializedComponent, SerializedComponent[]>();
    /**
     * The `<list>`s with no `type` that hold nothing written, for the
     * suggestion of `doenet-e0076` on a list naming one (#2735).
     */
    const emptyUntyped = new Set<SerializedComponent>();
    /**
     * The first item of each `<list>` kept a collection, whose kind an
     * empty `<list>` written in it takes (#2735).
     */
    const collectionItem = new Map<
        SerializedComponent,
        Parameters<typeof reader.typeOf>[0]
    >();
    /**
     * The type of each list decided whose type is written (LISTS-2.8): a
     * literal `type` naming a value type, `point`, `vector` or `interval`,
     * a typed list the core made (`mathList`), or, for an extend, its source's
     * (`typeOfSource`). Its entries of another type are read as if wrapped
     * in the type's tag; a list whose type is decided from its items reads
     * none.
     */
    const writtenTypes = new Map<SerializedComponent, string>();
    /** The components whose lists, and the lists they name, are decided. */
    const walked = new Set<SerializedComponent>();
    /**
     * The inputs whose value types this pass decided for the item reader
     * (`propertyTypesAtLoad.ts`), with what they were marked before, to put
     * back once the lists are decided: the pass after the sugar decides and
     * marks them for the run time.
     */
    const inputsTyped = new Map<SerializedComponent, unknown>();

    /** The inputs whose value type a list reads as its items' type. */
    const INPUTS_TYPED_FOR_LISTS = new Set(["slider", "choiceInput"]);

    /**
     * Decide the value type of `component`, a `<slider>` or a
     * `<choiceInput>` (or a tag made with `extend` or `copy` of one), as
     * the pass after the sugar does (`propertyTypesAtLoad.ts`, TYPES-2.1), so
     * that a reference to it in a list (`$s`) reads its value's type
     * (REFERENCES-1.3). (One written in a list is an error, `doenet-e0100`.) Marked
     * on it until the lists are decided. Left unmarked when what is written
     * doesn't decide it (a choice holding a reference whose type isn't
     * known yet).
     */
    function typeInput(component: SerializedComponent) {
        if (inputsTyped.has(component)) {
            return;
        }
        const tag =
            component.componentType === "_copy"
                ? properties.tagOf(component)
                : component.componentType;
        const base =
            tag === undefined ? undefined : properties.decidingClass(tag);
        if (
            base === undefined ||
            !INPUTS_TYPED_FOR_LISTS.has(base) ||
            component.doenetAttributes?.propertyTypes !== undefined
        ) {
            return;
        }
        const types = properties.propertyTypesOf(component);
        if (Object.keys(types).length === 0) {
            return;
        }
        inputsTyped.set(component, component.doenetAttributes);
        component.doenetAttributes = {
            ...(component.doenetAttributes ?? {}),
            propertyTypes: types,
        };
    }

    /**
     * Decide every `<list>` among `components`, or in them, and every one a
     * reference among them names (with what holds it), so that the items
     * of a list holding or naming them are read as the typed lists they
     * are made.
     */
    function decideListsReached(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            if (decided.get(component) === "deferred") {
                // a list that waited for one being decided, decided once
                // that one is
                decide(component);
            }
            if (walked.has(component)) {
                continue;
            }
            walked.add(component);
            if (component.componentType === "list") {
                decide(component);
                continue;
            }
            if (component.componentType === "_copy" && component.extending) {
                const ref: any = unwrapSource(component.extending as any);
                const target =
                    ref && ref.nodeIdx >= 0
                        ? (componentsByIdx.get(ref.nodeIdx) ??
                          copiesByCreatedIdx.get(ref.nodeIdx))
                        : undefined;
                if (target) {
                    decideListsReached([target]);
                }
            }
            if (component.componentType === "_placeholder") {
                // the value of a repeat, of the type its `for` holds
                let ancestor = parentByIdx.get(component.componentIdx);
                while (ancestor && ancestor.componentType !== "repeat") {
                    ancestor = parentByIdx.get(ancestor.componentIdx);
                }
                if (ancestor) {
                    decideListsReached([ancestor]);
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    decideListsReached([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    decideListsReached(attr.children);
                }
            }
            decideListsReached(component.children ?? []);
            // after what it holds, so that a choice holding an entry of a
            // `<list>` reads it typed
            typeInput(component);
        }
    }

    /**
     * The type of list of the items of one type `key` (`typeOf`'s), whose
     * tags are `tags`, or `undefined` for one with no typed list.
     */
    function listTypeOf(key: string, tags: string[]) {
        if (key === "math") {
            return tags.length > 0 &&
                tags.every((tag) => inherits(tag, "number"))
                ? "number"
                : "math";
        }
        return Object.hasOwn(LIST_TYPES, key) ? key : undefined;
    }

    /** Make `list` the error `error`, in its place. */
    function makeError(list: SerializedComponent, error: DiagnosticError) {
        const { component } = convertToErrorComponent(list, error);
        for (const key of Object.keys(list)) {
            delete (list as any)[key];
        }
        Object.assign(list, component);
        diagnostics.push(
            codedDiagnostic({
                type: "error",
                code: error.code as any,
                args: error.args as any,
                position: component.position,
                sourceDoc: component.sourceDoc,
            }),
        );
    }

    /**
     * An attribute `name` of `list` that the list of its decided type
     * doesn't take (one of `taken`) is `doenet-e0004` at the attribute, and
     * the list is made as if it weren't written (DIAGNOSTICS-2.8).
     */
    function attributeNotTaken(
        list: SerializedComponent,
        name: string,
        taken: string[],
    ) {
        // written as a component (`displayDigits="3"`) or as a primitive
        const attribute: any = list.attributes[name];
        const written = attribute.position
            ? attribute
            : (attribute.component ?? list);
        const where = written.position ? written : list;
        diagnostics.push(
            codedDiagnostic({
                type: "error",
                code: "doenet-e0004",
                args: {
                    attribute: name,
                    componentType: "list",
                    ...suggestionArgs(
                        nameDifferingOnlyInCase(name, [
                            ...taken,
                            ...ATTRIBUTES_OF_EVERY_TAG,
                        ]),
                    ),
                },
                position: where.position,
                sourceDoc: where.sourceDoc,
            }),
        );
        delete list.attributes[name];
    }

    /**
     * The items `child`, written in a list, gives: for a reference to a
     * property (`$P.xs`, `$poly.vertices`, `$s.items`), the type the
     * property is decided to have (`propertyTypesAtLoad.ts`), with the
     * entries of a list-valued one; else as a `<shuffle>` reads it. With
     * `unknown` when it may give items whose type the load can't read.
     */
    function itemsOfChild(
        child: SerializedComponent,
        seen: Set<number>,
    ): ReturnType<typeof reader.itemsOf> & { ownError?: boolean } {
        const ref: any =
            child.componentType === "_copy" &&
            child.extending &&
            child.attributes?._createComponentOfType === undefined
                ? unwrapSource(child.extending as any)
                : undefined;
        const path: any[] = ref?.unresolvedPath ?? [];
        const referent =
            ref && ref.nodeIdx >= 0
                ? (componentsByIdx.get(ref.nodeIdx) ??
                  copiesByCreatedIdx.get(ref.nodeIdx))
                : undefined;
        if (
            referent &&
            referent.extending === undefined &&
            (referent.componentType === "repeat" ||
                referent.componentType === "repeatForSequence") &&
            path[0]?.name === "" &&
            path[0].index?.length === 1
        ) {
            // An iteration of a repeat (`$r[2]`), or a name in one
            // (`$r[2].a`): every iteration holds what its template holds,
            // so it is read from the template.
            if (path.length === 1) {
                return reader.itemsOf(referent, seen);
            }
            if (
                path.length === 2 &&
                typeof path[1].name === "string" &&
                path[1].name !== "" &&
                !path[1].index?.length
            ) {
                const named = namedIn(referent.children ?? [], path[1].name);
                if (named.length > 0) {
                    return itemsOfAll(named, seen);
                }
            }
        }
        if (
            ref &&
            ref.nodeIdx >= 0 &&
            path.length === 1 &&
            typeof path[0].name === "string" &&
            path[0].name !== ""
        ) {
            const componentType = referents.referentType(ref.nodeIdx);
            const owner =
                componentsByIdx.get(ref.nodeIdx) ??
                copiesByCreatedIdx.get(ref.nodeIdx);
            if (
                owner &&
                (componentType === "conditionalContent" ||
                    componentType === "select") &&
                !path[0].index?.length
            ) {
                // What a branch shows (`$cc.r`, CHOICES-1.5): the
                // components of that name in its cases or options, of
                // which the one shown is read, when every branch holds one
                // (with no `<else>`, no case may be shown, and the list is
                // then empty).
                const named = namedInEveryBranch(owner, path[0].name);
                if (named && declaredWithDifferentTags(named, seen)) {
                    // its own error, `doenet-e0094`, after the sugar: it
                    // gives no items here (one cause, one diagnostic), also
                    // on a tag filling the list (`<list extend="$cc.x"/>`,
                    // `typeChangeAtLoad.ts`).
                    return { items: [], unknown: true, ownError: true };
                }
                if (named) {
                    return itemsOfAll(named, seen);
                }
            }
            if (
                componentType !== undefined &&
                !componentInfoObjects.isCompositeComponent({
                    componentType,
                    includeNonStandard: true,
                })
            ) {
                const property = properties.propertyTypeOf({
                    componentType,
                    node:
                        owner?.componentType === "_placeholder"
                            ? undefined
                            : owner,
                    name: path[0].name,
                    numIndices: path[0].index?.length ?? 0,
                });
                if (property && !("undecided" in property)) {
                    const tag =
                        allClasses[property.type]?.listEntryComponentType ??
                        property.type;
                    return { items: [{ kind: "one", tag }], unknown: false };
                }
            }
        }
        return reader.itemsOf(child, seen);
    }

    /**
     * Whether the components `named`, of one name in each branch of a
     * `<conditionalContent>` or `<select>`, are of different types, so that
     * a reference to the name is the error `doenet-e0094`, as the
     * every-branch rule of `typeChangeAtLoad.ts` decides it: a collection
     * (LISTS-1.3, the description's `isCollection`) whose items are all of one
     * type is "a collection of T" (CHOICES-1.5), and anything else is
     * its tag. A wrapper stands for what it holds (LISTS-2.4, CHOICES-1.8, the
     * description's `standsFor`): a `<group>` of one component is that
     * component, and a `<conditionalContent>` or a chooser that picks one,
     * whose every case or option holds one component of one tag, is that
     * tag; a wrapper of several is a container, its own tag. Nested
     * choosers are read so too (#2745 item 3). A collection whose items the
     * load can't read is compared with none (`doenet-w0224`). Not
     * when any is a copy, whose tag isn't compared there.
     */
    /** The key of a collection whose items the load can't read. */
    const UNREADABLE_KEY = "collection of (unreadable)";

    function declaredWithDifferentTags(
        named: SerializedComponent[],
        seen: Set<number>,
    ) {
        const keyOf = (component: SerializedComponent) => {
            if (!description.isCollection(component)) {
                return `tag ${component.componentType}`;
            }
            const found = reader.itemsOf(component, seen);
            const types = new Set(
                found.items.map((item) => reader.typeOf(item)),
            );
            // one whose items the load can't read is not compared by its
            // tag in their place: the every-branch rule can't check it,
            // a warning (`doenet-w0224`, #2745 item 1)
            return found.unknown
                ? UNREADABLE_KEY
                : types.size === 1
                  ? `collection of ${[...types][0]}`
                  : `tag ${component.componentType}`;
        };
        // Different keys, unless every one is a collection and those read
        // are alike
        const differ = (keys: Set<string>) => {
            if (
                [...keys].every(
                    (key) =>
                        key === UNREADABLE_KEY ||
                        key.startsWith("collection of "),
                )
            ) {
                keys = new Set([...keys].filter((k) => k !== UNREADABLE_KEY));
            }
            return keys.size > 1;
        };
        if (named.some((component) => component.componentType === "_copy")) {
            return false;
        }
        const keys = new Set<string>();
        for (const component of named) {
            const shown = description.standsFor(component) ?? [component];
            const shownKeys = new Set<string>();
            for (const x of shown) {
                if ("entryTag" in x) {
                    shownKeys.add(`tag ${x.entryTag}`);
                    continue;
                }
                if (x.componentType === "_copy") {
                    return false;
                }
                shownKeys.add(keyOf(x));
            }
            const tags = new Set(
                shown.map((x) =>
                    "entryTag" in x ? x.entryTag : x.componentType,
                ),
            );
            const readThrough =
                description.standsFor(component) !== undefined &&
                shownKeys.size === 1 &&
                tags.size === 1;
            keys.add(readThrough ? [...shownKeys][0] : keyOf(component));
        }
        return differ(keys);
    }

    /**
     * Whether `child` is a reference to a property that the component it
     * names doesn't have (`$x.nothere`), which is its own diagnostic
     * (`doenet-w0104`, DIAGNOSTICS-2.7).
     */
    function namesNoProperty(child: SerializedComponent) {
        if (
            child.componentType !== "_copy" ||
            !child.extending ||
            child.attributes?._createComponentOfType !== undefined
        ) {
            return false;
        }
        const ref: any = unwrapSource(child.extending as any);
        return ref ? properties.namesNoProperty(ref) : false;
    }

    /**
     * Whether `child` is a reference to the value of a `<repeat>` whose
     * `for` is an error of its own (`doenet-e0081`, REPEATS-2.1), or to a name
     * after it (`$d.P`): the value has no type, for that error, which is
     * reported at the repeat (DIAGNOSTICS-2.4).
     */
    function readsRepeatValueInError(child: SerializedComponent) {
        if (child.componentType !== "_copy" || !child.extending) {
            return false;
        }
        const ref: any = unwrapSource(child.extending as any);
        const referent =
            ref && ref.nodeIdx >= 0
                ? componentsByIdx.get(ref.nodeIdx)
                : undefined;
        if (referent?.componentType !== "_placeholder") {
            return false;
        }
        let ancestor = parentByIdx.get(referent.componentIdx);
        while (ancestor && ancestor.componentType !== "repeat") {
            ancestor = parentByIdx.get(ancestor.componentIdx);
        }
        return (
            ancestor !== undefined &&
            reader.repeatForError(ancestor) !== undefined
        );
    }

    /** The items `components` give together, as a `<shuffle>` reads them. */
    function itemsOfAll(components: SerializedComponent[], seen: Set<number>) {
        const found = components.map((component) =>
            reader.itemsOf(component, seen),
        );
        const unknown = found.some(({ unknown }) => unknown);
        return {
            items: found.flatMap(({ items }) => items),
            unknown,
            // only what a `<collect>` with no `componentType` holds,
            // reported at it (`doenet-w0252`)
            ...(unknown &&
                found.every(
                    ({ unknown, uncollected }) => !unknown || uncollected,
                ) && { uncollected: true }),
        };
    }

    /**
     * A warning that `child`, in the `<list>` `list` with no `type`, gives
     * items whose type the load can't read (`doenet-w0213`), so that the
     * list is read as a list of maths: named as written when it is a
     * reference (`$r[1].inner[1].a`), else by its tag, and placed at it
     * when its place is known.
     */
    function itemTypeUnknown(
        list: SerializedComponent,
        child: SerializedComponent,
    ) {
        const ref: any =
            child.componentType === "_copy" && child.extending
                ? unwrapSource(child.extending as any)
                : undefined;
        const written =
            ref?.originalPath === undefined
                ? ""
                : doenetMLReferenceAsWritten(ref.originalPath, sources);
        const createdType = child.attributes?._createComponentOfType;
        const tag =
            child.componentType !== "_copy"
                ? child.componentType
                : createdType === undefined
                  ? undefined
                  : literalText(createdType);
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0213",
                args:
                    written !== ""
                        ? { kind: "reference", item: written }
                        : { kind: "component", item: tag ?? "_copy" },
                position: child.position ?? list.position,
                sourceDoc: child.sourceDoc ?? list.sourceDoc,
            }),
        );
    }

    /**
     * The components named `name` written in `components` or their
     * descendants, outside the template of a repeat there, whose names are
     * its own.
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

    /**
     * The components named `name` written in the cases or options of
     * `container` (a `<conditionalContent>` or `<select>`), outside the
     * template of a repeat there, whose names are its own; `undefined`
     * unless each option, or each case (and an `<else>`, if any), holds
     * one.
     */
    function namedInEveryBranch(container: SerializedComponent, name: string) {
        const branches = (container.children ?? []).filter(
            (child): child is SerializedComponent => typeof child === "object",
        );
        const branchType =
            container.componentType === "select" ? "option" : "case";
        if (
            branches.length === 0 ||
            branches.some((branch) => branch.componentType !== branchType)
        ) {
            return undefined;
        }
        const found: SerializedComponent[] = [];
        for (const branch of branches) {
            const inBranch = namedIn(branch.children ?? [], name);
            if (inBranch.length === 0) {
                return undefined;
            }
            found.push(...inBranch);
        }
        return found;
    }

    /** Whether `component` is in a `<graph>`. */
    function isInGraph(component: SerializedComponent) {
        let ancestor = parentByIdx.get(component.componentIdx);
        while (ancestor) {
            if (inherits(ancestor.componentType, "graph")) {
                return true;
            }
            ancestor = parentByIdx.get(ancestor.componentIdx);
        }
        return false;
    }

    /**
     * The hints for `list`, a `<list>` with no `type` written as text alone,
     * so a list of maths (LISTS-1.8), as infos: pieces that are all
     * runs of letters, one of several letters read as a product
     * (`<list>red, green, blue</list>` is `r·e·d, …`), suggest
     * `type="text"` (`doenet-i0062`); pieces that are all tuples, in a
     * `<graph>`, where a list of maths draws nothing, suggest `type="point"`
     * (`doenet-i0063`). Where the list sits never changes its type (TYPES-2.1).
     */
    function hintsForMathText(list: SerializedComponent) {
        const children = list.children ?? [];
        if (!children.every((child) => typeof child === "string")) {
            return;
        }
        const pieces = splitListEntries(children.join("")).map((piece) =>
            piece.trim(),
        );
        if (pieces.length === 0 || pieces.some((piece) => piece === "")) {
            return;
        }
        const trees = pieces.map((piece) => {
            try {
                return textToAst.convert(piece);
            } catch {
                return undefined;
            }
        });
        const position = list.position;
        const sourceDoc = list.sourceDoc;

        // `splitSymbols="false"` reads a run of letters as one symbol; one
        // given by a reference (`splitSymbols="$b"`) is not known at load,
        // so gives no hint
        const splitSymbols: any = attributeOf(list, "splitSymbols");
        const splitSymbolsValue =
            splitSymbols === undefined
                ? true
                : (splitSymbols.component?.state?.value ??
                  literalText(splitSymbols));
        const splits =
            splitSymbolsValue !== undefined &&
            String(splitSymbolsValue).trim().toLowerCase() !== "false";
        if (splits && pieces.every((piece) => /^\p{L}+$/u.test(piece))) {
            const product = pieces.find(
                (piece, ind) =>
                    Array.isArray(trees[ind]) &&
                    trees[ind][0] === "*" &&
                    trees[ind]
                        .slice(1)
                        .every((factor: unknown) => typeof factor === "string"),
            );
            if (product !== undefined) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "info",
                        code: "doenet-i0062",
                        args: { piece: product },
                        position,
                        sourceDoc,
                    }),
                );
            }
            return;
        }

        if (
            trees.every((tree) => Array.isArray(tree) && tree[0] === "tuple") &&
            isInGraph(list)
        ) {
            diagnostics.push(
                codedDiagnostic({
                    type: "info",
                    code: "doenet-i0063",
                    args: { piece: pieces[0] },
                    position,
                    sourceDoc,
                }),
            );
        }
    }

    /**
     * Keep `list`, of objects or content with no typed list (`found`, its
     * first item), a `<list>`, the collection `List.js` is (D-B of PR 69):
     * text beside its items is only to separate them (commas and blanks,
     * which are left out), else it is an item of another type, `e0076`; an
     * attribute other than those every component has and `asList` is
     * `e0004` (DIAGNOSTICS-2.8); and content is shown one item after another (`asList`
     * false, unless written, LISTS-1.8). With no `found`, an
     * empty `<list>` taking the kind of the collection it is written in,
     * whose first item is `kindOf`: it keeps that kind
     * (`doenetAttributes.emptyCollectionOf`), so that it takes part in
     * every type check with it, as an empty typed list does (LISTS-1.8).
     */
    function decideCollection(
        list: SerializedComponent,
        found?: { item: Parameters<typeof reader.typeOf>[0]; key: string },
        kindOf?: Parameters<typeof reader.typeOf>[0],
        written?: WrittenCollection,
    ) {
        const text = (list.children ?? []).find(
            (child): child is string =>
                typeof child === "string" && !/^[\s,]*$/.test(child),
        );
        if (
            text !== undefined &&
            (found !== undefined || written !== undefined)
        ) {
            makeError(
                list,
                new DiagnosticError({
                    code: "doenet-e0076",
                    args: {
                        component: "list",
                        ...(written !== undefined
                            ? {
                                  firstKind: "type",
                                  first: written.type,
                                  firstCount: 1,
                                  firstPiece: "",
                              }
                            : reader.describe(found!.item, "first")),
                        secondKind: "piece",
                        second: "text",
                        secondCount: 1,
                        secondPiece: text.trim(),
                        suggestType: "no",
                        wrap: "no",
                        mTag: "m",
                    },
                }),
            );
            return;
        }

        const collectionAttributes = Object.keys(
            allClasses.shuffle.createAttributesObject(),
        ).filter((name) => name !== "type");
        for (const name of Object.keys(list.attributes ?? {})) {
            if (
                name.startsWith("_") ||
                name.includes(":") ||
                collectionAttributes.includes(name) ||
                // a `type` it is of, or one naming no type, which is
                // `doenet-e0099` already
                name === "type"
            ) {
                continue;
            }
            attributeNotTaken(list, name, collectionAttributes);
        }

        // an empty list of the type written is of that type where it is an
        // item (LISTS-1.8), as an empty typed list is
        if (
            found === undefined &&
            kindOf === undefined &&
            written !== undefined &&
            holdsNothingWritten(list)
        ) {
            kindOf = written.item;
        }
        list.children = (list.children ?? []).filter(
            (child) => typeof child !== "string",
        );
        if (written !== undefined) {
            // its kind is the type written, whatever its items are
            collectionItem.set(list, written.item);
        } else if (found !== undefined) {
            collectionItem.set(list, found.item);
        }
        if (found === undefined && kindOf !== undefined) {
            // its kind, without what the item holds or where it is
            list.doenetAttributes = {
                ...(list.doenetAttributes ?? {}),
                emptyCollectionOf:
                    kindOf.kind === "one"
                        ? {
                              kind: "one",
                              tag: kindOf.tag,
                              propertyTypes: kindOf.propertyTypes,
                          }
                        : {
                              kind: "several",
                              tag: kindOf.tag,
                              count: kindOf.count,
                              how: kindOf.how,
                              children: [],
                          },
            };
        }
        if (
            (found?.key === "content" || written?.type === "content") &&
            list.attributes?.asList === undefined
        ) {
            list.attributes = {
                ...list.attributes,
                asList: {
                    type: "primitive",
                    name: "asList",
                    primitive: { type: "boolean", value: false },
                } as any,
            };
        }
    }

    /**
     * The `<list>` being decided, or waiting for one, that `child`, written
     * in a list, is or names (`$l[1]`, `$l`), if any. Its type is decided
     * from its own items, so `child` gives none to read yet, and is no item
     * whose type the load can't read.
     */
    function listBeingDecided(
        child: SerializedComponent,
    ): SerializedComponent | undefined {
        let target: SerializedComponent | undefined = child;
        if (child.componentType === "_copy" && child.extending) {
            const ref: any = unwrapSource(child.extending as any);
            target =
                ref && ref.nodeIdx >= 0
                    ? (componentsByIdx.get(ref.nodeIdx) ??
                      copiesByCreatedIdx.get(ref.nodeIdx))
                    : undefined;
        }
        const state = target ? decided.get(target) : undefined;
        return target?.componentType === "list" &&
            (state === "deciding" || state === "deferred")
            ? target
            : undefined;
    }

    /**
     * Decide `list`'s type, unless it is being decided or decided already.
     * One that waits for a list being decided is decided once that one is
     * (`decideType`).
     */
    function decide(list: SerializedComponent) {
        const state = decided.get(list);
        if (
            state === "deciding" ||
            state === "done" ||
            (state === "deferred" &&
                waitsFor
                    .get(list)!
                    .some((other) => decided.get(other) === "deciding"))
        ) {
            return;
        }
        decided.set(list, "deciding");
        if (state === undefined) {
            leaveOutListItems(list);
            decideListsReached(list.children);
        }
        const waits = decideType(list, state === undefined);
        if (waits) {
            decided.set(list, "deferred");
            waitsFor.set(list, waits);
        } else {
            decided.set(list, "done");
            waitsFor.delete(list);
        }
    }

    /**
     * Leave out each `<li>` written directly in `list`: it belongs in a
     * `<ul>` or `<ol>` (LISTS-1.8), with a warning.
     */
    function leaveOutListItems(list: SerializedComponent) {
        // An `<li>` belongs in a `<ul>` or `<ol>` (LISTS-1.8): one
        // written directly in a `<list>` is left out, with a warning.
        list.children = (list.children ?? []).filter((child) => {
            if (typeof child !== "object" || child.componentType !== "li") {
                return true;
            }
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0212",
                    position: child.position ?? list.position,
                    sourceDoc: child.sourceDoc ?? list.sourceDoc,
                }),
            );
            return false;
        });
    }

    /**
     * Whether `list`, a `<list>`, holds nothing written: no `extend` or
     * `copy`, and children only blanks or `<list>`s with no `type` that
     * hold nothing written (`<list><list/></list>`, #2735).
     */
    function holdsNothingWritten(list: SerializedComponent): boolean {
        return (
            list.extending === undefined &&
            (list.children ?? []).every((child) =>
                typeof child === "string"
                    ? child.trim() === ""
                    : child.componentType === "list" &&
                      attributeOf(child, "type") === undefined &&
                      holdsNothingWritten(child),
            )
        );
    }

    /**
     * The `<list>` or typed list `component` is written in directly as an
     * item (a child, not an attribute), if any.
     */
    function enclosingList(component: SerializedComponent) {
        const parent = parentByIdx.get(component.componentIdx);
        return parent &&
            (parent.componentType === "list" ||
                TYPE_OF_LIST_TAG.has(parent.componentType)) &&
            (parent.children ?? []).includes(component)
            ? parent
            : undefined;
    }

    /**
     * The type `list`, a `<list>` with no `type` that holds nothing written,
     * takes from the `<list>` or typed list it is written in as an item
     * (LISTS-1.8, #2735), through other such lists
     * (`<textList><list><list/></list></textList>` is all text): that
     * list's type, once decided; `collection` when that list is a
     * collection of objects or content (`<list><atom/><list/></list>`), so
     * that it is an empty one too. With `mayWait`, `waits` the list to
     * wait for while it is being decided. `undefined` when it takes none:
     * not written in such a list (only through a reference, TYPES-2.1, or in
     * an operator, a `<sort>`, an attribute), every list in the chain so (a
     * list of maths, as before), or that list an error.
     */
    function typeFromEnclosingList(
        list: SerializedComponent,
        mayWait: boolean,
    ):
        | { type: string }
        | { collection: Parameters<typeof reader.typeOf>[0] }
        | { waits: SerializedComponent[] }
        | undefined {
        if (!holdsNothingWritten(list)) {
            return undefined;
        }
        let enclosing = enclosingList(list);
        while (
            enclosing &&
            enclosing.componentType === "list" &&
            attributeOf(enclosing, "type") === undefined &&
            holdsNothingWritten(enclosing)
        ) {
            enclosing = enclosingList(enclosing);
        }
        if (enclosing === undefined) {
            return undefined;
        }
        if (
            enclosing.componentType === "list" &&
            decided.get(enclosing) !== "deciding"
        ) {
            // reached first through a reference, or waiting itself
            decide(enclosing);
        }
        const type = TYPE_OF_LIST_TAG.get(enclosing.componentType);
        if (type !== undefined) {
            return { type };
        }
        if (enclosing.componentType === "list") {
            const item = collectionItem.get(enclosing);
            if (decided.get(enclosing) === "done" && item !== undefined) {
                return { collection: item };
            }
            if (mayWait) {
                return { waits: [enclosing] };
            }
        }
        return undefined;
    }

    /**
     * Whether `item`, of the items `childItems` of a list, is a reference to
     * a whole `<list>` written elsewhere with no `type` and nothing in it
     * (`$l2`), which is a list of maths: a list holding it doesn't type it
     * (TYPES-2.1), so `doenet-e0076` suggests writing `type` on it (#2735).
     * Returns the fluent arguments, `wrap` `type`, to suggest the type of
     * `other`, the item of another type; else `undefined`.
     */
    function emptyListSuggestion(
        item: unknown,
        other: Parameters<typeof reader.typeOf>[0],
        childItems: { child: SerializedComponent; items: unknown[] }[],
    ) {
        const from = childItems.find(({ items }) => items.includes(item));
        const child = from?.child;
        if (child?.componentType !== "_copy" || !child.extending) {
            return undefined;
        }
        const ref: any = unwrapSource(child.extending as any);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return undefined;
        }
        const target = componentsByIdx.get(ref.nodeIdx);
        if (!target || !emptyUntyped.has(target)) {
            return undefined;
        }
        const otherKey = reader.typeOf(other);
        const otherType =
            otherKey === undefined
                ? undefined
                : listTypeOf(otherKey, other.kind === "one" ? [other.tag] : []);
        const written =
            ref.originalPath === undefined
                ? ""
                : doenetMLReferenceAsWritten(ref.originalPath, sources);
        const emptyType = TYPE_OF_LIST_TAG.get(target.componentType);
        if (otherType === undefined || written === "" || !emptyType) {
            return undefined;
        }
        return {
            wrap: "type",
            emptyRef: written,
            emptyTag: emptyType,
            suggestedType: otherType,
        };
    }

    /**
     * Keep `list`, whose `type` names an object with no typed list or
     * `content` (`written`, LISTS-2.8), a `<list>` of it (`decideCollection`):
     * an item it doesn't admit (`typed`, the items of a type known) is
     * `doenet-e0076`, as is text other than commas and blanks.
     */
    function decideWrittenCollection(
        list: SerializedComponent,
        written: WrittenCollection,
        typed: { item: Item; key: string }[],
    ) {
        const other = typed.find(({ item }) => !written.admits(item));
        if (other) {
            makeError(
                list,
                new DiagnosticError({
                    code: "doenet-e0076",
                    args: {
                        component: "list",
                        firstKind: "type",
                        first: written.type,
                        firstCount: 1,
                        firstPiece: "",
                        ...reader.describe(other.item, "second"),
                        suggestType: "no",
                        wrap: "no",
                        mTag: "m",
                    },
                }),
            );
            return;
        }
        decideCollection(list, typed[0], undefined, written);
    }

    /**
     * Whether a child of `componentType` is taken by a component of class
     * `parentClass`, as `ChildMatcher`'s `findChildGroup` decides: as its
     * own type, or as the type of one of its adapters.
     */
    function takes(parentClass: any, componentType: string) {
        const takesAs = (type: string) =>
            (parentClass?.childGroups ?? []).some((group: any) =>
                group.componentTypes.some((base: string) =>
                    inherits(type, base),
                ),
            );
        if (takesAs(componentType)) {
            return true;
        }
        const childClass = allClasses[componentType];
        for (let n = 0; n < (childClass?.numAdapters ?? 0); n++) {
            const adapterType = childClass.getAdapterComponentType(
                n,
                componentInfoObjects.publicStateVariableInfo,
            );
            if (adapterType && takesAs(adapterType)) {
                return true;
            }
        }
        return false;
    }

    /**
     * Whether `child`, one of `parent`'s children, is written inside
     * brackets opened in the text before it (`(` in `($mi, 5)`, `⟨` in
     * `⟨$x, 1⟩`): a part of the one entry the brackets hold. The brackets
     * are those of the one rule for lists (`splitListItems`), any closer
     * closing any opener, as an interval's do (`(1, 2]`); when the text's
     * brackets don't balance, the rule ignores them, so they hold nothing.
     */
    function inBrackets(
        parent: SerializedComponent,
        child: SerializedComponent,
    ): boolean {
        const children = parent.children ?? [];
        const texts = children.filter(
            (sibling): sibling is string => typeof sibling === "string",
        );
        if (!bracketsBalance(texts)) {
            return false;
        }
        let depth = 0;
        for (const sibling of children.slice(0, children.indexOf(child))) {
            if (typeof sibling !== "string") {
                continue;
            }
            for (const character of sibling) {
                if (LIST_OPENERS.includes(character)) {
                    depth++;
                } else if (LIST_CLOSERS.includes(character)) {
                    depth--;
                }
            }
        }
        return depth > 0;
    }

    /**
     * Wrap each child of `list`, of written `type` `written`, that is one
     * item of another type the typed list it is made doesn't take as it is
     * in the type's tag, as if written in it (LISTS-2.8): `<list
     * type="vector">$P</list>` reads `$P` as `<vector>$P</vector>` does,
     * its displacement, and writes back through it, and `<list
     * type="boolean">$P</list>` as `<boolean>$P</boolean>`, a blank with a
     * warning (VALUES-1.4). An item the typed list takes (`$mi` in a list of
     * points, `$t` in a list of maths) it reads as the tag does already, and
     * keeps as the entry's source; a reference to a collection is its items.
     * The components of a `<group>` written in it are entries of the list
     * too, so each is wrapped as a child of the list is:
     * `<list type="vector"><group><point>(1,2)</point></group></list>`
     * reads the point as `<vector><point>(1,2)</point></vector>` does.
     */
    function wrapEntries(
        list: SerializedComponent,
        written: string,
        childItems: {
            child: SerializedComponent;
            items: Item[];
        }[],
    ) {
        const writtenKey = written === "number" ? "math" : written;
        const listClass = allClasses[LIST_TYPES[written]];
        for (const { child, items } of childItems) {
            if (child.componentType === "group" && !child.extending) {
                wrapEntries(
                    child,
                    written,
                    (child.children ?? []).flatMap((grandchild) =>
                        typeof grandchild === "object"
                            ? [
                                  {
                                      child: grandchild,
                                      ...itemsOfChild(
                                          grandchild,
                                          new Set([list.componentIdx]),
                                      ),
                                  },
                              ]
                            : [],
                    ),
                );
                continue;
            }
            if (
                items.length !== 1 ||
                items[0].kind !== "one" ||
                child.componentType === "group" ||
                (child.componentType === "_copy" &&
                    (!child.extending ||
                        !("Ref" in (child.extending as any)) ||
                        description.namesList(child)))
            ) {
                continue;
            }
            if (inBrackets(list, child)) {
                // a part of an entry the list's sugar makes of its text
                // in brackets (`($mi, 5)` in a list of intervals), not an
                // entry of its own
                continue;
            }
            const item = items[0];
            const key = reader.typeOf(item);
            if (
                // a whole list, such as a list-valued property
                // (`$g[1].list`), is its entries, not one entry
                typeof allClasses[item.tag]?.listEntryComponentType ===
                    "string" ||
                key === undefined ||
                key === writtenKey ||
                inherits(item.tag, written) ||
                takes(listClass, item.tag)
            ) {
                continue;
            }
            const wrapper: SerializedComponent = {
                type: "serialized",
                componentType: written,
                componentIdx: nComponents++,
                attributes: {},
                children: [child],
                state: {},
                doenetAttributes: {},
                position: child.position,
                sourceDoc: child.sourceDoc,
            };
            const children = list.children ?? [];
            children[children.indexOf(child)] = wrapper;
        }
    }

    /**
     * Whether the tag of the type `written` (`<math>`, `<text>`, …) reads a
     * component of tag `tag` that is neither a value nor a point, a vector
     * or an interval, as it does when the component is its child
     * (LISTS-2.8): `writtenHere` when written there, else as a reference.
     * - An `<angle>` is the math of its measure, read wherever a math is
     *   (`<math>$a</math>`, `<point>$a</point>`), but a `<text>` leaves one
     *   written in it out.
     * - In a value tag, what stands in as a value only through its adapters
     *   is read as one of those, and nothing further (REFERENCES-2.2): a
     *   `<label>` in a `<text>`, a `<line>` (its equation) or an `<m>` in a
     *   `<math>`, an `<m>` in a `<text>`. A `<boolean>` reads none as true
     *   or false, so each (a `<label>`, an `<atom>`, a `<line>`, an `<m>`)
     *   is a blank with a warning there (VALUES-1.4). Where a math, number
     *   or text tag doesn't read it (`<number>$k</number>`,
     *   `<math>$L</math>`, `<number><m>3</m></number>`) the tag makes it a
     *   blank with a warning that it can't read it
     *   (`booleanNumberMixAtLoad.ts`), so in a list it is `doenet-e0076`. A
     *   `<label>` written in a value tag is read as the tag takes its
     *   child: in a `<text>` or a `<number>`, not in a `<math>`.
     * - A value tag leaves out a child it doesn't take (`w0107`), so one
     *   written in it is read only if the tag takes it (`takes`).
     * - Anything else is not read: in a list, `doenet-e0076`. A list of
     *   points, vectors or intervals reads no `<line>`, `<label>`, `<atom>`
     *   or `<m>` for now (`<point>$k</point>` makes a point of one
     *   coordinate, the line's equation; #3263 is to make each a blank with
     *   a warning in the tag, and so in the list).
     * A tag built on a value, a point, a vector or an interval (a `<matrix>`
     * is a math) is read as that type is, not here.
     */
    function tagReads(written: string, tag: string, writtenHere: boolean) {
        const isValueType = LIST_VALUE_TYPES.includes(written);
        if (writtenHere && isValueType && !takes(allClasses[written], tag)) {
            return false;
        }
        if (inherits(tag, "angle")) {
            return true;
        }
        if (!isValueType || !standsInAsValueOnly(tag, componentInfoObjects)) {
            return false;
        }
        if (writtenHere && inherits(tag, "label")) {
            return true;
        }
        if (written === "boolean") {
            // a `<boolean>` reads none as true or false: a blank, with a
            // warning that it is read only as values it doesn't take
            return true;
        }
        const standsInAs: string[] = adapterTypesOf(tag, componentInfoObjects);
        return standsInAs.some((type) => inherits(type, written));
    }

    /**
     * The written type of the list `list` extends (`<list extend="$ml">`),
     * which its added children (REFERENCES-1.6) are read with (LISTS-2.8):
     * `undefined` when `list` is no extend, or its source is no list whose
     * type is written (a list whose type is decided from its items, or what
     * isn't a list, `$P.xs`), so that the type of its source's items and
     * its own is decided from them together, as in `<list>$ml
     * <point/></list>`.
     *
     * A source still being decided (`list` reached while walking its
     * entries, as an extend beside it in a `<repeat>` is through `$v`) has
     * recorded no type yet: the type written on it is read
     * (`typeWrittenOn`). `seen` holds the extends asked already, against a
     * cycle of them.
     */
    function typeOfSource(
        list: SerializedComponent,
        seen = new Set<SerializedComponent>(),
    ): string | undefined {
        if (seen.has(list)) {
            return undefined;
        }
        seen.add(list);
        const sourceIdx = list.doenetAttributes?.extendsList;
        if (
            list.doenetAttributes?.extendListViaComposite === undefined ||
            typeof sourceIdx !== "number"
        ) {
            return undefined;
        }
        const source =
            componentsByIdx.get(sourceIdx) ?? copiesByCreatedIdx.get(sourceIdx);
        if (source === undefined) {
            return undefined;
        }
        if (source.componentType === "list") {
            decide(source);
        }
        if (
            TYPE_OF_LIST_TAG.has(source.componentType) &&
            source.doenetAttributes?.writtenAs !== "list"
        ) {
            // a typed list the core made itself names its type (an author
            // writes none: the parser rewrites a typed list tag to a
            // `<list>`)
            return TYPE_OF_LIST_TAG.get(source.componentType);
        }
        if (source.componentType === "list" && decided.get(source) !== "done") {
            return typeWrittenOn(source, seen);
        }
        return writtenTypes.get(source);
    }

    /**
     * The type written on `list`, a `<list>` not yet decided, as
     * `decideType` will record it in `writtenTypes`: a literal `type` naming
     * a value type, `point`, `vector` or `interval`, or, with no `type`,
     * its source's (`typeOfSource`). `undefined` for any other `type`, and
     * on an extend (an error, `doenet-e0056`).
     */
    function typeWrittenOn(
        list: SerializedComponent,
        seen: Set<SerializedComponent>,
    ): string | undefined {
        const typeAttribute = attributeOf(list, "type");
        if (typeAttribute === undefined) {
            return typeOfSource(list, seen);
        }
        const value = literalText(typeAttribute);
        if (
            value === undefined ||
            list.doenetAttributes?.extendListViaComposite !== undefined
        ) {
            return undefined;
        }
        const named = listTypeNamed(value, componentInfoObjects);
        if (named.kind === "value") {
            return named.type;
        }
        return named.kind === "object" &&
            Object.prototype.hasOwnProperty.call(LIST_TYPES, named.tag)
            ? named.tag
            : undefined;
    }

    /**
     * Decide the type of `list`, whose lists are decided (see above), and
     * make it the typed list of it, or its error. With `mayWait`, a list
     * whose items are only text and items of lists being decided that hold
     * it or name it (`<list name="k">5 $l[1]</list>` read by `l`) waits for
     * them, so that it takes their type: the lists they wait for are
     * returned, and it is decided again once they are.
     */
    function decideType(
        list: SerializedComponent,
        mayWait: boolean,
    ): SerializedComponent[] | undefined {
        // a literal `type`, a tag name matched exactly (TYPES-2.5), naming a
        // value type, an object tag or `content` (LISTS-2.8)
        const typeAttribute = attributeOf(list, "type");
        if (
            typeAttribute !== undefined &&
            list.doenetAttributes?.extendListViaComposite !== undefined
        ) {
            // An extend holds its source's entries, read and held as its
            // source holds them, so it can't change how they are read
            // (REFERENCES-1.9): `type` on it is an error, whatever its
            // value, at the attribute.
            const ref: any = (list.children ?? []).flatMap((child) =>
                typeof child === "object" &&
                child.componentIdx ===
                    list.doenetAttributes?.extendListViaComposite &&
                child.extending
                    ? [unwrapSource(child.extending as any)]
                    : [],
            )[0];
            makeError(
                list,
                new DiagnosticError({
                    code: "doenet-e0056",
                    args: {
                        attribute: "type",
                        componentType: "list",
                        // write `type` on the source only where it can be:
                        // a `<list>` (made a typed list if decided first),
                        // not a typed list the core made, nor an extend
                        // itself
                        sourceIsList:
                            typeof list.doenetAttributes?.extendsList ===
                                "number" &&
                            [
                                componentsByIdx.get(
                                    list.doenetAttributes.extendsList,
                                ),
                            ].some(
                                (source) =>
                                    source !== undefined &&
                                    (source.componentType === "list" ||
                                        (TYPE_OF_LIST_TAG.has(
                                            source.componentType,
                                        ) &&
                                            source.doenetAttributes
                                                ?.writtenAs === "list")) &&
                                    source.doenetAttributes
                                        ?.extendListViaComposite === undefined,
                            )
                                ? "yes"
                                : "no",
                        source:
                            ref?.originalPath === undefined
                                ? ""
                                : doenetMLReferenceAsWritten(
                                      ref.originalPath,
                                      sources,
                                  ),
                    },
                    position: (typeAttribute as any).position ?? list.position,
                }),
            );
            return;
        }
        let written: string | undefined;
        // whether `written` is the type of the list this one extends
        // (`typeOfSource`), not written on it
        let writtenOnSource = false;
        let writtenCollection: WrittenCollection | undefined;
        if (typeAttribute !== undefined) {
            let value = literalText(typeAttribute);
            const position = (typeAttribute as any).position ?? list.position;
            const sourceDoc =
                (typeAttribute as any).sourceDoc ?? list.sourceDoc;
            if (
                value !== undefined &&
                value !== "content" &&
                value.toLowerCase() === "content"
            ) {
                // `content` is no tag, so isn't given its spelling before
                // the document loads as a tag is
                // (`valueNamesComponentType`): another case is applied for
                // now, with the same warning (TYPES-2.5)
                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0197",
                        args: {
                            kind: "value",
                            attribute: "type",
                            value,
                            suggestion: "content",
                            componentType: "list",
                        },
                        position,
                        sourceDoc,
                    }),
                );
                value = "content";
            }
            const named: ListTypeNamed =
                value === undefined
                    ? { kind: "none" }
                    : listTypeNamed(value, componentInfoObjects);
            if (named.kind === "value") {
                written = named.type;
            } else if (
                named.kind === "object" &&
                Object.prototype.hasOwnProperty.call(LIST_TYPES, named.tag)
            ) {
                // a point, vector or interval: its typed list
                written = named.tag;
            } else if (named.kind === "object") {
                writtenCollection = {
                    type: named.tag,
                    item: { kind: "one", tag: named.tag },
                    admits: (item) =>
                        item.kind === "one" && inherits(item.tag, named.tag),
                };
            } else if (named.kind === "content") {
                writtenCollection = {
                    type: "content",
                    item: EMPTY_CONTENT_ITEM,
                    admits: (item) => reader.typeOf(item) === "content",
                };
            } else {
                // an invalid attribute value is an error here (#3072); the list
                // still decides its type from what it holds
                diagnostics.push(
                    codedDiagnostic({
                        type: "error",
                        code: "doenet-e0099",
                        args: {
                            type: value ?? "",
                            allowed: [...LIST_VALUE_TYPES, "content"]
                                .map((type) => `"${type}"`)
                                .join(", "),
                            suggestion: named.suggestion ?? "none",
                        },
                        position,
                        sourceDoc,
                    }),
                );
            }
        }

        if (typeAttribute === undefined) {
            written = typeOfSource(list);
            writtenOnSource = written !== undefined;
        }
        if (typeAttribute === undefined && written === undefined) {
            const taken = typeFromEnclosingList(list, mayWait);
            if (taken !== undefined && "waits" in taken) {
                return taken.waits;
            }
            if (taken === undefined && holdsNothingWritten(list)) {
                // a list of maths, not of the type of a list it is in
                emptyUntyped.add(list);
            }
            if (taken !== undefined && "collection" in taken) {
                decideCollection(list, undefined, taken.collection);
                return;
            }
            if (taken !== undefined) {
                // it holds no items, so none is of another type
                written = taken.type;
            }
        }

        const childItems = (list.children ?? []).flatMap((child) =>
            typeof child === "object"
                ? [
                      {
                          child,
                          ownError: false,
                          ...itemsOfChild(child, new Set([list.componentIdx])),
                          waitsFor: listBeingDecided(child),
                      },
                  ]
                : [],
        );
        const items = childItems.flatMap(({ items }) => items);
        const typed = items.flatMap((item) => {
            const key = reader.typeOf(item);
            return key === undefined ? [] : [{ item, key }];
        });

        if (writtenCollection !== undefined) {
            decideWrittenCollection(list, writtenCollection, typed);
            return;
        }

        let type: string | undefined;
        if (written !== undefined) {
            // a number is a math (LISTS-2.5)
            const writtenKey = written === "number" ? "math" : written;
            // an item of another type is read as if wrapped in the type's
            // tag (LISTS-2.8): a value, a point, a vector or an interval,
            // and an object the tag reads (`tagReads`); any other is an
            // error
            const readAsEntry = Object.keys(LIST_TYPES);
            // what the typed list takes beside its entries (a point list's
            // constraints), and the components of a group, each an entry
            // of the typed list
            const otherChildTypes: string[] = (
                allClasses[LIST_TYPES[written as keyof typeof LIST_TYPES]]
                    ?.listOtherChildGroups ?? []
            ).flatMap((group: any) => group.componentTypes);
            // and a list (`$g[1].list`), each of its entries; text in a
            // group or an iteration the list reads as its type (LISTS-1.6)
            const seen = new Set([list.componentIdx]);
            // each entry, and whether it is written in the list (or in a
            // group written there), not a reference
            type Entry = { item: Item; writtenHere: boolean };
            const entriesOfComponents = (
                components: (SerializedComponent | string)[],
                writtenHere: boolean,
            ): Entry[] =>
                components.flatMap((component) =>
                    typeof component !== "object"
                        ? []
                        : component.componentType === "group" &&
                            !component.extending
                          ? entriesOfComponents(
                                component.children ?? [],
                                writtenHere,
                            )
                          : reader
                                .itemsOf(component, seen)
                                .items.flatMap((item) =>
                                    entriesOf(
                                        item,
                                        writtenHere &&
                                            component.componentType !== "_copy",
                                    ),
                                ),
                );
            const entriesOf = (item: Item, writtenHere: boolean): Entry[] => {
                if (item.kind === "several") {
                    return item.how === "emptyContent"
                        ? [{ item, writtenHere }]
                        : entriesOfComponents(item.children, false);
                }
                const entryTag = allClasses[item.tag]?.listEntryComponentType;
                return typeof entryTag === "string"
                    ? [{ item: { kind: "one", tag: entryTag }, writtenHere }]
                    : [{ item, writtenHere }];
            };
            const other = childItems
                .flatMap(({ child, items }) =>
                    child.componentType === "group" && !child.extending
                        ? entriesOfComponents(child.children ?? [], true)
                        : items.flatMap((item) =>
                              entriesOf(item, child.componentType !== "_copy"),
                          ),
                )
                .flatMap(({ item, writtenHere }) => {
                    const key = reader.typeOf(item);
                    return key === undefined
                        ? []
                        : [{ item, key, writtenHere }];
                })
                .find(
                    ({ item, key, writtenHere }) =>
                        key !== writtenKey &&
                        !readAsEntry.includes(key) &&
                        !(
                            item.kind === "one" &&
                            // a tag built on a type read as an entry (a
                            // `<matrix>` is a math), or one the typed list
                            // takes
                            ([...readAsEntry, ...otherChildTypes].some((type) =>
                                inherits(item.tag, type),
                            ) ||
                                tagReads(written!, item.tag, writtenHere))
                        ),
                );
            if (other) {
                makeError(
                    list,
                    new DiagnosticError({
                        code: "doenet-e0076",
                        args: {
                            component: "list",
                            // the type of the list it extends, not written
                            // on it, is that of the source's entries
                            firstKind: writtenOnSource ? "one" : "type",
                            first: written,
                            firstCount: 1,
                            firstPiece: "",
                            ...reader.describe(other.item, "second"),
                            suggestType: "no",
                            wrap: "no",
                            mTag: "m",
                            ...emptyListSuggestion(
                                other.item,
                                { kind: "one", tag: written } as any,
                                childItems,
                            ),
                        },
                    }),
                );
                return;
            }
            type = written;
            wrapEntries(list, written, childItems);
            if (typeAttribute !== undefined || writtenOnSource) {
                writtenTypes.set(list, written);
            }
        } else {
            const firstOfType = new Map<string, (typeof typed)[number]>();
            for (const found of typed) {
                if (!firstOfType.has(found.key)) {
                    firstOfType.set(found.key, found);
                }
            }
            if (firstOfType.size > 1) {
                const [first, second] = [...firstOfType.values()];
                makeError(
                    list,
                    new DiagnosticError({
                        code: "doenet-e0076",
                        args: {
                            component: "list",
                            ...reader.describe(first.item, "first"),
                            ...reader.describe(second.item, "second"),
                            suggestType: "no",
                            wrap: "no",
                            mTag: "m",
                            ...(emptyListSuggestion(
                                second.item,
                                first.item,
                                childItems,
                            ) ??
                                emptyListSuggestion(
                                    first.item,
                                    second.item,
                                    childItems,
                                )),
                        },
                    }),
                );
                return;
            }
            if (firstOfType.size === 0) {
                // Items only of lists being decided that hold this one or
                // name it: wait for them, to take their type.
                const waits = [
                    ...new Set(
                        childItems.flatMap(({ waitsFor }) =>
                            waitsFor !== undefined &&
                            waitsFor !== list &&
                            decided.get(waitsFor) === "deciding"
                                ? [waitsFor]
                                : [],
                        ),
                    ),
                ];
                if (
                    mayWait &&
                    typeAttribute === undefined &&
                    waits.length > 0
                ) {
                    return waits;
                }
                // text alone is math, and so is a list whose items the load
                // can't read, which it warns of. Not of an item that is its
                // own diagnostic: an `_error` (or a wrapper or list holding
                // one, `error`), a `<collect>` with no `componentType`
                // (`uncollected`, `doenet-w0252`), a reference to a property
                // that doesn't exist (`doenet-w0104`), or a name in
                // branches that declare it with different tags
                // (`doenet-e0094`, after the sugar). Nor of an item of a
                // list being decided, its type decided from its own items
                // (a list reading its own entry, `$l[1]`, or two reading
                // each other's).
                type = "math";
                // (a function call, `$$f(2)`, is an `<evaluate>`, whose
                // value is a math, so is known)
                const unread = childItems.find(
                    ({
                        child,
                        items,
                        unknown,
                        ownError,
                        error,
                        uncollected,
                        waitsFor,
                    }) =>
                        child.componentType !== "_error" &&
                        child.componentType !== "evaluate" &&
                        !ownError &&
                        !error &&
                        !uncollected &&
                        waitsFor === undefined &&
                        !namesNoProperty(child) &&
                        !readsRepeatValueInError(child) &&
                        (unknown ||
                            items.some(
                                (item) => reader.typeOf(item) === undefined,
                            )),
                );
                if (unread) {
                    itemTypeUnknown(list, unread.child);
                }
                if (
                    childItems.length > 0 &&
                    items.length === 0 &&
                    (list.children ?? []).every(
                        (child) =>
                            typeof child !== "string" || child.trim() === "",
                    ) &&
                    childItems.every(
                        ({ child, error }) =>
                            child.componentType === "_error" || error,
                    )
                ) {
                    // It holds only errors reported already (`<list
                    // extend="$l"/>` of a list in error), so shows them: a
                    // tag made from it reports nothing more of it as the
                    // document runs, though it is read as a list of maths
                    // (DIAGNOSTICS-2.4, `Copy.js`).
                    list.doenetAttributes = {
                        ...list.doenetAttributes,
                        holdsOnlyErrors: true,
                    };
                }
                hintsForMathText(list);
            } else {
                const [key] = [...firstOfType.keys()];
                type = listTypeOf(
                    key,
                    typed.flatMap(({ item }) =>
                        item.kind === "one" ? [item.tag] : [],
                    ),
                );
                if (type === undefined) {
                    // objects or content, with no typed list: a collection
                    decideCollection(list, firstOfType.values().next().value!);
                    return;
                }
            }
        }

        const componentType = LIST_TYPES[type];
        const classAttributes =
            allClasses[componentType].createAttributesObject();
        for (const name of Object.keys(list.attributes ?? {})) {
            if (
                name === "type" ||
                name.startsWith("_") ||
                name.includes(":") ||
                Object.hasOwn(classAttributes, name)
            ) {
                continue;
            }
            attributeNotTaken(list, name, Object.keys(classAttributes));
        }

        delete list.attributes.type;
        list.componentType = componentType;
        list.doenetAttributes = {
            ...(list.doenetAttributes ?? {}),
            writtenAs: "list",
        };
    }

    for (const list of lists) {
        decide(list);
    }
    // (none should be left waiting: each waits only while a list it reads
    // is being decided)
    for (const list of lists) {
        if (decided.get(list) === "deferred") {
            decide(list);
        }
    }

    // The inputs typed for the lists are typed again, and marked for the
    // run time, after the sugar (`markPropertyTypesAtLoad`).
    for (const [input, before] of inputsTyped) {
        if (before === undefined) {
            delete (input as any).doenetAttributes;
        } else {
            input.doenetAttributes = before as any;
        }
    }

    return { diagnostics, nComponents };
}
