/**
 * The load-time check of a reference written as a tag (REFERENCES-2.2, REFERENCES-1.1):
 * `<T extend="$x" …/>` and `<T copy="$x" …/>` always make exactly one `T`,
 * so whether a `T` can be made from what `x` holds is decided here, from
 * the DoenetML alone, before anything runs. Part of Doenet/DoenetML#2445.
 *
 * When `x` is a composite, or a list the document makes, a scalar tag `T`
 * needs it to **always hold exactly one component, of one type S**, where S
 * may become a `T` (`typeChangeRule`). What it holds is read from what the
 * author wrote:
 *
 * - a `<conditionalContent>` needs an `<else>` (a `<case>` with no
 *   `condition`), and each case one component;
 * - a `<select>` and the other selectors need `numToSelect` (`numSamples`)
 *   written as `1` or left out, and each option one component; a case,
 *   an `<else>` or an option written with `copy` is the one it copies;
 * - a `<group>`, `<sort>` or `<shuffle>` needs one component, and a copy of
 *   one (`<group name="h" extend="$g">…</group>`) holds what it copies and
 *   what is written in it;
 * - a `<repeat>`, `<collect>`, `<sequence>`, `<intersection>`, or any other
 *   composite whose content is made rather than written, can hold any number;
 * - a bare string is a text, a bare `$y` holds y's tag (looked through when
 *   y is a composite), a tag `<U extend="$y"/>` is a `U`, and a property
 *   `$P.x` of a component that is not a composite has the type of the
 *   property, which its component declares or the DoenetML decides
 *   (`propertyTypesAtLoad.ts`, TYPES-1.1). A reference to one the DoenetML
 *   does not decide is already an error, `doenet-e0091`, in its place
 *   (TYPES-2.3, `referencesToUndecidedTypes`); one only a composite reaches is
 *   `doenet-e0067`.
 *
 * Different types that could each become a `T` are an error too: the author
 * wraps the reference, `<math>$cc</math>`, to read whatever it holds as one
 * value. A type that already is a `T` (an `<integer>` for a `<number>`)
 * counts as `T`.
 *
 * A list tag (`<mathList extend="$g"/>`) takes any number of components,
 * including none, but they must all be of one type.
 *
 * A scalar tag of a list the author writes (`<math extend="$ml"/>` of
 * `<mathList name="ml">1 2</mathList>`) needs it to hold one entry, which is
 * decided here when its entries and `maxNumber` are literals
 * (`listEntryCountAtLoad.ts`); a list whose `maxNumber` is a value is marked
 * `entryCountByValue`, and a tag of it is missing, with an info, while it
 * does not hold one (DIAGNOSTICS-2.2). A `<module>` tag (`<module extend="$q"/>`) is
 * made only from a module (`moduleTypeError`).
 *
 * A tag made from a property of a component (`<point extend="$n.value"/>`,
 * `<math extend="$t.categories[1]"/>`) is decided as a tag made from a
 * component of the property's type, and one made from an input whose value's
 * type the DoenetML decides (`<point extend="$ci"/>` of a `<choiceInput>` of
 * texts) as one made from that value. One whose type the DoenetML doesn't
 * decide (`$a.currentResponses` of an `<answer>` whose responses' places
 * are known only as it runs) is an error at load, `doenet-e0091`, before
 * this check (TYPES-2.3).
 *
 * An index written as a literal into a selector whose `numToSelect` is
 * written (`<math extend="$s[2]"/>` of a one-pick `<select>`) names nothing
 * whatever happens at run time, so it is an error too. Each pick of a
 * `<select>` and each iteration of a `<repeat>` an index selects is held to
 * the same rules as a whole composite, as is each a reference names by
 * names left for run time (`$m2.s[1]`, `$s.go`), with one that is not a
 * composite (`<math name="go">`) as itself.
 *
 * What is found is recorded on the `_copy` as
 * `doenetAttributes.typeChangeAtLoad`: `{ code, args }` for an error, which
 * `Copy.js` reports in place of the copy (`typeChangeStatus`), or `"allowed"`
 * when the check passed. What still changes at run time is the value of a
 * math a point is made from, or of a text a number is made from (`doenet-i0053`), and an index whose
 * value names nothing (`doenet-i0054`); neither changes what the component is.
 *
 * Runs after sugar (which makes an `<else>` a `<case>`) and before the list
 * forms and value references, so that it sees the tags the author wrote.
 */
import { collectsNoComponentType } from "./collectComponentTypeAtLoad";
import { isShownIndex } from "./oneShownIndexAtLoad";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { SerializedComponent, SerializedAttribute } from "./types";
import { documentReferents } from "./valueReferences";
import type { itemReader } from "./reorderedItemsAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { typeChangeRule, unrelatedTypeChangeArgs } from "../typeChange";
import { codedDiagnostic } from "../diagnostics";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { errorComponentState } from "./errors";
import { holdsError, isAuthoredListType } from "./listEntryCountAtLoad";
import { TAGS_MAKING_THEIR_CONTENT } from "../../components/abstract/Copy";
import { publicAliasSubstitutions } from "../../StateVariableNameResolver";
import { ownSettingOfWrapper } from "../wrappers";
import { ownPropertiesOfComposite } from "../numItems";
import { LIST_TYPES, writtenComponentType } from "../listTypes";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import {
    checkNamesAfterCollectionsAtLoad,
    type NameAfterCollection,
} from "./namesAfterCollectionsAtLoad";
import { collectionDescriber } from "./collectionsAtLoad";
import { kindOfComponentType } from "../componentKinds";
import {
    copyPicksOne,
    isOnePickChooserWritten,
    pickAttributeOf,
} from "./oneShownAtLoad";
import { vectorOperators, type DiagnosticRecord } from "@doenet/utils";
import { literalText } from "./choiceErrorsAtLoad";
import { referenceWithPropertyCase, suggestionArgs } from "./nameCase";
import { textToAst } from "../math";

/** What `doenetAttributes.typeChangeAtLoad` holds for an error. */
export type TypeChangeAtLoadError = {
    code: string;
    args: Record<string, string | number>;
    /**
     * Reported as an error, though of a code otherwise a warning: a name or
     * property after a `<list>` that names nothing (DIAGNOSTICS-2.7).
     */
    error?: boolean;
};

/**
 * A reference, not written as a tag, to a name declared in the branches of
 * a `<conditionalContent>` or a one-pick `<select>` that does not satisfy
 * the every-branch, same-type rule (CHOICES-1.5, `branchDeclaration`), as is
 * one after an index into the picks of any `<select>` (`$s[2].x`) or into a
 * `<conditionalContent>` (`$cc[1].x`): it names nothing, and `code` with
 * `args` is the warning, which is quoted with the reference as written
 * (`reference` is added by the caller).
 */
export type BranchNameWarning = {
    copy: SerializedComponent;
    code: string;
    args: Record<string, string | number>;
};

/**
 * A warning at load at a reference to a name the branches declare as
 * collections, where the item type of one can't be read, so the every-branch
 * rule can't check it (`doenet-w0224`, CHOICES-1.5, #2745 item 1). The
 * reference is left as it is: it shows the collection shown.
 */
export type ItemTypeUnreadableWarning = BranchNameWarning;

/**
 * What a reference to a name the branches of a `<conditionalContent>` or a
 * one-pick `<select>` declare reads, for the reference cycles decided at
 * load (`referenceCycles.ts`): the components the name names in the branches
 * (`named`, each, as the branch shown may be any of them) and what follows
 * the name (`rest`, a property or an index, empty when the name is the whole
 * reference).
 */
export type BranchRead = {
    named: number[];
    rest: any[];
    /** the `<conditionalContent>` or `<select>` whose branches declare it */
    container: number;
};

/**
 * A warning decided at load about what a property or an index after a
 * `<select>` or `<conditionalContent>` reaches in its options or cases
 * (`checkCollectionItems`), which, unlike a `BranchNameWarning`, leaves the
 * reference as it is: `code` with `args` (`reference` and `suggestion` are
 * added by the caller, from `rest`, the part of the reference after the
 * container, `kind` saying whether it starts with an index or a property).
 */
export type CollectionItemWarning = {
    copy: SerializedComponent;
    code: string;
    args: Record<string, any>;
    kind: "index" | "property";
    /**
     * For an index after options or cases that each hold several, the name
     * the component it would have selected has in every one of them, if it
     * has the same one (`$s[1].q` for `$s[1][1]`).
     */
    childName?: string;
};

/**
 * Whether a component of type `componentType` has the public property
 * `propName`, matched as a reference matches it (without regard to case,
 * through aliases and array entries).
 */
export function typeHasProperty({
    componentType,
    propName,
    componentInfoObjects,
}: {
    componentType: string;
    propName: string;
    componentInfoObjects: ComponentInfoObjects;
}) {
    const componentClass = (
        componentInfoObjects.allComponentClasses as Record<string, any>
    )[componentType];
    if (!componentClass) {
        return false;
    }
    const [mapped] = publicAliasSubstitutions({
        stateVariables: [propName],
        componentClass,
        componentInfoObjects,
    });
    return mapped !== undefined && !mapped.startsWith("__not_public_");
}

/**
 * What the branches of a `<conditionalContent>` (its cases and its
 * `<else>`) or of a `<select>` that picks one (its options; any `<select>`
 * for a name after an index into its picks, `$s[2].x`) declare by one name
 * (`branchDeclaration`):
 *
 * - `none`: no branch declares it;
 * - `ok`: every branch declares it once, with the same tag (`type`,
 *   `undefined` when what one is cannot be known from the DoenetML), and
 *   `canBeAbsent` when no branch may be active (a `<conditionalContent>`
 *   with no `<else>`, here or in a branch); `absent` when, for a name after
 *   it (`$P.x`), what every branch declares by the one before has none of
 *   that name, so that it is a property there (`Absent`);
 *   `unknownBelow` when no branch is known to declare the names after the
 *   first, as each that declares the first is a copy (`declarationsBelow`);
 * - `missing`: the branch `branch` (`case`, `else` or `option`), the
 *   `ordinal`-th of its kind, of `container` has no `name`: the name, or,
 *   for a name after it (`$h.x`), that name in what the branch declares by
 *   the one before it;
 * - `types`: branches of `container` declare `name`, the name or the last
 *   after it, as `<firstType>` and `<secondType>`;
 * - `skip`: not decided here (a branch declares it twice, which the
 *   run time reports as ambiguous, or what a branch holds is not read here).
 */
type BranchDeclaration =
    | { status: "none" }
    | {
          status: "ok";
          type?: string;
          /**
           * When every branch declares a collection of this one item type,
           * of tags that may differ (CHOICES-1.5, `collectionItemType`)
           */
          itemType?: string;
          /**
           * When those tags differ, the tag each branch declares, with the
           * branch, for a property after it (`collectionPropertyIssue`)
           */
          collectionTags?: {
              tag: string;
              branch: "case" | "else" | "option";
              ordinal: number;
          }[];
          canBeAbsent: boolean;
          absent?: Absent;
          unknownBelow?: boolean;
          /**
           * When every branch declares a collection, and the item type of
           * one of them can't be read at load (the first such, with its tag
           * and branch), while those read are alike: the rule can't check
           * them to be alike, a warning at the reference (`doenet-w0224`,
           * CHOICES-1.5, #2745 item 1)
           */
          itemTypeUnreadable?: {
              tag?: string;
              /** the collection, when known (`unreadableRemedy`) */
              collection?: SerializedComponent;
              branch: "case" | "else" | "option";
              ordinal: number;
              container: SerializedComponent;
              name: string;
          };
      }
    | {
          status: "missing";
          container: SerializedComponent;
          branch: "case" | "else" | "option";
          ordinal: number;
          name: string;
          /**
           * When `name` is a property after collections of different tags
           * (`collectionTags`), the name it is after and the tag that name
           * has in the branch that lacks the property
           */
          propertyOf?: { holder: string; holderType: string };
      }
    | {
          status: "types";
          container: SerializedComponent;
          branch: "case" | "option";
          firstType: string;
          secondType: string;
          /** each type known, once */
          types: string[];
          name: string;
          property?: boolean;
          /**
           * When every branch declares a collection whose item type is
           * known, and those differ (CHOICES-1.5): the first item type
           * and another, which the message names in place of the tags
           */
          itemTypes?: {
              firstItemType: string;
              secondItemType: string;
              collectionTags: {
                  tag: string;
                  branch: "case" | "else" | "option";
                  ordinal: number;
              }[];
          };
          /**
           * Whether the container is reached through an iteration or a copy
           * on the way (`branchNameOf`), whose types `decide` does not read
           */
          reachedThrough?: boolean;
          /**
           * Whether an index follows the last name (`$cc.x[1]`), so that what
           * a tag is made from is in what the branches declare, which
           * `decide` does not read (#2745 item 5)
           */
          intoItems?: boolean;
          /** as for `ok` */
          canBeAbsent: boolean;
      }
    | { status: "skip" };

/**
 * One declaration found in a branch (`visibleDeclarations`): its tag
 * (`undefined` when unknown) and whether it can be absent, with
 * `unknownBelow` when what it declares by the names after the first is not
 * known (a copy), a failure of a nested branch container, or, for a name
 * after the first (`$h.x`), the name a component on the way lacks
 * (`absent`, `Absent`), so that branches lacking names at different depths (`$h.x.y`, one branch's
 * `h` lacking `x`, another's `h.x` lacking `y`) are told apart, and whether
 * what lacks it can itself be absent (`canBeAbsent`).
 */
type VisibleDeclaration =
    | {
          type?: string;
          /** see `collectionItemType` */
          itemType?: string;
          canBeAbsent: boolean;
          unknownBelow?: boolean;
          /**
           * Whether, in a branch container this stands for, the item type of
           * a collection can't be read, `itemType` being that of those read
           * (`itemTypeUnreadable`)
           */
          unreadableBelow?: boolean;
          /**
           * The collection whose item type can't be read, this one or one
           * below (`unreadableBelow`), for the message's suggestion
           */
          unreadable?: SerializedComponent;
      }
    | { failure: BranchDeclaration }
    | {
          absent: Absent;
          canBeAbsent?: boolean;
          type?: string;
          itemType?: string;
          /**
           * Whether what lacks the name is a collection, after which a name
           * names nothing (LISTS-2.3), so that where another branch's has it, the
           * types of what the names before it name are compared first
           */
          afterCollection?: boolean;
      };

/**
 * A name after the first of a reference (`x` of `$h.x`) that what the names
 * before it declare has none of, with the number of names checked from it to
 * the end (`remaining`).
 */
type Absent = { name: string; remaining: number };

/** Why a composite does not always hold exactly one component. */
type NotOne =
    /** a selector whose `numToSelect` (`numSamples`) is not written as 1 */
    | { reason: "numToSelect"; attribute: string }
    /** a composite that can hold any number, such as a `<repeat>` */
    | { reason: "anyNumber" }
    /**
     * a part (a case, an option, an iteration), or a composite itself
     * (`other`), that holds `count`; or a list the author writes, held in
     * one, whose entries are `count` (`entries`), which is how many it
     * stands for wherever it is held (`listHolding`)
     */
    | { reason: "count"; count: number; part: Part };

/** What a count of `NotOne` is of. */
type Part = "case" | "option" | "iteration" | "other" | "entries";

/**
 * What a composite, or a part of one, can hold, read from the DoenetML:
 * whether it always holds exactly one component (`notOne` when not, and
 * why), the types it can hold, and whether some of them are not known.
 * `skip` when an error is there already, or what it holds is the copy
 * itself, so nothing more is reported.
 */
type Holding = {
    notOne?: NotOne;
    /** the tag of the composite `notOne` is about */
    notOneTag?: string;
    types: Set<string>;
    /** what of it has a type the DoenetML does not give */
    unknown?: "property" | "reference";
    skip?: boolean;
    /**
     * For a type among `types` that is an input whose value's type is
     * decided from what is written (`<choiceInput>`, `<slider>`,
     * `propertyTypesAtLoad.ts`), the type of that value, which a tag made
     * from it reads (`readsImplicitProp`).
     */
    valueTypes?: Record<string, string>;
    /**
     * When it is exactly one component of a tag that makes its list of
     * values itself (`isSelfMadeList`, a `<sequence>`), that tag: a tag of
     * the same type is made from it as one component, though any other tag
     * reads it as the values it holds (#2501).
     */
    self?: string;
    /**
     * Whether it may hold fewer components than its count (or than one,
     * without `notOne`): a `<conditionalContent>` with no `<else>`, which
     * may show no case, or a case or option holding nothing beside others
     * holding one. A count is
     * then the most it may hold, which a message says (`e0064`'s "may hold
     * up to").
     */
    fewer?: boolean;
    /**
     * Whether one of the items it holds is a `<group>` of several
     * components (LISTS-2.4), which an index picks whole: `$l[1]` of a
     * `<list>` holding one is not one component.
     */
    groupItem?: boolean;
};

/**
 * Tags that hold a fixed number of items, any of which an index picks
 * (LISTS-1.3): `$l[1]` is one of them, one component unless that item is a
 * `<group>` of several (`groupItem`).
 */
const INDEX_PICKS_ITEM = new Set(["list", "sort", "shuffle"]);

/** The composites that can hold any number of components. */
const HOLD_ANY_NUMBER = new Set([
    "repeat",
    "repeatForSequence",
    "collect",
    "sequence",
    "intersection",
]);

/**
 * In the names of a reference held to the every-branch rule (`namesOf`), an
 * index between two names (`$h[1].x`), which no name can be.
 */
const INDEX = "[]";

/**
 * Integer, number and math are one type (LISTS-2.5, LISTS-2.8): the
 * key under which a collection's item type is compared by the every-branch
 * rule (CHOICES-1.5's "a collection of T"), so that a `<numberList>` in one case
 * and a `<mathList>` in another are alike.
 */
export function valueTypeKey(type: string) {
    return type === "integer" || type === "number" ? "math" : type;
}

/**
 * The item type of a collection whose items the load can't read
 * (`collectionItemType`): the every-branch rule can't check it to be the same
 * in every branch, which is a warning at load, not an error (CHOICES-1.5, #2745 item 1; DIAGNOSTICS-2.7).
 */
const UNREADABLE_ITEM_TYPE = "(unreadable)";

/**
 * The item type of a `<repeat>` whose iteration is not one component
 * (LISTS-1.3): an iteration, which differs from any value type (#2745 item 3).
 */
const ITERATION_ITEM_TYPE = "iteration";

/** Of item types alike by `valueTypeKey`, the widest: a math if any is one. */
function widestValueType(types: string[]) {
    for (const widest of ["math", "number"]) {
        if (types.includes(widest)) {
            return widest;
        }
    }
    return types[0];
}

/** The composites that hold what is written in them, reordered or not. */
const HOLD_CHILDREN = new Set(["group", "sort", "shuffle", "list"]);

/** The composites that hold their children reordered. */
const REORDERING = new Set(["sort", "shuffle"]);

/**
 * The properties that hold the items of the attribute of the same name as
 * written, one each, by the type of their component: a point's `xs` of
 * `xs="1 2"`, a polygon's `vertices`. Others may hold another count (a
 * function's `domain` holds one interval per input; a triangle's `vertices`
 * three), so a scalar tag of them is left to run time.
 */
const ITEMS_AS_WRITTEN: Record<string, string[] | undefined> = {
    point: ["xs"],
    polyline: ["vertices"],
    polygon: ["vertices"],
};

/**
 * The number of items the property of `owner` that `ITEMS_AS_WRITTEN` names
 * holds when its attribute writes `written`: a point has a `z` coordinate
 * with `z` and a `y` with `y`, so `xs="5" y="3"` is two coordinates, and
 * its `coords` replace `xs`, so `xs="1 2" coords="(1,2,3)"` is three
 * (`numDimensions` in `Point.js`). `undefined` when something the load
 * doesn't read decides the count: `coords` that aren't a tuple written
 * out (`coords="$Q"`, `coords="(1,$a)"`), or what the point extends or
 * copies, whose coordinates it may take.
 */
function itemsHeld(
    owner: SerializedComponent,
    written: number,
): number | undefined {
    if (owner.componentType !== "point") {
        return written;
    }
    const attributes: any = owner.attributes ?? {};
    if (owner.extending) {
        return undefined;
    }
    const fewest = attributes.z ? 3 : attributes.y ? 2 : 0;
    if (attributes.coords) {
        const size = tupleSizeWritten(attributes.coords);
        return size === undefined ? undefined : Math.max(size, fewest);
    }
    return Math.max(written, fewest);
}

/**
 * The number of entries of the tuple `attribute` is written as, only text
 * (`"(1,2,3)"` is 3); `undefined` for anything else: a reference in it, or
 * a math whose size its value decides.
 */
function tupleSizeWritten(attribute: SerializedAttribute): number | undefined {
    const text = literalText(attribute);
    if (text === undefined) {
        return undefined;
    }
    let tree: unknown;
    try {
        tree = textToAst.convert(text);
    } catch {
        return undefined;
    }
    return Array.isArray(tree) && vectorOperators.includes(tree[0])
        ? tree.length - 1
        : undefined;
}

/**
 * The collections whose index picks one item that is the component written
 * there (or a reference to one), not a wrapper as an iteration or a pick is
 * (REFERENCES-2.2): a `<collect>`, `<sort>` or `<shuffle>`, built as a composite
 * or as a list (`listForms.ts`).
 */
const INDEX_PICKS_ONE_COMPONENT = new Set([
    "collect",
    "sort",
    "shuffle",
    "_collectList",
    "_sortList",
    "_shuffleList",
]);

/**
 * The codes of what `checkTypeChangesAtLoad` finds that make a reference
 * written as a tag name nothing (VALUES-1.2): a literal index past the picks
 * (`doenet-w0181`). The tag is then missing, with the warning. A name the
 * every-branch rule rejects is an error (`doenet-e0093`, `doenet-e0094`,
 * CHOICES-1.5), as is an index into branches that do not each hold one component
 * of one type (`doenet-e0095`).
 */
export const MISSING_AT_LOAD_CODES = new Set([
    "doenet-w0181",
    // a name or a property after a collection (LISTS-2.3,
    // `namesAfterCollectionsAtLoad.ts`), marked before these checks
    "doenet-w0200",
]);

/**
 * The diagnostic for what `checkTypeChangesAtLoad` decided of a reference
 * written as the tag `writtenType` (`mark`, its `typeChangeAtLoad`), quoting
 * the reference as written (`source`): a warning for a reference that names
 * nothing (`MISSING_AT_LOAD_CODES`), else an error. It is reported when the
 * document loads (`reportTypeChangesAtLoad`), and again, the same, where the
 * copy is made (`Copy.js`), which is kept once.
 */
export function typeChangeAtLoadDiagnostic({
    mark,
    writtenType,
    source,
}: {
    mark: TypeChangeAtLoadError;
    writtenType: string | undefined;
    source: string;
}) {
    // A reference that names nothing (an index past what a selector picks,
    // or a name the branches of a container do not all declare,
    // `branchNameIssue`) is quoted as a reference.
    const args = [
        "doenet-w0181",
        "doenet-e0093",
        "doenet-e0094",
        "doenet-e0095",
        "doenet-e0103",
        "doenet-e0106",
        "doenet-w0200",
    ].includes(mark.code)
        ? { reference: source, ...mark.args }
        : { componentType: writtenType, source, ...mark.args };
    // A reference that names nothing gives a missing tag, with the warning
    // the same reference written bare gives (REFERENCES-1.1); only a type is an error.
    // (After a `<list>`, a name or property that names nothing is an error,
    // DIAGNOSTICS-2.7, `namesAfterCollectionsAtLoad.ts`.)
    const level: "warning" | "error" =
        MISSING_AT_LOAD_CODES.has(mark.code) && !mark.error
            ? "warning"
            : "error";
    return {
        level,
        diagnostic: codedDiagnostic({
            type: level,
            code: mark.code as any,
            args: args as any,
        }),
    };
}

/**
 * The diagnostic of each reference written as a tag that
 * `checkTypeChangesAtLoad` decided (`typeChangeAtLoad`) among
 * `serializedComponents`, reported when the document loads, wherever the tag
 * is: in a case that is not true, or in the template of a repeat with no
 * iterations, it is made only after an interaction, and an error that first
 * shows then would show to a student, not to the author. The copy reports
 * the same diagnostic again when it is made (`Copy.js`), which is kept once.
 */
export function reportTypeChangesAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
    referenceErrors,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    sources: readonly string[];
    /**
     * Where a reference that is an error at load is a blank, the error
     * for it, by the blank's index, for `showReferenceErrorsAtLoad` to show
     * beside it: given the copy of each property its component's tag
     * doesn't have (`doenet-e0106`).
     */
    referenceErrors: Map<number, DiagnosticRecord>;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];
    const byIdx = new Map<number, SerializedComponent>();
    const marked: SerializedComponent[] = [];
    const seen = new Set<SerializedComponent>();
    function visit(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object" || seen.has(component)) {
                continue;
            }
            seen.add(component);
            byIdx.set(component.componentIdx, component);
            const mark = component.doenetAttributes?.typeChangeAtLoad;
            if (mark && mark !== "allowed") {
                marked.push(component);
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children);
                }
            }
            visit(component.children ?? []);
        }
    }
    visit(serializedComponents);

    for (const copy of marked) {
        const mark = copy.doenetAttributes!
            .typeChangeAtLoad as TypeChangeAtLoadError;
        const forList = copy.doenetAttributes?.forList;
        // a typed list made from a `<list>` is written `<list>`
        const listWritten =
            forList !== undefined ? byIdx.get(forList) : undefined;
        const writtenValue =
            forList !== undefined
                ? listWritten && writtenComponentType(listWritten)
                : (copy.attributes?._createComponentOfType as any)?.primitive
                      ?.value;
        const writtenType =
            writtenValue &&
            (componentInfoObjects.componentTypeAsWritten(writtenValue) ??
                writtenValue);
        const originalPath = copy.extending
            ? (unwrapSource(copy.extending as any) as any)?.originalPath
            : undefined;
        if (!originalPath?.length) {
            continue;
        }
        const source = doenetMLReferenceAsWritten(originalPath, sources);
        const { diagnostic } = typeChangeAtLoadDiagnostic({
            mark,
            writtenType,
            source,
        });
        const placed = {
            ...diagnostic,
            position: copy.position,
            sourceDoc: copy.sourceDoc,
        };
        diagnostics.push(placed);
        if (mark.code === "doenet-e0106") {
            // A property its component's tag doesn't have
            // (`propertyNotOnComponent`): a blank in its place, as a name
            // that names nothing is (`convertNormalizedDast.ts`), and the
            // error shown where what holds it can show one
            // (`showReferenceErrorsAtLoad`; DIAGNOSTICS-2.7, DIAGNOSTICS-2.5).
            const ref: any = unwrapSource(copy.extending as any);
            const key = Object.keys(copy.extending as any)[0];
            copy.extending = {
                [key]: {
                    ...ref,
                    nodeIdx: -1,
                    unresolvedPath: null,
                    nodesInResolvedPath: [],
                },
            } as any;
            const { typeChangeAtLoad: _reported, ...rest } =
                copy.doenetAttributes ?? {};
            copy.doenetAttributes = { ...rest, noReferent: true };
            referenceErrors.set(copy.componentIdx, placed);
            continue;
        }
        if (mark.code === "doenet-e0005") {
            // The tag in what it is of, made from itself without end: the
            // error, in place of the copy, from load, as for any reference on
            // a cycle (`referenceCycles.ts`). A copy written with `copy` or
            // `copyWithState` reads what it is of before it is replaced when
            // the document runs, which closes the cycle and stops it.
            const errorComponent = copy as any;
            errorComponent.componentType = "_error";
            errorComponent.state = errorComponentState(placed.message, placed);
            errorComponent.attributes = {};
            errorComponent.children = [];
            errorComponent.doenetAttributes = {};
            delete errorComponent.extending;
        }
    }
    return diagnostics;
}

/**
 * Check every reference written as a tag in `serializedComponents`, marking
 * what is found on it (see above).
 */
export function checkTypeChangesAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources = [],
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    /** The DoenetML, for the suggestions of `doenet-w0200`. */
    sources?: readonly string[];
}): {
    branchNameWarnings: BranchNameWarning[];
    itemTypeUnreadableWarnings: ItemTypeUnreadableWarning[];
    collectionItemWarnings: CollectionItemWarning[];
    branchReads: Map<SerializedComponent, BranchRead>;
    /** a name or a property after a collection (LISTS-2.3, `doenet-w0200`) */
    nameAfterCollectionDiagnostics: NameAfterCollection[];
} {
    const branchNameWarnings: BranchNameWarning[] = [];
    const itemTypeUnreadableWarnings: ItemTypeUnreadableWarning[] = [];
    const collectionItemWarnings: CollectionItemWarning[] = [];
    const branchReads = new Map<SerializedComponent, BranchRead>();

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    // What the items of a collection are (LISTS-2.5, REPEATS-2.1), made when first
    // needed
    let reader: ReturnType<typeof itemReader> | undefined;
    // The type of each property, from its component or the DoenetML (TYPES-1.1)
    const properties = propertyTypeReader({ componentInfoObjects, referents });
    // What a collection is, holds and counts (`collectionsAtLoad.ts`)
    const collections = collectionDescriber({
        componentInfoObjects,
        referents,
    });

    /**
     * What each composite or copy a reference names holds
     * (`referenceHolding`), by its index, kept when nothing in finding it
     * met what was being found already (`seenHits`), with the components
     * finding it checked against `seen` (`touched`). Where none of those
     * is being found already, finding it again would follow the same path
     * and meet nothing, so the result is the same however it was reached,
     * and it is found once however many references, or parts, name it.
     * Without it, cases that each name a composite whose cases each name
     * another would be read once per path, doubling with each level. Where
     * one of them is being found already (it is reached from inside a
     * cycle through it), it is found again, and that meets the cycle.
     */
    let heldByIdx = new Map<number, { held: Holding; touched: Set<number> }>();
    /**
     * What one instance of each selector or repeat an index selects holds
     * (`instanceHolding`), kept as `heldByIdx` keeps what all of it holds.
     */
    let instanceByIdx = new Map<
        number,
        { held: Holding; touched: Set<number> }
    >();

    /**
     * How `holding` reads what it can't read otherwise, for the item type of
     * a collection the every-branch rule compares (`collectionItemType`):
     * - `typedRepeats`: the value of a `<repeat>` with a written `type` is of
     *   that type, whatever its `for` holds (REPEATS-2.1);
     * - `entries`: a property of several values (`$P.xs`) is any number of
     *   components of its entries' type, as a `<sort>` or `<shuffle>`
     *   reads it (LISTS-2.5);
     * - `assumeTyped`: the value of the `<repeat>` of that index is a math,
     *   to find whether writing `type` on it would make its items readable
     *   (`unreadableRemedy`).
     * Each way is read with caches of its own (`readingAs`).
     */
    let reading: {
        typedRepeats?: boolean;
        entries?: boolean;
        assumeTyped?: number;
    } = {};
    const cachesByReading = new Map<
        string,
        { held: typeof heldByIdx; instance: typeof instanceByIdx }
    >();
    cachesByReading.set(JSON.stringify(reading), {
        held: heldByIdx,
        instance: instanceByIdx,
    });

    /** `compute`, with `holding` reading as `how` says (`reading`). */
    function readingAs<T>(how: typeof reading, compute: () => T): T {
        const key = JSON.stringify(how);
        let caches = cachesByReading.get(key);
        if (!caches) {
            caches = { held: new Map(), instance: new Map() };
            cachesByReading.set(key, caches);
        }
        const before = { reading, heldByIdx, instanceByIdx };
        reading = how;
        heldByIdx = caches.held;
        instanceByIdx = caches.instance;
        try {
            return compute();
        } finally {
            ({ reading, heldByIdx, instanceByIdx } = before);
        }
    }
    /** How many times a search met what it was finding already. */
    let seenHits = 0;
    /**
     * The components checked against `seen` while deciding one reference,
     * in order, from which `touched` of what `heldByIdx` keeps is taken.
     */
    let trail: number[] = [];

    /**
     * What `descendantsNamed` found, by the index of the component searched
     * and the name, so that a component is searched once for a name however
     * many references (`$s.x`, `$s.title`) start from it.
     */
    const namedBelowByKey = new Map<string, SerializedComponent[] | null>();

    /**
     * What `branchContainerAt` found, by the index and whether it is for a
     * name after an index into picks.
     */
    const containerByKey = new Map<string, SerializedComponent | undefined>();

    /** What `literalBounds` found, by the index of the copy. */
    const boundsByCopy = new Map<number, TypeChangeAtLoadError | undefined>();

    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;

    // Matched exactly, as a tag is (NAMES-1.1), and a tag written as a
    // value (`<collect componentType>`, NAMES-1.1), which was given the tag's
    // spelling before the document loads if written in another case.
    function canonicalType(type: string | undefined) {
        return type === undefined
            ? undefined
            : componentInfoObjects.componentTypeAsWritten(type);
    }

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    /**
     * The attribute that says how many a chooser or sampler of
     * `componentType` picks (`numToSelect`, `numSamples`), read from its
     * class as the description reads it (`pickAttributeOf`), or
     * `undefined` for any other tag.
     */
    function pickAttribute(componentType: string) {
        return (
            pickAttributeOf(componentType, componentInfoObjects) ?? undefined
        );
    }

    /** Whether what a component of this type holds is read here. */
    function isHolder(componentType: string) {
        return (
            isComposite(componentType) ||
            HOLD_ANY_NUMBER.has(componentType) ||
            pickAttribute(componentType) !== undefined
        );
    }

    /** The reference a `_copy` is of. */
    function refOf(component: SerializedComponent) {
        const extending: any = component.extending;
        if (!extending) {
            return undefined;
        }
        return unwrapSource(extending) as
            | {
                  nodeIdx: number;
                  unresolvedPath: any[] | null;
                  originalPath: any[];
              }
            | undefined;
    }

    /** The text an attribute is written as, if it is only text. */
    function literalText(attribute: SerializedAttribute | undefined) {
        if (attribute === undefined) {
            return undefined;
        }
        const attr: any = attribute;
        if (attr.type === "primitive") {
            return String(attr.primitive.value);
        }
        const children =
            attr.type === "component"
                ? attr.component?.children
                : attr.type === "unresolved"
                  ? attr.children
                  : undefined;
        if (
            Array.isArray(children) &&
            children.every((child: unknown) => typeof child === "string")
        ) {
            return children.join("").trim();
        }
        return undefined;
    }

    /**
     * An attribute of `component`, matched exactly (NAMES-1.1): one
     * written in another case was given the component's spelling before the
     * document loads (`doenet-w0197`).
     */
    function attributeOf(component: SerializedComponent, name: string) {
        const attributes = component.attributes ?? {};
        return Object.hasOwn(attributes, name) ? attributes[name] : undefined;
    }

    /**
     * How many a selector picks, when written as a whole number, or
     * `undefined` when it is not (a reference, an expression).
     */
    function numPicked(component: SerializedComponent) {
        const attribute = attributeOf(
            component,
            pickAttribute(component.componentType)!,
        );
        if (attribute === undefined) {
            return 1;
        }
        const text = literalText(attribute);
        if (text === undefined || !/^\d+$/.test(text)) {
            return undefined;
        }
        return Number(text);
    }

    /**
     * The type of the components a list the document makes, such as a
     * `<selectFromSequence>`, holds: the description's (`entryTagOf`).
     */
    function entryType(component: SerializedComponent) {
        return collections.entryTagOf(component);
    }

    /**
     * The children of a case, through the `<group>` with no attributes that
     * its sugar wraps them in.
     */
    function withoutSugarGroup(children: (SerializedComponent | string)[]) {
        const shown = children.filter(
            (child) => typeof child !== "string" || child.trim() !== "",
        );
        const [only] = shown;
        if (
            shown.length === 1 &&
            typeof only === "object" &&
            only.componentType === "group" &&
            Object.keys(only.attributes ?? {}).length === 0
        ) {
            return only.children;
        }
        return children;
    }

    /** What the children of a group, a case or an option hold together. */
    function childrenHolding(
        children: (SerializedComponent | string)[],
        part: Part,
        seen: Set<number>,
    ): Holding {
        const holdings: Holding[] = [];
        for (const child of children) {
            if (typeof child === "string") {
                if (child.trim() !== "") {
                    holdings.push({ types: new Set(["text"]) });
                }
                continue;
            }
            // A `<setup>`, and the one a repeat makes for its `valueName`
            // and `indexName`, show nothing. Nor does a component in error
            // beside others: it is missing (#2482), so `<group><math>(1,2)
            // </math><repeat for=""/></group>` holds one math (#2488). Alone,
            // it is the error, about which nothing more is said (`skip`).
            if (
                child.componentType === "setup" ||
                child.componentType === "_repeatSetup" ||
                (child.componentType === "_error" &&
                    children.some(
                        (other) =>
                            other !== child &&
                            (typeof other === "object" || other.trim() !== ""),
                    ))
            ) {
                continue;
            }
            holdings.push(itemHolding(child, seen));
        }
        const types = new Set<string>();
        let unknown: Holding["unknown"];
        for (const holding of holdings) {
            if (holding.skip) {
                return { types, skip: true };
            }
            holding.types.forEach((type) => types.add(type));
            unknown ??= holding.unknown;
        }
        if (holdings.length === 1) {
            return holdings[0];
        }
        // How many they hold together, `<group/><math/><math/>` two, or,
        // with what may hold fewer (`fewer`), the most they may hold.
        let total = 0;
        let holdsNothing = false;
        let fewer = false;
        for (const holding of holdings) {
            const count = countOf(holding);
            if (count === undefined) {
                // it does not always hold one number of components,
                // whatever the others hold
                return {
                    notOne: holding.notOne,
                    notOneTag: holding.notOneTag,
                    types,
                    unknown,
                    ...(holding.fewer && { fewer: true }),
                };
            }
            total += count;
            holdsNothing ||= count === 0;
            fewer ||= Boolean(holding.fewer);
        }
        if (total === 1) {
            // One component beside what holds nothing (a `<group/>` beside
            // a `<math>`) is one, but the copy is made from each of them
            // (`replacementSourceIdentities` stops at a group), so it could
            // not be made from that one: not decided, rather than an error
            // that it holds more.
            return holdsNothing
                ? { types, skip: true }
                : { types, unknown, ...(fewer && { fewer: true }) };
        }
        return {
            notOne: { reason: "count", count: total, part },
            types,
            unknown,
            ...(fewer && { fewer: true }),
            ...(holdings.some(isGroupOfSeveral) && { groupItem: true }),
        };
    }

    /** Whether `h` is, or holds as an item, a `<group>` of several. */
    function isGroupOfSeveral(h: Holding) {
        return (
            Boolean(h.groupItem) ||
            (h.notOneTag === "group" &&
                h.notOne?.reason === "count" &&
                h.notOne.count > 1)
        );
    }

    /**
     * How many components `h` always holds, or `undefined` when that is not
     * one number (a count of a case, a `<repeat>`). A list the author writes
     * always holds its entries (`listHolding`): a group of a `<mathList>`
     * of two and a `<math>` holds three. With `listEntriesUnread`, such a
     * list's count is left undecided, as for a name after a pick
     * (`partItems`), where a list is one component.
     */
    function countOf(h: Holding, listEntriesUnread = false) {
        if (h.notOne === undefined) {
            return 1;
        }
        if (h.notOne.reason === "count" && h.notOne.part === "entries") {
            return listEntriesUnread ? undefined : h.notOne.count;
        }
        return h.notOne.reason === "count" && h.notOne.part === "other"
            ? h.notOne.count
            : undefined;
    }

    /**
     * What one of `holdings` holds, where which one is not known from the
     * DoenetML (each a component of one name in a different option).
     */
    /**
     * Of `current`, the branch kept so far for why what holds them does not
     * hold one component, and `next`, the one to keep: the first that does
     * not, except that a branch holding nothing, which gives a missing tag
     * while it is chosen (REFERENCES-1.1), gives way to a later one that holds several
     * or a varying number, which is an error whichever is first.
     */
    function preferredNotOne(
        current: Holding | undefined,
        next: Holding,
    ): Holding | undefined {
        if (!next.notOne) {
            return current;
        }
        if (!current || (holdsNothing(current) && !holdsNothing(next))) {
            return next;
        }
        return current;
    }

    /** Whether `h` fails to hold one component only by holding nothing. */
    function holdsNothing(h: Holding) {
        return h.notOne?.reason === "count" && h.notOne.count === 0;
    }

    /**
     * The `valueTypes` of two holdings together: an input of one type whose
     * value's type differs between them is not decided (left out).
     */
    function mergedValueTypes(
        a: Holding["valueTypes"],
        b: Holding["valueTypes"],
    ): Holding["valueTypes"] {
        if (!a || !b) {
            return a ?? b;
        }
        const result: Record<string, string> = { ...a };
        for (const [type, valueType] of Object.entries(b)) {
            if (type in result && result[type] !== valueType) {
                result[type] = "";
            } else {
                result[type] ??= valueType;
            }
        }
        return result;
    }

    /**
     * One component `node` of the type `componentType`, which is not a
     * composite, with the type of its value when it is an input whose
     * value's type is decided from what is written (`valueTypes`).
     */
    function componentHolding(
        componentType: string,
        node: SerializedComponent | undefined,
    ): Holding {
        const variable = allClasses[componentType]?.variableForImplicitProp;
        const decided =
            node && variable && node.componentType !== "_placeholder"
                ? properties.propertyTypesOf(node)[variable]
                : undefined;
        // of entries that may differ in type (an `<answer>`'s responses),
        // the one type they share, if they share one
        const valueType = Array.isArray(decided)
            ? new Set(decided).size === 1
                ? decided[0]
                : undefined
            : decided;
        return {
            types: new Set([componentType]),
            ...(valueType !== undefined && {
                valueTypes: { [componentType]: valueType },
            }),
        };
    }

    /**
     * What a reference to a property (`$P.x`, `$t.categories[1]`) holds:
     * one component of the property's type, which its component declares
     * or the DoenetML decides (`propertyTypesAtLoad.ts`). A property of a
     * composite (of each of its items, LISTS-2.3), or of several values, or a
     * list, is not decided here; one whose type the DoenetML does not
     * decide is `unknown` (TYPES-2.3).
     */
    function propertyHolding(copy: SerializedComponent): Holding {
        const property = properties.propertyOfReference(copy);
        if (!property || "undecided" in property) {
            return { types: new Set(), unknown: "property" };
        }
        if (
            isHolder(property.type) ||
            property.type === "group" ||
            allClasses[property.type]?.listEntryComponentType !== undefined
        ) {
            return { types: new Set(), skip: true };
        }
        if (property.several) {
            // any number of values of its type, when the item type of a
            // `<sort>` or `<shuffle>` holding it is read (`reading`)
            if (reading.entries && allClasses[property.type] !== undefined) {
                return {
                    notOne: { reason: "anyNumber" },
                    types: new Set([property.type]),
                };
            }
            // a list (LISTS-1.8), of as many items as the list its
            // attribute is written as holds, when the DoenetML decides it:
            // `<math extend="$P.xs"/>` of `xs="1 2"` is two maths (LISTS-1.3)
            const written = writtenListOfProperty(copy);
            if (written !== undefined) {
                const held = listHolding(written.list, written.held);
                return held.notOne ? { ...held, notOneTag: "list" } : held;
            }
            // or as many as the tag of its component decides (#2794)
            const count = countOfPropertyAtLoad(copy);
            if (count !== undefined && allClasses[property.type]) {
                return count === 1
                    ? { types: new Set([property.type]) }
                    : {
                          notOne: { reason: "count", count, part: "entries" },
                          notOneTag: "list",
                          types: new Set([property.type]),
                      };
            }
            return { types: new Set(), skip: true };
        }
        return { types: new Set([property.type]) };
    }

    /**
     * The list a property holding several values (`$P.xs`) is written as:
     * the attribute of its component of the same name, when it is a list
     * the author writes (`xs="1 2"`) and the property holds just its items
     * (`ITEMS_AS_WRITTEN`), with the number of items it holds for the
     * number the list writes (`itemsHeld`); `undefined` otherwise (a
     * property computed from others, not written, or whose count another
     * attribute decides, as a function's `domain` has one interval per
     * input).
     */
    function writtenListOfProperty(copy: SerializedComponent):
        | {
              list: SerializedComponent;
              held: (written: number) => number | undefined;
          }
        | undefined {
        const ref = refOf(copy);
        const part = ref?.unresolvedPath?.[0];
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            ref.unresolvedPath?.length !== 1 ||
            (part.index ?? []).length > 0
        ) {
            return undefined;
        }
        const owner = referents.componentsByIdx.get(ref.nodeIdx);
        if (
            !ITEMS_AS_WRITTEN[owner?.componentType ?? ""]?.includes(part.name)
        ) {
            return undefined;
        }
        const attribute: any = owner?.attributes?.[part.name];
        const list =
            attribute?.type === "component" ? attribute.component : undefined;
        return owner &&
            list &&
            !list.extending &&
            isAuthoredListType(list.componentType, componentInfoObjects)
            ? { list, held: (written) => itemsHeld(owner, written) }
            : undefined;
    }

    /**
     * The number of values of the property holding several that `copy`
     * names, when its component's tag and literal attributes decide it and
     * no list is written for it (`writtenListOfProperty`): a `<triangle>`'s
     * `vertices` are three, a `<rectangle>`'s four, a `<polygon>` or
     * `<polyline>` written without `vertices` has none, and a `<function>`'s
     * `domain` has an interval per input, as many as its `variables` or
     * `numInputs` write. `undefined` otherwise: a value decides it.
     */
    function countOfPropertyAtLoad(
        copy: SerializedComponent,
    ): number | undefined {
        const ref = refOf(copy);
        const part = ref?.unresolvedPath?.[0];
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            ref.unresolvedPath?.length !== 1 ||
            (part.index ?? []).length > 0
        ) {
            return undefined;
        }
        const owner = referents.componentsByIdx.get(ref.nodeIdx);
        if (!owner || owner.extending) {
            return undefined;
        }
        const name = String(part.name).toLowerCase();
        const attributes: Record<string, any> = owner.attributes ?? {};
        if (name === "vertices") {
            if (owner.componentType === "triangle") {
                return 3;
            }
            if (owner.componentType === "rectangle") {
                return 4;
            }
            if (
                ["polygon", "polyline"].includes(owner.componentType) &&
                attributes.vertices === undefined
            ) {
                return 0;
            }
            return undefined;
        }
        if (name === "domain" && owner.componentType === "function") {
            if (attributes.numInputs !== undefined) {
                const text = literalText(attributes.numInputs);
                const numInputs = text === undefined ? NaN : Number(text);
                return Number.isInteger(numInputs) && numInputs >= 0
                    ? numInputs
                    : undefined;
            }
            if (attributes.variable !== undefined) {
                return literalText(attributes.variable) === undefined
                    ? undefined
                    : 1;
            }
            const variables =
                attributes.variables === undefined
                    ? undefined
                    : literalText(attributes.variables);
            if (variables === undefined) {
                return undefined;
            }
            return Math.max(
                1,
                variables.split(/[\s,]+/).filter((v) => v !== "").length,
            );
        }
        return undefined;
    }

    function eitherOf(holdings: Holding[]): Holding {
        if (holdings.length === 1) {
            return holdings[0];
        }
        const types = new Set<string>();
        let unknown: Holding["unknown"];
        let notOneOf: Holding | undefined;
        let valueTypes: Holding["valueTypes"];
        let fewer = false;
        for (const holding of holdings) {
            if (holding.skip) {
                return { types, skip: true };
            }
            holding.types.forEach((type) => types.add(type));
            unknown ??= holding.unknown;
            notOneOf = preferredNotOne(notOneOf, holding);
            valueTypes = mergedValueTypes(valueTypes, holding.valueTypes);
            fewer ||= Boolean(holding.fewer);
        }
        return {
            ...(notOneOf && {
                notOne: notOneOf.notOne,
                notOneTag: notOneOf.notOneTag,
            }),
            ...((notOneOf ? notOneOf.fewer : fewer) && { fewer: true }),
            types,
            unknown,
            ...(valueTypes && { valueTypes }),
        };
    }

    /**
     * What `node`, a composite or a copy reached by a reference, holds, as
     * `compute` finds it from the components `seen` and `node`, kept in
     * `cache` (see `heldByIdx`). `skip` when `node` is being found already:
     * what it holds holds itself (`doenet-e0005`).
     */
    function cachedHolding(
        cache: Map<number, { held: Holding; touched: Set<number> }>,
        node: SerializedComponent,
        seen: Set<number>,
        compute: (seenBelow: Set<number>) => Holding,
    ): Holding {
        const idx = node.componentIdx;
        trail.push(idx);
        if (seen.has(idx)) {
            seenHits++;
            return { types: new Set(), skip: true };
        }
        const known = cache.get(idx);
        if (known && ![...seen].some((i) => known.touched.has(i))) {
            trail.push(...known.touched);
            return known.held;
        }
        const hitsBefore = seenHits;
        const trailBefore = trail.length;
        const held = compute(new Set(seen).add(idx));
        if (seenHits === hitsBefore && !known) {
            cache.set(idx, {
                held,
                touched: new Set(trail.slice(trailBefore - 1)),
            });
        }
        return held;
    }

    /** What one component written in a composite stands for. */
    function itemHolding(
        item: SerializedComponent,
        seen: Set<number>,
    ): Holding {
        const componentType = item.componentType;
        if (componentType === "_error") {
            return { types: new Set(), skip: true };
        }
        if (componentType === "_copy") {
            const written = canonicalType(
                literalText(item.attributes._createComponentOfType),
            );
            const picks = written ? pickAttribute(written) : undefined;
            if (
                written &&
                picks !== undefined &&
                attributeOf(item, picks) !== undefined &&
                (item.children ?? []).every(
                    (child) => typeof child === "string" && child.trim() === "",
                )
            ) {
                return chooserCopyHolding(item, written, picks, seen);
            }
            if (written && isSelfMadeList(written)) {
                return {
                    ...withAdded(
                        referenceHolding(item, seen),
                        [item.children ?? []],
                        seen,
                    ),
                    self: written,
                };
            }
            if (
                written &&
                written !== "group" &&
                !isHolder(written) &&
                allClasses[written]?.listEntryComponentType === undefined
            ) {
                return { types: new Set([written]) };
            }
            return withAdded(
                referenceHolding(item, seen),
                [item.children ?? []],
                seen,
            );
        }
        return asSelf(componentType, () => {
            if (isHolder(componentType)) {
                return holding(item, seen);
            }
            if (
                allClasses[componentType]?.listEntryComponentType !== undefined
            ) {
                return listHolding(item);
            }
            return componentHolding(componentType, item);
        });
    }

    /**
     * What the chooser `copy`, a `written` (`<select>`, …) written with
     * `copy` or `extend` and a count of its own (`picks`, `numToSelect`),
     * holds: as many picks as that count says, of what its source picks
     * from (LISTS-1.3, CHOICES-1.8). `<select copy="$s" numToSelect="1"/>`
     * picks one, whatever `s` picks, so a `<math>` is made from its pick
     * (#2745); one writing another count picks several.
     */
    function chooserCopyHolding(
        copy: SerializedComponent,
        written: string,
        picks: string,
        seen: Set<number>,
    ): Holding {
        const held = referenceHolding(copy, seen);
        if (held.skip) {
            return held;
        }
        const notOne: NotOne = { reason: "numToSelect", attribute: picks };
        if (
            !copyPicksOne(copy, collections.componentAt, componentInfoObjects)
        ) {
            return held.notOne ? held : { ...held, notOne, notOneTag: written };
        }
        if (held.notOne?.reason !== "numToSelect") {
            return held;
        }
        // what one pick of the source holds
        let source: SerializedComponent | undefined = copy;
        const visited = new Set<number>();
        while (source?.componentType === "_copy") {
            if (visited.has(source.componentIdx)) {
                return { types: new Set(), skip: true };
            }
            visited.add(source.componentIdx);
            const ref = refOf(source);
            source =
                ref &&
                ref.nodeIdx >= 0 &&
                (ref.unresolvedPath ?? []).length === 0
                    ? (referents.componentsByIdx.get(ref.nodeIdx) ??
                      referents.copiesByCreatedIdx.get(ref.nodeIdx))
                    : undefined;
        }
        if (source?.componentType !== written) {
            return { types: new Set(), unknown: "reference" };
        }
        if (written === "select") {
            return selectHolding(source, undefined, seen);
        }
        const { notOne: _, notOneTag: __, ...one } = held;
        return one;
    }

    /**
     * What a list held in a composite, or named there by a reference
     * (`<repeat for="1">$x</repeat>`), stands for: its entries (#2654 item
     * 5). A list the author writes whose entries the DoenetML decides
     * (`listEntryCountAtLoad`) is that many components of its entry type, as
     * `<math extend="$x"/>` of it is decided (`authoredListCountError`), so
     * a `<math>` made from an iteration holding a `<mathList>` of three is
     * `doenet-e0064` too. Any other list's entries can change without the
     * composite holding it making anything new, so it is not decided here.
     * `held` gives the number of entries it stands for from the number it
     * writes, `undefined` when that isn't decided here (a point's `xs`
     * with `y` written holds two, `itemsHeld`).
     */
    function listHolding(
        list: SerializedComponent,
        held: (written: number) => number | undefined = (written) => written,
    ): Holding {
        if (!isAuthoredListType(list.componentType, componentInfoObjects)) {
            return { types: new Set(), skip: true };
        }
        const entries = collections.countOf(list);
        const type = allClasses[list.componentType]?.listEntryComponentType;
        if (entries?.kind !== "written" || typeof type !== "string") {
            return { types: new Set(), skip: true };
        }
        const count = held(entries.count);
        if (count === undefined) {
            return { types: new Set(), skip: true };
        }
        if (count === 1) {
            return { types: new Set([type]) };
        }
        return {
            notOne: { reason: "count", count, part: "entries" },
            // as written: `list` for a `<list>`
            notOneTag: writtenComponentType(list),
            types: new Set([type]),
        };
    }

    /**
     * What `compute` finds a component of `componentType` holds, marked as
     * one component of its tag when that is a tag that makes its list of
     * values itself (`self`).
     */
    function asSelf(componentType: string, compute: () => Holding): Holding {
        const held = compute();
        return isSelfMadeList(componentType)
            ? { ...held, self: componentType }
            : held;
    }

    /**
     * The type the value `placeholder` of a `<repeat>` is read as when its
     * `for` doesn't give it (`referentType` is `undefined`, so no `type` is
     * written, which types every item, REPEATS-2.1, `repeatValueType`),
     * as `reading` says: a math, assumed (`assumeTyped`) where `type="math"`
     * would type it. `undefined` when not so read, or for a `for` in error
     * (`doenet-e0081`), reported already.
     */
    function valueTypeAsRead(placeholder: SerializedComponent | undefined) {
        if (
            placeholder?.componentType !== "_placeholder" ||
            !(reading.typedRepeats || reading.assumeTyped !== undefined)
        ) {
            return undefined;
        }
        const setup = referents.parentByIdx.get(placeholder.componentIdx);
        const repeat =
            setup?.componentType === "_repeatSetup"
                ? referents.parentByIdx.get(setup.componentIdx)
                : undefined;
        if (repeat?.componentType !== "repeat") {
            return undefined;
        }
        reader ??= collections.reader;
        if (reader.repeatForError(repeat) !== undefined) {
            return undefined;
        }
        if (reading.assumeTyped === repeat.componentIdx) {
            // as `type="math"` would type it, unless that would make an item
            // of its `for` of another type an error (`repeatForError`)
            const mathKey = kindOfComponentType(
                "math",
                componentInfoObjects,
            )?.type;
            const found = reader.forItemsOf(repeat);
            return (found?.items ?? []).every((item) => {
                const key = reader!.typeOf(item);
                return key === undefined || key === mathKey;
            })
                ? "math"
                : undefined;
        }
        // A written `type` is the referent's type already
        // (`repeatValueType` in `reorderedItemsAtLoad.ts`, one source).
        return undefined;
    }

    /** What a bare reference `$y` holds: y's tag, or what y holds. */
    function referenceHolding(
        copy: SerializedComponent,
        seen: Set<number>,
    ): Holding {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return { types: new Set(), skip: true };
        }
        const path = ref.unresolvedPath ?? [];
        if (path.length > 0) {
            if (path[0].name === "") {
                return indexedHolding(ref, seen);
            }
            // Names, the last of which may have one index (`$m2.l[1]`).
            const last = path[path.length - 1];
            const lastIndex = last.index ?? [];
            const named =
                lastIndex.length <= 1
                    ? descendantsNamed(ref.nodeIdx, [
                          ...path.slice(0, -1),
                          { ...last, index: [] },
                      ])
                    : [];
            if (named === null) {
                return { types: new Set(), skip: true };
            }
            if (named.length === 0) {
                return propertyHolding(copy);
            }
            return eitherOf(
                named.map((n) =>
                    lastIndex.length === 1
                        ? indexedHolding(
                              {
                                  nodeIdx: n.componentIdx,
                                  unresolvedPath: [
                                      { name: "", index: lastIndex },
                                  ],
                              },
                              seen,
                          )
                        : referenceHolding(
                              {
                                  ...copy,
                                  extending: {
                                      Ref: {
                                          nodeIdx: n.componentIdx,
                                          unresolvedPath: null,
                                          originalPath: [],
                                      },
                                  },
                              } as any,
                              seen,
                          ),
                ),
            );
        }
        const referent = referents.componentsByIdx.get(ref.nodeIdx);
        const referentType =
            referents.referentType(ref.nodeIdx) ?? valueTypeAsRead(referent);
        if (referentType === undefined) {
            return { types: new Set(), unknown: "reference" };
        }
        if (referentType === "_error") {
            return { types: new Set(), skip: true };
        }
        const node =
            referent ?? referents.copiesByCreatedIdx.get(ref.nodeIdx) ?? null;
        return asSelf(referentType, () => {
            if (
                node &&
                (node.componentType === "_copy" || isHolder(referentType))
            ) {
                return cachedHolding(heldByIdx, node, seen, (seenBelow) =>
                    node.componentType === "_copy"
                        ? itemHolding(node, seenBelow)
                        : holding(node, seenBelow),
                );
            }
            if (
                allClasses[referentType]?.listEntryComponentType !== undefined
            ) {
                // a list, as a list written there (`itemHolding`)
                return node
                    ? listHolding(node)
                    : { types: new Set(), skip: true };
            }
            return componentHolding(referentType, node ?? undefined);
        });
    }

    /**
     * The components a reference can name by names left for run time
     * (`$s.go`, of a `<group name="go">` in an option of a `<select>`):
     * each a descendant, written in the DoenetML, of one before it, or of
     * what it copies (`$m2.go` of `<module name="m2" extend="$m"/>`). Each
     * written with the name is one it can name, as one in each option of a
     * `<select>` is. None when a part is not such a name (a property, an
     * index). `null` when what can be so named is not known from the
     * DoenetML (`findNamed`).
     */
    function descendantsNamed(
        nodeIdx: number,
        path: any[],
    ): SerializedComponent[] | null {
        const start =
            referents.componentsByIdx.get(nodeIdx) ??
            referents.copiesByCreatedIdx.get(nodeIdx);
        return start ? descendantsNamedIn(start, path) : [];
    }

    /** `descendantsNamed`, of the component `start`. */
    function descendantsNamedIn(
        start: SerializedComponent,
        path: any[],
    ): SerializedComponent[] | null {
        let nodes: SerializedComponent[] = [start];
        for (const part of path) {
            if (part.name === "" || (part.index ?? []).length > 0) {
                return [];
            }
            const next: SerializedComponent[] = [];
            for (const node of nodes) {
                const key = `${node.componentIdx}:${part.name}`;
                if (!namedBelowByKey.has(key)) {
                    namedBelowByKey.set(key, namedIn(node, part.name));
                }
                const named = namedBelowByKey.get(key)!;
                if (named === null) {
                    return null;
                }
                next.push(...named);
            }
            nodes = next;
        }
        return nodes;
    }

    /**
     * The components named `name` written in `node`, or, when there are
     * none and `node` is a copy, in what it copies.
     */
    function namedIn(node: SerializedComponent, name: string) {
        const visited = new Set<number>();
        let current: SerializedComponent | undefined = node;
        while (current && !visited.has(current.componentIdx)) {
            visited.add(current.componentIdx);
            const search = { visited: new Set<number>(), incomplete: false };
            const found = findNamed(current.children ?? [], name, [], search);
            if (search.incomplete) {
                return null;
            }
            if (found.length > 0 || current.componentType !== "_copy") {
                return found;
            }
            const ref = refOf(current);
            if (
                !ref ||
                ref.nodeIdx < 0 ||
                (ref.unresolvedPath && ref.unresolvedPath.length > 0)
            ) {
                return [];
            }
            current =
                referents.componentsByIdx.get(ref.nodeIdx) ??
                referents.copiesByCreatedIdx.get(ref.nodeIdx);
        }
        return [];
    }

    /**
     * The components named `name` among `components` and theirs, and those
     * of what a copy among them copies (`<option copy="$o"/>`), not looking
     * in one so named. `search.incomplete` when a copy among them copies
     * what is not known from the DoenetML (`$m.g`), which could hold one so
     * named; `search.visited` is each component a copy was followed to.
     */
    function findNamed(
        components: (SerializedComponent | string)[],
        name: string,
        found: SerializedComponent[],
        search: { visited: Set<number>; incomplete: boolean },
    ): SerializedComponent[] {
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            // A tag written with `extend` or `copy` has its name moved to
            // `_createComponentName` (`convertToCopy.ts`).
            const attributes = component.attributes ?? {};
            if (
                literalText(attributes.name) === name ||
                literalText(attributes._createComponentName) === name
            ) {
                found.push(component);
                continue;
            }
            findNamed(component.children ?? [], name, found, search);
            if (component.componentType === "_copy") {
                findInCopied(component, name, found, search);
            }
        }
        return found;
    }

    /**
     * The components named `name` in what `copy` copies, through copies of
     * it, added to `found` (see `findNamed`).
     */
    function findInCopied(
        copy: SerializedComponent,
        name: string,
        found: SerializedComponent[],
        search: { visited: Set<number>; incomplete: boolean },
    ) {
        let current = copy;
        while (current.componentType === "_copy") {
            const ref = refOf(current);
            if (!ref || ref.nodeIdx < 0) {
                return;
            }
            const first = ref.unresolvedPath?.[0];
            if (first) {
                // A property (`$P.x`) holds no named component; anything
                // else left for run time could.
                if (
                    typeof first.name !== "string" ||
                    first.name === "" ||
                    allNames.has(first.name)
                ) {
                    search.incomplete = true;
                }
                return;
            }
            const next =
                referents.componentsByIdx.get(ref.nodeIdx) ??
                referents.copiesByCreatedIdx.get(ref.nodeIdx);
            if (!next || search.visited.has(next.componentIdx)) {
                return;
            }
            search.visited.add(next.componentIdx);
            findNamed(next.children ?? [], name, found, search);
            current = next;
        }
    }

    /**
     * What a reference with one index and nothing after it (`$l[$i]`,
     * `$r[1]`) holds: an entry of a list, of the type of its entries, or
     * an instance of a selector or a repeat (`instanceHolding`). An index
     * that names nothing now makes nothing, which is not decided here.
     */
    function indexedHolding(
        ref: { nodeIdx: number; unresolvedPath: any[] | null },
        seen: Set<number>,
    ): Holding {
        const path = ref.unresolvedPath ?? [];
        const unknown: Holding = { types: new Set(), unknown: "reference" };
        if (path.length !== 1 || (path[0].index ?? []).length !== 1) {
            return unknown;
        }
        const node =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        const type = referents.referentType(ref.nodeIdx);
        if (!node || type === undefined) {
            return unknown;
        }
        if (node.componentType !== "_copy" && !isHolder(type)) {
            const entry = entryType(node);
            return entry ? { types: new Set([entry]) } : unknown;
        }
        // An index after a reference to a copy (`$a1[2]` of `<group
        // extend="$a"/>`) selects among what the copy holds, not the
        // instances of what it copies.
        const hitsBefore = seenHits;
        const holder =
            node.componentType === "_copy"
                ? undefined
                : namedHolder(ref.nodeIdx, seen);
        if (seenHits !== hitsBefore) {
            // what it holds holds itself (`doenet-e0005`)
            return { types: new Set(), skip: true };
        }
        const held = holder && instanceHolding(holder, seen);
        if (held) {
            return held;
        }
        if (holder && !isComposite(holder.componentType)) {
            // a list the document makes, such as a `<sequence>`
            const entry = entryType(holder);
            return entry ? { types: new Set([entry]) } : unknown;
        }
        return unknown;
    }

    /**
     * The cases of a `<conditionalContent>` (`kind` `case`) or the options
     * of a `<select>` (`option`) `x`, each as the part written (`part`),
     * and, for a case, whether it is an `<else>`. A part written with
     * `copy` (`<else copy="$e"/>`, `<option copy="$o"/>`) is the part it
     * copies. `undefined` when what one is is not read here: one written
     * with `extend`, which is an error (`doenet-e0061`), one with
     * attributes or children of its own, or one copying what is not such a
     * part.
     */
    function partsOf(x: SerializedComponent, kind: "case" | "option") {
        const kinds = kind === "case" ? ["case", "else"] : ["option"];
        const parts: { part: SerializedComponent; isElse: boolean }[] = [];
        for (const child of x.children ?? []) {
            if (typeof child !== "object") {
                continue;
            }
            if (kinds.includes(child.componentType)) {
                parts.push({
                    part: child,
                    isElse:
                        child.componentType === "else" ||
                        attributeOf(child, "condition") === undefined,
                });
                continue;
            }
            if (child.componentType !== "_copy") {
                continue;
            }
            const written = canonicalType(
                literalText(child.attributes._createComponentOfType),
            );
            if (written === undefined || !kinds.includes(written)) {
                continue;
            }
            const source = copiedPart(child, kinds);
            if (!source) {
                return undefined;
            }
            // Sugar makes an `<else>`, one written with `copy` too, a
            // `<case>` with no `condition`, and a part written with `copy`
            // has no attributes of its own (`copiedPart`): it is an else
            // when what it copies is (`<else copy="$e"/>`).
            parts.push({
                part: source,
                isElse:
                    source.componentType === "else" ||
                    attributeOf(source, "condition") === undefined,
            });
        }
        return parts;
    }

    /**
     * The part of one of `kinds` the part `copy` written with `copy` is a
     * copy of, through copies of it, or `undefined` when that is not read
     * here (see `partsOf`).
     */
    function copiedPart(copy: SerializedComponent, kinds: string[]) {
        const visited = new Set<number>();
        let current = copy;
        while (current.componentType === "_copy") {
            if (visited.has(current.componentIdx)) {
                return undefined;
            }
            visited.add(current.componentIdx);
            trail.push(current.componentIdx);
            const extending: any = current.extending;
            const ref =
                extending?.CopyAttribute ?? extending?.CopyWithStateAttribute;
            const ownAttributes = Object.keys(current.attributes ?? {}).filter(
                (name) => !name.startsWith("_"),
            );
            // through the `<group>` sugar wraps a case's children in
            const ownChildren = withoutSugarGroup(
                current.children ?? [],
            ).filter(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
            if (
                !ref ||
                ref.nodeIdx < 0 ||
                (ref.unresolvedPath && ref.unresolvedPath.length > 0) ||
                ownAttributes.length > 0 ||
                ownChildren.length > 0
            ) {
                return undefined;
            }
            const next =
                referents.componentsByIdx.get(ref.nodeIdx) ??
                referents.copiesByCreatedIdx.get(ref.nodeIdx);
            if (!next) {
                return undefined;
            }
            current = next;
        }
        return kinds.includes(current.componentType) ? current : undefined;
    }

    /**
     * What a `<select>` `x` holds, picking one option, with `notOne` when
     * it picks other than one.
     */
    function selectHolding(
        x: SerializedComponent,
        notOne: NotOne | undefined,
        seen: Set<number>,
    ): Holding {
        const options = partsOf(x, "option");
        if (!options) {
            return { types: new Set(), skip: true };
        }
        return combineParts(
            options.map(({ part }) =>
                partHolding(part, part.children, "option", seen),
            ),
            notOne,
            "select",
            "option",
        );
    }

    /**
     * What the case or option `part`, whose children are `children`, holds,
     * for `selectHolding` and `holding`. `skip` when it is being found
     * already: a part written with `copy` that copies one it is in
     * (`<option copy="$k"/>` in an option `k`), whose cycle is reported
     * when the document runs (`doenet-e0005`).
     */
    function partHolding(
        part: SerializedComponent,
        children: (SerializedComponent | string)[] | undefined,
        kind: Part,
        seen: Set<number>,
    ): Holding {
        trail.push(part.componentIdx);
        if (seen.has(part.componentIdx)) {
            seenHits++;
            return { types: new Set(), skip: true };
        }
        return childrenHolding(
            children ?? [],
            kind,
            new Set(seen).add(part.componentIdx),
        );
    }

    /**
     * The written `<sort>` or `<shuffle>` the copy `x` extends with no path
     * (`<sort extend="$s"/>`), when `x` adds no children of its own: `x`
     * holds what it holds.
     */
    function extendedWritten(x: SerializedComponent) {
        const ref = refOf(x);
        if (
            x.componentType !== "_copy" ||
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath && ref.unresolvedPath.length > 0) ||
            (x.children ?? []).some(
                (child) => typeof child !== "string" || child.trim() !== "",
            )
        ) {
            return undefined;
        }
        const referent = referents.componentsByIdx.get(ref.nodeIdx);
        return referent &&
            REORDERING.has(referent.componentType) &&
            declaredType(x) === referent.componentType
            ? referent
            : undefined;
    }

    /** What the composite, or the list the document makes, `x` holds. */
    function holding(x: SerializedComponent, seen: Set<number>): Holding {
        const componentType = x.componentType;
        const children = x.children ?? [];

        // `<sort extend="$s"/>` holds what the `<sort>` it extends holds,
        // when it adds no children of its own
        const extended = extendedWritten(x);
        if (extended && !seen.has(extended.componentIdx)) {
            return holding(extended, new Set(seen).add(x.componentIdx));
        }

        if (componentType === "conditionalContent") {
            const cases = partsOf(x, "case");
            if (!cases) {
                return { types: new Set(), skip: true };
            }
            const hasElse = cases.some(({ isElse }) => isElse);
            return combineParts(
                cases.map(({ part }) =>
                    partHolding(
                        part,
                        withoutSugarGroup(part.children),
                        "case",
                        seen,
                    ),
                ),
                // With no `<else>`, it holds nothing while no case is true,
                // and a tag made from it is then missing (REFERENCES-1.1).
                undefined,
                componentType,
                "case",
                !hasElse,
            );
        }

        const picks = pickAttribute(componentType);
        if (picks !== undefined) {
            // one written to pick one is a one-shown-thing, by the one
            // definition (CHOICES-1.8, `isOnePickChooserWritten`): a
            // `numToSelect` written as anything but a literal `1` (`01`,
            // `$n`) is a collection (LISTS-1.3)
            const notOne: NotOne | undefined = isOnePickChooserWritten(
                x,
                componentInfoObjects,
            )
                ? undefined
                : { reason: "numToSelect", attribute: picks };
            if (componentType === "select") {
                return selectHolding(x, notOne, seen);
            }
            const type = entryType(x);
            return {
                types: new Set(type ? [type] : []),
                ...(type === undefined && { unknown: "reference" }),
                ...(notOne && { notOne, notOneTag: componentType }),
            };
        }

        if (componentType === "substitute") {
            // one math or text, as its `type` says
            const type = literalText(attributeOf(x, "type"));
            if (type === undefined && attributeOf(x, "type") !== undefined) {
                return { types: new Set(), unknown: "reference" };
            }
            return {
                types: new Set([
                    type?.toLowerCase() === "text" ? "text" : "math",
                ]),
            };
        }

        if (
            (componentType === "sort" || componentType === "shuffle") &&
            x.extending === undefined
        ) {
            // A `<sort>` or `<shuffle>` whose items are not of one type is
            // its own error (`doenet-e0076`, `checkReorderedItemsAtLoad`),
            // which a tag made from it shows: nothing more is reported of
            // it there (DIAGNOSTICS-2.4).
            reader ??= collections.reader;
            if (reader.reorderError(x) !== undefined) {
                return { types: new Set(), skip: true };
            }
        }

        if (HOLD_CHILDREN.has(componentType)) {
            const held = childrenHolding(children, "other", seen);
            return {
                ...asPartOf(held, componentType, "other"),
                ...(isGroupOfSeveral(held) && { groupItem: true }),
            };
        }

        // Any other composite, or a list the document makes, can hold any
        // number of components. Their type, where the DoenetML gives it:
        const types = new Set<string>();
        let unknown: Holding["unknown"];
        if (
            componentType === "repeat" ||
            componentType === "repeatForSequence"
        ) {
            const template = childrenHolding(children, "other", seen);
            if (template.skip) {
                return template;
            }
            template.types.forEach((type) => types.add(type));
            unknown = template.unknown;
        } else if (componentType === "collect") {
            const collected = canonicalType(
                literalText(attributeOf(x, "componentType")),
            );
            if (collected) {
                types.add(collected);
            } else {
                unknown = "reference";
            }
        } else {
            const type = entryType(x);
            if (type) {
                types.add(type);
            } else {
                unknown = "reference";
            }
        }
        return {
            notOne: { reason: "anyNumber" },
            notOneTag: componentType,
            types,
            unknown,
        };
    }

    /**
     * `held`, what one `part` of the composite `tag` holds, with a count of
     * what that part holds itself named as `tag`'s `part`. A count passed
     * up from a `<group>` written in it (`part` `other`) is one too. A count
     * of a part of a composite further in (a case of a `<conditionalContent>`
     * in a `<group>`) keeps naming that composite.
     */
    function asPartOf(held: Holding, tag: string, part: Part): Holding {
        if (held.notOne?.reason !== "count") {
            return held;
        }
        if (held.notOne.part === "other") {
            return {
                ...held,
                notOne: { ...held.notOne, part },
                notOneTag: tag,
            };
        }
        return held.notOneTag === undefined
            ? { ...held, notOneTag: tag }
            : held;
    }

    /**
     * What a composite `tag` holding one of `parts` at a time (each a
     * `partKind`, a case or an option) holds: one component when each part
     * holds one, and `notOne` is not given.
     */
    function combineParts(
        parts: Holding[],
        notOne: NotOne | undefined,
        tag: string,
        partKind: "case" | "option",
        mayShowNone = false,
    ): Holding {
        const types = new Set<string>();
        let unknown: Holding["unknown"];
        let partNotOne: Holding | undefined;
        for (const part of parts) {
            if (part.skip) {
                return { types, skip: true };
            }
            part.types.forEach((type) => types.add(type));
            unknown ??= part.unknown;
            partNotOne = preferredNotOne(partNotOne, part);
        }
        if (notOne) {
            return { notOne, notOneTag: tag, types, unknown };
        }
        // Each part one component of the same tag that makes its list of
        // values itself (a `<sequence>` in each case), so the composite is
        // one of that tag, or nothing (`self`).
        const self =
            parts.length > 0 &&
            parts.every((part) => part.self === parts[0].self)
                ? parts[0].self
                : undefined;
        if (
            partNotOne &&
            holdsNothing(partNotOne) &&
            parts.some((part) => !part.notOne)
        ) {
            // Some hold one component and the others nothing: it holds
            // one, or none (`fewer`), which a tag made from it is missing
            // while it does (REFERENCES-1.1), and which counts as at most one beside
            // others (`childrenHolding`).
            return {
                types,
                unknown,
                fewer: true,
                ...(self !== undefined && { self }),
            };
        }
        if (partNotOne) {
            // A list's entries are what the composite holds only when each
            // part holds that list's entries; otherwise it is what one part
            // holds (a case holding a `<mathList>` of 3 beside one holding a
            // `<math>`).
            const entries = partNotOne.notOne;
            const named =
                entries?.reason === "count" &&
                entries.part === "entries" &&
                !parts.every(
                    (part) =>
                        part.notOneTag === partNotOne.notOneTag &&
                        part.notOne?.reason === "count" &&
                        part.notOne.part === "entries" &&
                        part.notOne.count === entries.count,
                )
                    ? asPartOf(
                          {
                              ...partNotOne,
                              notOne: { ...entries, part: "other" },
                          },
                          tag,
                          partKind,
                      )
                    : asPartOf(partNotOne, tag, partKind);
            return {
                notOne: named.notOne,
                notOneTag: named.notOneTag,
                types,
                unknown,
                // the count is of one case or option, which holds it when
                // shown, whether or not one is
                ...(partNotOne.fewer && { fewer: true }),
                ...(self !== undefined && { self }),
            };
        }
        if (parts.length === 0) {
            return {
                notOne: { reason: "count", count: 0, part: "other" },
                notOneTag: tag,
                types,
            };
        }
        return { types, unknown, ...(mayShowNone && { fewer: true }) };
    }

    /**
     * What `held`, what a composite a copy is of holds, holds with the
     * children written on the copy and each copy between (`added`, as
     * `<group name="h" extend="$g"><math>2</math></group>` adds a math to
     * what `g` holds), which it holds after what it copies.
     */
    function withAdded(
        held: Holding,
        added: (SerializedComponent | string)[][],
        seen: Set<number>,
    ): Holding {
        const children = added
            .flat()
            .filter(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
        if (held.skip || children.length === 0) {
            return held;
        }
        const extra = childrenHolding(children, "other", seen);
        if (extra.skip) {
            return extra;
        }
        const types = new Set([...held.types, ...extra.types]);
        const unknown = held.unknown ?? extra.unknown;
        const heldCount = countOf(held);
        const extraCount = countOf(extra);
        if (heldCount === undefined || extraCount === undefined) {
            // one of them does not always hold one number of components,
            // whatever the other holds
            const notOneOf = heldCount === undefined ? held : extra;
            return {
                notOne: notOneOf.notOne,
                notOneTag: notOneOf.notOneTag,
                types,
                unknown,
                ...(notOneOf.fewer && { fewer: true }),
            };
        }
        const total = heldCount + extraCount;
        const fewer = Boolean(held.fewer || extra.fewer);
        if (total === 1) {
            return { types, unknown, ...(fewer && { fewer: true }) };
        }
        return {
            ...(fewer && { fewer: true }),
            notOne: { reason: "count", count: total, part: "other" },
            // a list's entries and what is added are not the list's
            notOneTag:
                held.notOne?.reason === "count" &&
                held.notOne.part !== "entries"
                    ? held.notOneTag
                    : undefined,
            types,
            unknown,
        };
    }

    /** What one instance of `x` an index selects holds, if that is known. */
    function instanceHolding(
        x: SerializedComponent,
        seen: Set<number>,
    ): Holding | undefined {
        if (x.componentType === "select" && !x.doenetAttributes?.onePick) {
            // A pick of a select that picks one is not an instance an index
            // selects: an index after it reaches into the pick (CHOICES-1.8).
            return cachedHolding(instanceByIdx, x, seen, (seenBelow) =>
                selectHolding(x, undefined, seenBelow),
            );
        }
        if (x.componentType === "collect") {
            // One component collected, of the type written as its
            // `componentType`. A composite or a list collected is not
            // decided here, nor is a collect whose type is not written.
            const collected = canonicalType(
                literalText(attributeOf(x, "componentType")),
            );
            if (collected === undefined) {
                return undefined;
            }
            if (
                collected === "group" ||
                isHolder(collected) ||
                allClasses[collected]?.listEntryComponentType !== undefined
            ) {
                return { types: new Set(), skip: true };
            }
            return { types: new Set([collected]) };
        }
        if (
            x.componentType === "repeat" ||
            x.componentType === "repeatForSequence"
        ) {
            // An instance holding an instance of itself (`$r[1]` in the
            // repeat `r`) is `skip`, as what holds itself is.
            return cachedHolding(instanceByIdx, x, seen, (seenBelow) =>
                asPartOf(
                    childrenHolding(x.children, "other", seenBelow),
                    x.componentType,
                    "iteration",
                ),
            );
        }
        return undefined;
    }

    /** Whether `writtenType` may be made from a component of `sourceType`. */
    function becomes(sourceType: string, writtenType: string) {
        if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: sourceType,
                baseComponentType: writtenType,
            })
        ) {
            return { allowed: true } as const;
        }
        if (!allClasses[sourceType]) {
            return { allowed: true } as const;
        }
        return typeChangeRule({
            writtenType,
            sourceType,
            componentInfoObjects,
        });
    }

    /**
     * Whether `componentType` is an input, which a reader edits (built on
     * `_input`, or a `<slider>` and the like, which stand for their value).
     */
    function isInput(componentType: string) {
        return (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: componentType,
                baseComponentType: "_input",
            }) ||
            [
                "slider",
                "codeEditor",
                "subsetOfRealsInput",
                "orbitalDiagramInput",
            ].some((base) =>
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: componentType,
                    baseComponentType: base,
                }),
            )
        );
    }

    /**
     * Whether a tag `writtenType` made from a `sourceType` reads the
     * source's value (`variableForImplicitProp`, the `implicitProp` of
     * `Copy.js`), as `<math extend="$ans"/>` of an `<answer>` reads its
     * submitted response, whose type is decided when the document runs:
     * when that variable makes `writtenType`, or no type of its own.
     */
    function readsImplicitProp(sourceType: string, writtenType: string) {
        const variable = (allClasses[sourceType] as any)
            ?.variableForImplicitProp;
        if (!variable) {
            return false;
        }
        const made = (componentInfoObjects as any).publicStateVariableInfo?.[
            sourceType
        ]?.stateVariableDescriptions?.[variable]?.createComponentOfType;
        return made === undefined || made === writtenType;
    }

    /**
     * Whether the component `componentIdx` is written in `node`, other than
     * in a `<setup>`, which is not part of what `node` shows: a tag there
     * made from `node` is made from what `node` holds, not from itself.
     */
    function contains(node: SerializedComponent, componentIdx: number) {
        const stack: (SerializedComponent | string)[] = [
            ...(node.children ?? []),
        ];
        while (stack.length > 0) {
            const child = stack.pop()!;
            if (typeof child !== "object" || child.componentType === "setup") {
                continue;
            }
            if (child.componentIdx === componentIdx) {
                return true;
            }
            stack.push(...(child.children ?? []));
        }
        return false;
    }

    /**
     * The error for a scalar tag `writtenType` made from a component that is
     * not a composite, whose type, the one in `held`, is written in the
     * DoenetML, or `undefined` when the tag can be made from it (its value,
     * as a tuple for a `<point>`, is checked when the document runs) or the
     * type is not known. It is decided when the document loads, though the
     * component may be made only later, as a name in a case that is not true
     * yet (`$m`, `$cc.m`) or in an iteration not made yet (`$r[1].m`): an
     * error is never shown first after an interaction, which would show it
     * to a student, but where the author sees it.
     */
    function fixedTypeError(
        held: Holding,
        writtenType: string,
    ): TypeChangeAtLoadError | undefined {
        if (isSelf(held, writtenType)) {
            // one component of the tag's own type (`self`)
            return undefined;
        }
        if (held.skip || held.unknown) {
            return undefined;
        }
        const types = typesAs(held.types, writtenType);
        if (types.length !== 1) {
            return undefined;
        }
        const sourceType = types[0];
        if (
            sourceType === writtenType ||
            sourceType === "_error" ||
            // what is missing (`Missing.js`), of which a tag is missing too
            sourceType === "_missing" ||
            // a part of a choosing tag, which can't be extended at all
            // (`doenet-e0061`, `extendChangesContentErrors` in `Copy.js`)
            ["case", "else", "option"].includes(sourceType) ||
            ["case", "else", "option"].includes(writtenType)
        ) {
            return undefined;
        }
        if (
            readsImplicitProp(sourceType, writtenType) &&
            isInput(writtenType) &&
            !isInput(sourceType)
        ) {
            // An input made from an `<answer>`, an `<award>` or a
            // `<choice>`, which reads as its value only where a value is
            // read (REFERENCES-1.3): an input is none of them, so it can't be made
            // from one (REFERENCES-2.2), whatever the value's type.
            const rule = becomes(sourceType, writtenType);
            if (!rule.allowed) {
                return {
                    code: "doenet-e0065",
                    args: unrelatedArgs(rule, sourceType, writtenType),
                };
            }
        }
        if (readsImplicitProp(sourceType, writtenType)) {
            // A tag made from the value of an input whose value's type the
            // DoenetML decides (`<point extend="$ci"/>` of a `<choiceInput>`
            // of texts) is made from that value, as a tag made from a
            // component of its type. One whose value's type isn't decided
            // is left to run time: of a `<choiceInput>`, made from its
            // value (REFERENCES-2.2); of an `<answer>`, already `doenet-e0091` (TYPES-2.3).
            const valueType = held.valueTypes?.[sourceType];
            if (!valueType || valueType === writtenType) {
                return undefined;
            }
            const rule = becomes(valueType, writtenType);
            return rule.allowed ||
                !["mix", "standsInAs", "unrelated"].includes(rule.kind!)
                ? undefined
                : {
                      code: "doenet-e0065",
                      args: unrelatedArgs(rule, valueType, writtenType),
                  };
        }
        const rule = becomes(sourceType, writtenType);
        if (rule.allowed) {
            return undefined;
        }
        if (rule.kind === "inputFromValue") {
            return {
                code: "doenet-e0062",
                args: {
                    sourceType,
                    hasPrefill:
                        "prefill" in
                        (allClasses[writtenType]?.createAttributesObject?.() ??
                            {})
                            ? "true"
                            : "false",
                    mix: rule.mix ?? "none",
                    fittingInput: rule.fittingInput ?? "none",
                },
            };
        }
        if (rule.kind === "container") {
            return { code: "doenet-e0063", args: { sourceType } };
        }
        // a boolean as a number, a number or a text as a boolean (VALUES-1.4), with the way to ask; a component as what
        // it doesn't stand in as (REFERENCES-2.2), with the property to write
        return {
            code: "doenet-e0065",
            args: unrelatedArgs(rule, sourceType, writtenType),
        };
    }

    /** The arguments of `doenet-e0065` for `rule` (`typeChange.js`). */
    function unrelatedArgs(rule: any, sourceType: string, writtenType: string) {
        return unrelatedTypeChangeArgs({
            rule,
            sourceType,
            writtenType,
            componentInfoObjects,
        }) as Record<string, string | number>;
    }

    /**
     * The types in `types`, with each that already is a `writtenType`
     * (`<integer>` for a `<number>`) counted as one: a `writtenType` is
     * made from any of them without a type change, so they are one type
     * for it.
     */
    function typesAs(types: Set<string>, writtenType: string | undefined) {
        const result = new Set<string>();
        for (const type of types) {
            result.add(
                writtenType !== undefined &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: type,
                        baseComponentType: writtenType,
                    })
                    ? writtenType
                    : type,
            );
        }
        // Integer, number and math are one type, the widest present (LISTS-2.5): what may be a `<number>` or a `<math>` (a name a
        // case declares as one and another as the other, #2781 decision 2)
        // is read as a math.
        if (
            result.size > 1 &&
            new Set([...result].map(valueTypeKey)).size === 1
        ) {
            return [widestValueType([...result])];
        }
        return [...result];
    }

    /**
     * Whether a `writtenType` can be made from one component of `type`
     * (`fixedTypeError`), as an index into a collection of them would give.
     */
    function typeFits(type: string, writtenType: string) {
        return (
            fixedTypeError({ types: new Set([type]) }, writtenType) ===
            undefined
        );
    }

    /** The error for a scalar tag `writtenType` made from `held`, if any. */
    function scalarError(
        held: Holding,
        writtenType: string,
        sourceTag: string,
        direct: boolean,
    ): TypeChangeAtLoadError | undefined {
        // What holds nothing gives a missing tag while it does (REFERENCES-1.1): a case
        // or option holding nothing, as a `<conditionalContent>` with no
        // case true. Only what can hold several is an error.
        const notOne =
            held.notOne?.reason === "count" && held.notOne.count === 0
                ? undefined
                : held.notOne;
        if (notOne) {
            const tag = held.notOneTag ?? sourceTag;
            return {
                code: "doenet-e0064",
                args: {
                    reason: notOne.reason,
                    sourceType: tag,
                    ...(notOne.reason === "count" && {
                        count: notOne.count,
                        holdsNothing: "false",
                        part: notOne.part,
                        // the most it may hold (`fewer`)
                        mayHoldFewer: held.fewer ? "true" : "false",
                    }),
                    ...(notOne.reason === "numToSelect" && {
                        attribute: notOne.attribute,
                    }),
                    // `$x[1]` names one component only of the composite named
                    // (`$s[1]`); of a list held alone (`entries`), the
                    // list's first entry when `$x` is a group (`$g[1]`), an
                    // item (`$r[1][1]`), or a `<conditionalContent>` or a
                    // `<select>` holding it in a case or its one pick, which
                    // an index reaches into (`$cc[1]`, CHOICES-1.8); and of a
                    // `<list>`, `<sort>` or `<shuffle>` of components
                    // (`<atom>`s), whose index picks an item as a list of
                    // values' does (LISTS-1.3), unless an item is a `<group>`
                    // of several, which the index picks whole (LISTS-2.4), or
                    // an item may not be what a `writtenType` is made from
                    // (a `<text>` from a `<p>`), so `$l[1]` may be an error
                    // too: each type held is checked, as which comes first
                    // is not known here (a `<shuffle>` of a `<p>` and a
                    // `<div>`)
                    // what it holds can't be made into `writtenType` at
                    // all (a `<text>` from a `<collect>` of `<p>`s), so no
                    // index or name is suggested: `$c[1]` would be an error
                    // too (DIAGNOSTICS-2.3)
                    ...(held.types.size > 0 &&
                        !held.unknown &&
                        !held.groupItem &&
                        [...held.types].every(
                            (type) => !typeFits(type, writtenType),
                        ) && { itemsFit: "false" }),
                    indexSelectsOne:
                        (direct &&
                            tag === sourceTag &&
                            (notOne.reason === "numToSelect" ||
                                (notOne.reason === "anyNumber" &&
                                    HOLD_ANY_NUMBER.has(tag)) ||
                                (notOne.reason === "count" &&
                                    INDEX_PICKS_ITEM.has(tag) &&
                                    !held.groupItem &&
                                    [...held.types].every(
                                        (type) =>
                                            fixedTypeError(
                                                {
                                                    ...held,
                                                    types: new Set([type]),
                                                    notOne: undefined,
                                                },
                                                writtenType,
                                            ) === undefined,
                                    )))) ||
                        (notOne.reason === "count" &&
                            notOne.part === "entries" &&
                            (!direct ||
                                sourceTag === "group" ||
                                sourceTag === "conditionalContent" ||
                                sourceTag === "select"))
                            ? "true"
                            : "false",
                },
            };
        }
        // What the types that are known prove is reported, whatever an
        // unknown one would be.
        const types = typesAs(held.types, writtenType);
        for (const sourceType of types) {
            const rule = becomes(sourceType, writtenType);
            if (!rule.allowed) {
                return {
                    code: "doenet-e0065",
                    args: unrelatedArgs(rule, sourceType, writtenType),
                };
            }
        }
        if (types.length > 1) {
            return {
                code: "doenet-e0066",
                args: {
                    isList: "false",
                    types: types.map((type) => `\`<${type}>\``).join(", "),
                },
            };
        }
        if (held.unknown) {
            return {
                code: "doenet-e0067",
                args: { what: held.unknown },
            };
        }
        return undefined;
    }

    /**
     * The error for a list tag whose entries are `entryType` made from
     * `held`, if any.
     */
    function listError(
        held: Holding,
        entryType: string | undefined,
    ): TypeChangeAtLoadError | undefined {
        // Types that are known and differ are an error, whatever an
        // unknown one would be; an unknown one alone is not decided.
        const types = typesAs(held.types, entryType);
        // integer, number and math are one type for a list's entries
        // (LISTS-2.5, LISTS-2.8)
        if (new Set(types.map(valueTypeKey)).size > 1) {
            return {
                code: "doenet-e0066",
                args: {
                    isList: "true",
                    types: types.map((type) => `\`<${type}>\``).join(", "),
                },
            };
        }
        return undefined;
    }

    /**
     * The composite (or list the document makes) a reference names, with
     * no path left, looking through references to it (`<group name="h"
     * extend="$g"/>`), or `undefined` when it names something else.
     */
    function namedHolder(
        nodeIdx: number,
        seen: Set<number>,
        added: (SerializedComponent | string)[][] = [],
    ) {
        let idx = nodeIdx;
        const visited = new Set(seen);
        for (;;) {
            trail.push(idx);
            if (visited.has(idx)) {
                seenHits++;
                return undefined;
            }
            visited.add(idx);
            const type = referents.referentType(idx);
            const node =
                referents.componentsByIdx.get(idx) ??
                referents.copiesByCreatedIdx.get(idx);
            if (!node || type === undefined) {
                return undefined;
            }
            if (node.componentType === "_copy") {
                if (type !== "group" && !isHolder(type)) {
                    return undefined;
                }
                const picks = pickAttribute(type);
                if (
                    picks !== undefined &&
                    attributeOf(node, picks) !== undefined
                ) {
                    // a chooser copy with a count of its own picks that
                    // many, not as many as what it copies
                    // (`chooserCopyHolding`)
                    return undefined;
                }
                const ref = refOf(node);
                if (
                    !ref ||
                    ref.nodeIdx < 0 ||
                    (ref.unresolvedPath && ref.unresolvedPath.length > 0)
                ) {
                    return undefined;
                }
                added.push(node.children ?? []);
                idx = ref.nodeIdx;
                continue;
            }
            // A `<setup>` shows nothing, so what it holds is not decided.
            return isHolder(type) && type !== "setup" ? node : undefined;
        }
    }

    /**
     * What an index (`index`, as written) selects of the composite
     * `nodeIdx` names, a selector or a repeat, with nothing after it: an
     * error (`bounds`) when it is a literal past the picks a selector's
     * written `numToSelect` makes, else what one instance holds (`held`) of
     * the composite `tag`. `undefined` when that is not decided here.
     */
    function indexedInstance(
        nodeIdx: number,
        index: any,
        seen: Set<number>,
    ):
        | { bounds: TypeChangeAtLoadError }
        | { held: Holding; tag: string }
        | undefined {
        const indexed =
            referents.componentsByIdx.get(nodeIdx) ??
            referents.copiesByCreatedIdx.get(nodeIdx);
        if (!indexed || indexed.componentType === "_copy") {
            // An index after a reference to a copy selects among what the
            // copy holds (`indexedHolding`).
            return undefined;
        }
        const holder = namedHolder(nodeIdx, seen);
        if (
            !holder ||
            // Not collections: an index after one reaches into what it
            // shows (CHOICES-1.8, `checkIndexIntoBranches`)
            holder.componentType === "conditionalContent" ||
            holder.doenetAttributes?.onePick
        ) {
            return undefined;
        }
        const indexText = (index.value ?? []).every(
            (v: unknown) => typeof v === "string",
        )
            ? index.value.join("").trim()
            : undefined;
        if (
            indexText !== undefined &&
            /^\d+$/.test(indexText) &&
            pickAttribute(holder.componentType) !== undefined
        ) {
            const picked = numPicked(holder);
            if (picked !== undefined && Number(indexText) > picked) {
                return {
                    bounds: {
                        code: "doenet-w0181",
                        args: {
                            component: holder.componentType,
                            kind: "pick",
                            count: picked,
                        },
                    },
                };
            }
        }
        const held = instanceHolding(holder, seen);
        if (!held || held.skip) {
            return undefined;
        }
        return { held, tag: holder.componentType };
    }

    /**
     * The items of the `for` of the `<repeat>` whose `valueName` is the
     * placeholder `placeholder`, as the options of a `<select>` that picks
     * one, when every item holds several components and what each holds is
     * written in the DoenetML (a `<group>`, the template of a repeat, the
     * options of a select): a name after the value (`$d.P`) names what every
     * item declares by it, with one tag, or nothing, in every iteration
     * (REPEATS-2.1, as CHOICES-1.5 for the options). `undefined`
     * otherwise, where what each item holds is found as the document runs.
     * The select is marked with the repeat (`itemsOfRepeat`) and with how
     * each item is named (`itemPlaces`), for the messages.
     */
    function repeatItemsAsBranches(placeholder: SerializedComponent) {
        if (!itemsAsBranches.has(placeholder.componentIdx)) {
            itemsAsBranches.set(
                placeholder.componentIdx,
                findRepeatItemsAsBranches(placeholder),
            );
        }
        return itemsAsBranches.get(placeholder.componentIdx);
    }
    const itemsAsBranches = new Map<number, SerializedComponent | undefined>();
    function findRepeatItemsAsBranches(placeholder: SerializedComponent) {
        const setup = referents.parentByIdx.get(placeholder.componentIdx);
        const repeat =
            setup?.componentType === "_repeatSetup"
                ? referents.parentByIdx.get(setup.componentIdx)
                : undefined;
        if (repeat?.componentType !== "repeat") {
            return undefined;
        }
        reader ??= collections.reader;
        const found = reader.forItemsOf(repeat);
        if (
            !found ||
            found.unknown ||
            found.items.length === 0 ||
            found.items.some((item) => item.kind !== "several") ||
            reader.repeatForError(repeat) !== undefined
        ) {
            return undefined;
        }
        return {
            componentType: "select",
            componentIdx: placeholder.componentIdx,
            attributes: {},
            doenetAttributes: {},
            children: found.items.map((item, ind) => ({
                componentType: "option",
                componentIdx: -1 - ind,
                attributes: {},
                doenetAttributes: {},
                children: item.kind === "several" ? item.children : [],
            })),
            itemsOfRepeat: repeat,
            itemPlaces: placesOfItems(found),
        } as unknown as SerializedComponent;
    }

    /**
     * How the messages name each of the items `found` of a repeat's `for`,
     * which each hold several components: as the option or case it is
     * (`part`), by its place in the `for` (`position`) when that is known at
     * load (`placesKnown`, `forItemsOf`), or otherwise as an item.
     */
    function placesOfItems(
        found: NonNullable<
            ReturnType<ReturnType<typeof itemReader>["forItemsOf"]>
        >,
    ) {
        const placesKnown = found.placesKnown ?? 0;
        return found.items.map((item, ind) => {
            const part = item.kind === "several" ? item.part : undefined;
            return part
                ? { part }
                : ind < placesKnown
                  ? { position: ind + 1 }
                  : {};
        });
    }

    /**
     * The kind of branch `component` holds, if it is a branch container: a
     * `<conditionalContent>` shows one of its cases (`case`), and a
     * `<select>` whose `numToSelect` is written as `1` or left out shows one
     * of its options (`option`), read as the resolver reads it
     * (`branch_container_kind`): the text `1`, not any whole number equal to
     * it (`01`). The names declared in those branches are
     * visible outside it, as a `<group>`'s are (CHOICES-1.5; `Ref::Branches` in
     * the resolver). With `indexed`, for a name after an index into a
     * select's picks (`$s[2].x`, NAMES-1.3), a `<select>` of any number of picks
     * shows one of its options there.
     */
    function branchKind(component: SerializedComponent, indexed = false) {
        if (component.componentType === "conditionalContent") {
            return "case" as const;
        }
        const picks = attributeOf(component, "numToSelect");
        if (
            component.componentType === "select" &&
            (indexed ||
                picks === undefined ||
                literalText(picks)?.trim() === "1")
        ) {
            return "option" as const;
        }
        return undefined;
    }

    /**
     * The tag of the component `component` declares by its name, or
     * `undefined` when the DoenetML does not give it: a tag written with
     * `extend` or `copy` is the tag written, and a bare `$y` given a name
     * holds y's tag, as in `typeChangeAtLoad` (#2447).
     */
    function declaredType(component: SerializedComponent) {
        if (component.componentType !== "_copy") {
            return component.componentType;
        }
        const written = canonicalType(
            literalText(component.attributes?._createComponentOfType),
        );
        if (written) {
            return written;
        }
        const ref = refOf(component);
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath && ref.unresolvedPath.length > 0)
        ) {
            return undefined;
        }
        const type = referents.referentType(ref.nodeIdx);
        return type === "_error" ? undefined : type;
    }

    /**
     * For the every-branch type check, the type of the items of `component`
     * when it is a collection (LISTS-1.3) whose items the DoenetML gives as all
     * of one type, else `undefined`. A collection's type there is "a
     * collection of T", not its tag (CHOICES-1.5, with REFERENCES-2.2): a
     * `<repeat>` of maths in one case and a `<select>` of maths in another
     * name alike, so `$cc.x` shows the list and `$cc.x[2]` is a math.
     */
    function collectionItemType(
        component: SerializedComponent,
    ): string | undefined {
        if (!collections.isCollection(component)) {
            return undefined;
        }
        // the value of a `<repeat>` with a written `type` is of that type
        // (REPEATS-2.1)
        const itemType = readingAs({ typedRepeats: true }, () =>
            itemTypeRead(component),
        );
        if (
            itemType === undefined &&
            (component.componentType === "sort" ||
                component.componentType === "shuffle")
        ) {
            // A `<sort>` or `<shuffle>` holds the entries of a property of
            // several values (`<sort>$P.xs</sort>`, LISTS-2.5): items of its
            // type, not one it can't compare (#2745, DIAGNOSTICS-2.7)
            return readingAs({ typedRepeats: true, entries: true }, () =>
                itemTypeRead(component),
            );
        }
        return itemType;
    }

    /**
     * The component a bare reference `x` (`$ml`: no names or index after
     * it, no tag written, nothing added) shows, so that it is read as that
     * component (`<group name="x">$ml</group>` holds `ml`'s items), else
     * `undefined`.
     */
    function shownByBareCopy(
        x: SerializedComponent,
    ): SerializedComponent | undefined {
        if (
            x.componentType !== "_copy" ||
            literalText(x.attributes?._createComponentOfType) !== undefined ||
            (x.children ?? []).some(
                (child) => typeof child !== "string" || child.trim() !== "",
            )
        ) {
            return undefined;
        }
        const ref = refOf(x);
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath && ref.unresolvedPath.length > 0)
        ) {
            return undefined;
        }
        return referents.componentsByIdx.get(ref.nodeIdx);
    }

    /** The wrappers `standsFor` is reading through bare references. */
    const followedReferents = new Set<SerializedComponent>();

    /** `collectionItemType`'s item type, read as `reading` says. */
    function itemTypeRead(component: SerializedComponent): string | undefined {
        if (
            component.componentType === "repeat" ||
            component.componentType === "repeatForSequence"
        ) {
            // An iteration that isn't one component (a `<repeat>` of
            // `<repeat>`s, or one whose iteration holds two maths) is an
            // item of its own type, which differs from any value type
            // (LISTS-1.3, #2745 item 3): `$r[1]` is an iteration, not a math.
            const instance = instanceHolding(component, new Set());
            if (instance && !instance.skip && instance.notOne) {
                return ITERATION_ITEM_TYPE;
            }
        }
        const held = holding(component, new Set());
        if (held.skip) {
            return undefined;
        }
        if (held.unknown) {
            // a collection whose items the load can't read (a `<collect>`
            // with no `componentType`, a `<repeat>` of a `$v` of one):
            // the rule can't check it (#2745 item 1, `itemTypeUnreadable`)
            return UNREADABLE_ITEM_TYPE;
        }
        if (held.types.size !== 1) {
            return undefined;
        }
        return [...held.types][0];
    }

    /**
     * What `component`, declared by a name in a branch, is compared as by
     * the every-branch rule (`branchDeclaration`): its type
     * (`declaredType`), and its items' type when it is a collection
     * (`collectionItemType`). A wrapper stands for what it holds (LISTS-2.4,
     * CHOICES-1.8, #2767 item 3), as the description reads it (`standsFor`): a
     * `<group>` of one component (not counting blank text or a `<setup>`)
     * is that component, and a one-shown-thing whose every case or option
     * holds one component, all of one tag, is that tag (a chooser of
     * numbers picking one, its entry tag). A wrapper of several, or
     * showing components of different tags, is a container: its own tag.
     * With no `<else>`, a case may show nothing, which the rule allows
     * already (`canBeAbsent`). So a `<group>` of one math and a `<group>`
     * of two, in two cases, are a math and a container, which differ
     * (CHOICES-1.5), as a `<math>` and a `<group>` of two do; and a
     * `<select>` of several points beside a one-pick `<select>` of a point
     * are a collection and a point. Nested choosers are compared so too
     * (#2745 item 3, LISTS-1.3): a one-pick `<select>` of texts in one case
     * and one of numbers in another are a text and a number, which differ
     * (CHOICES-1.5), as a one-pick `<select>` of a math or a text (a
     * container) and one of maths do.
     */
    function standsFor(component: SerializedComponent): {
        type?: string;
        itemType?: string;
        unreadable?: SerializedComponent;
    } {
        const own = (
            x: SerializedComponent,
        ): {
            type?: string;
            itemType?: string;
            unreadable?: SerializedComponent;
        } => {
            const referent = shownByBareCopy(x);
            if (
                referent &&
                !collections.isCollection(referent) &&
                collections.standsFor(referent)?.length &&
                !followedReferents.has(referent)
            ) {
                // a bare `$g` of a wrapper `g` stands for what `g` stands
                // for, as `g` written there would (LISTS-2.4)
                followedReferents.add(referent);
                try {
                    return standsFor(referent);
                } finally {
                    followedReferents.delete(referent);
                }
            }
            // a bare `$ml` shows the collection `ml`, whose items are read
            const read =
                referent && collections.isCollection(referent) ? referent : x;
            const itemType = collectionItemType(read);
            return {
                type: declaredType(x),
                itemType,
                ...(itemType === UNREADABLE_ITEM_TYPE && { unreadable: read }),
            };
        };
        const shown = collections.standsFor(component);
        if (shown === undefined || shown.length === 0) {
            return own(component);
        }
        const each = shown.map((x) =>
            "entryTag" in x ? { type: x.entryTag } : own(x),
        );
        return each.every(
            ({ type, itemType }) =>
                type !== undefined &&
                type === each[0].type &&
                (itemType === undefined
                    ? each[0].itemType === undefined
                    : each[0].itemType !== undefined &&
                      valueTypeKey(itemType) ===
                          valueTypeKey(each[0].itemType)),
        )
            ? {
                  ...each[0],
                  ...(each[0].itemType !== undefined && {
                      itemType: widestValueType(
                          each.map(({ itemType }) => itemType!),
                      ),
                  }),
              }
            : own(component);
    }

    /**
     * The declarations of `names[0]` among `components`, where a reference
     * from outside them would see one (`branchDeclaration`): written there,
     * or in a component written there, not in a repeat or the options of a
     * select that picks several (whose names are private), nor in what a copy
     * copies (reached only through the copy's name). A branch container among
     * them declares it if its branches do, as `branchDeclaration` decides. A
     * component with the name hides any of that name in it. With names after
     * it (`$h.x`), what is found is what the one so named declares by them
     * (`declarationsBelow`).
     */
    function visibleDeclarations(
        components: (SerializedComponent | string)[],
        names: string[],
        visited: Set<number>,
        found: VisibleDeclaration[],
    ) {
        const name = names[0];
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            const attributes = component.attributes ?? {};
            if (
                literalText(attributes.name) === name ||
                literalText(attributes._createComponentName) === name
            ) {
                found.push(
                    names.length === 1
                        ? { ...standsFor(component), canBeAbsent: false }
                        : declarationsBelow(component, names.slice(1), visited),
                );
                continue;
            }
            if (branchKind(component)) {
                const declared = asVisible(
                    branchDeclaration(component, names, visited),
                );
                if (declared) {
                    found.push(declared);
                }
                continue;
            }
            if (
                component.componentType === "repeat" ||
                component.componentType === "repeatForSequence" ||
                component.componentType === "select" ||
                component.componentType === "option"
            ) {
                continue;
            }
            visibleDeclarations(
                component.children ?? [],
                names,
                visited,
                found,
            );
        }
    }

    /**
     * What a branch container among the components of a branch declares
     * (`branchDeclaration`), as one declaration of them, or `undefined` when
     * it declares nothing by the name.
     */
    function asVisible(
        declared: BranchDeclaration,
    ): VisibleDeclaration | undefined {
        if (declared.status === "none") {
            return undefined;
        }
        if (declared.status !== "ok") {
            return { failure: declared };
        }
        if (declared.absent !== undefined) {
            return {
                absent: declared.absent,
                canBeAbsent: declared.canBeAbsent,
                type: declared.type,
                itemType: declared.itemType,
            };
        }
        return {
            type: declared.type,
            itemType: declared.itemType,
            canBeAbsent: declared.canBeAbsent,
            ...(declared.unknownBelow && { unknownBelow: true }),
            ...(declared.itemTypeUnreadable && {
                unreadableBelow: true,
                unreadable: declared.itemTypeUnreadable.collection,
            }),
        };
    }

    /**
     * What `component`, declared by a name in a branch, declares by the
     * names after it (`names`, the `x` of `$h.x`), so that the type of what
     * the whole reference names is held to the every-branch rule too: one
     * declaration, `absent` when it has none, or one of unknown type when
     * that is not known from the DoenetML (a name declared twice in it,
     * which the run time reports as ambiguous, or a copy, whose names are
     * `unknownBelow`: not evidence that the name is declared).
     */
    function declarationsBelow(
        component: SerializedComponent,
        names: string[],
        visited: Set<number>,
    ): VisibleDeclaration {
        // what lacks it, whose type is then compared (`$x.value`)
        const absent = {
            absent: { name: names[0], remaining: names.length },
            ...standsFor(component),
        };
        const indexed = names[0] === INDEX;
        const container = branchContainerAt(component.componentIdx, indexed);
        if (indexed) {
            if (container) {
                return (
                    asVisible(
                        branchDeclaration(
                            container,
                            names.slice(1),
                            visited,
                            true,
                        ),
                    ) ?? absent
                );
            }
            if (
                names.length > 1 &&
                (component.componentType === "repeat" ||
                    component.componentType === "repeatForSequence")
            ) {
                // A name in an iteration (`$cc.x[1].y`): what the template
                // declares by it, as every iteration holds what the template
                // holds (#2745 item 2), not its value or index (in the
                // repeat's setup)
                const below: VisibleDeclaration[] = [];
                visibleDeclarations(
                    (component.children ?? []).filter(
                        (child) =>
                            typeof child !== "object" ||
                            child.componentType !== "_repeatSetup",
                    ),
                    names.slice(1),
                    visited,
                    below,
                );
                if (below.length === 0) {
                    // Its value or index (`valueName`, `indexName`, a
                    // `_placeholder` in the repeat's setup), whose type is
                    // not read here: not compared, never a false `e0093`
                    // (DIAGNOSTICS-2.7)
                    const inSetup: VisibleDeclaration[] = [];
                    visibleDeclarations(
                        (component.children ?? []).filter(
                            (child) =>
                                typeof child === "object" &&
                                child.componentType === "_repeatSetup",
                        ),
                        names.slice(1),
                        visited,
                        inSetup,
                    );
                    if (inSetup.length > 0) {
                        return {
                            type: undefined,
                            canBeAbsent: false,
                            unknownBelow: true,
                        };
                    }
                    return {
                        absent: { name: names[1], remaining: names.length - 1 },
                        ...standsFor(component),
                    };
                }
                return below.length === 1
                    ? below[0]
                    : { type: undefined, canBeAbsent: false };
            }
            // what an index into another composite names is not known here
            return { type: undefined, canBeAbsent: false, unknownBelow: true };
        }
        if (container) {
            return (
                asVisible(branchDeclaration(container, names, visited)) ??
                absent
            );
        }
        if (component.componentType === "_copy") {
            return { type: undefined, canBeAbsent: false, unknownBelow: true };
        }
        if (collections.isCollection(component)) {
            // A name after a collection names nothing (LISTS-2.3): `$cc.r.P` of a
            // `<repeat>` `r` lacks `P`, whatever its template holds
            return { ...absent, afterCollection: true };
        }
        const below: VisibleDeclaration[] = [];
        visibleDeclarations(component.children ?? [], names, visited, below);
        if (below.length === 0) {
            return absent;
        }
        return below.length === 1
            ? below[0]
            : { type: undefined, canBeAbsent: false };
    }

    /**
     * What the branches of the branch container `container` (`branchKind`)
     * declare by `name` (see `BranchDeclaration`). A name in a branch is
     * found by a reference from outside only if every branch declares it,
     * with the same tag, so that what the reference names, and whether a
     * parent accepts it as a child, never changes with the active branch
     * (CHOICES-1.5). With no `<else>`, a name in every case is enough:
     * while no case is active, it names nothing (`canBeAbsent`). With
     * `indexed`, for a name after an index (`$s[2].x`, NAMES-1.3, `branchKind`),
     * `container` may be a `<select>` of any number of picks.
     */
    function branchDeclaration(
        container: SerializedComponent,
        names: string[],
        visited: Set<number>,
        indexed = false,
    ): BranchDeclaration {
        const kind = branchKind(container, indexed);
        if (!kind || visited.has(container.componentIdx)) {
            return { status: "skip" };
        }
        const parts = partsOf(container, kind);
        if (!parts) {
            return { status: "skip" };
        }
        const visitedBelow = new Set(visited).add(container.componentIdx);
        const perPart = parts.map(({ part }) => {
            const found: VisibleDeclaration[] = [];
            visibleDeclarations(
                kind === "case"
                    ? withoutSugarGroup(part.children ?? [])
                    : (part.children ?? []),
                names,
                visitedBelow,
                found,
            );
            return found;
        });
        if (perPart.every((found) => found.length === 0)) {
            return { status: "none" };
        }
        if (perPart.some((found) => found.length > 1)) {
            // Declared twice in one branch: the reference is ambiguous,
            // which the run time reports when that branch is active. A
            // branch that lacks it is decided here all the same.
            const lacking = perPart.findIndex((found) => found.length === 0);
            if (lacking < 0) {
                return { status: "skip" };
            }
            const isElse = kind === "case" && parts[lacking].isElse;
            return {
                status: "missing",
                container,
                branch: isElse ? "else" : kind,
                ordinal: isElse
                    ? 1
                    : parts
                          .slice(0, lacking + 1)
                          .filter((part) => kind !== "case" || !part.isElse)
                          .length,
                name: names[0],
            };
        }
        // How many of the names each branch is known to declare, in turn
        // (`$h.x.y`: 1 for an `h` lacking `x`, 2 for an `h.x` lacking `y`,
        // all 3 when it declares them all), or `undefined` when that is not
        // known (a copy). A branch that lacks a name that another branch is
        // known to declare there lacks it; a name after the first that no
        // branch is known to declare (`$h.value`) is not a name there but a
        // property, which is not decided here.
        const reach = perPart.map(([declaration]) =>
            declaration === undefined || "failure" in declaration
                ? undefined
                : "absent" in declaration
                  ? names.length - declaration.absent.remaining
                  : declaration.unknownBelow
                    ? undefined
                    : names.length,
        );
        const known = reach.filter((r): r is number => r !== undefined);
        const maxReach = known.length > 0 ? Math.max(...known) : undefined;
        let caseOrdinal = 0;
        for (const [ind, found] of perPart.entries()) {
            const isElse = kind === "case" && parts[ind].isElse;
            if (!isElse) {
                caseOrdinal++;
            }
            if (found.length === 0) {
                return {
                    status: "missing",
                    container,
                    branch: isElse ? "else" : kind,
                    ordinal: isElse ? 1 : caseOrdinal,
                    name: names[0],
                };
            }
            const [declaration] = found;
            if ("failure" in declaration) {
                return declaration.failure;
            }
            if ("absent" in declaration && reach[ind]! < maxReach!) {
                if (declaration.afterCollection) {
                    // A collection in this branch, after which another
                    // branch's has the name (`$cc.r.P` of a `<repeat>` `r`
                    // and a `<group>` of a point): the names before it name
                    // components of different types, which is the cause
                    // (`doenet-e0094`, as for `$cc.r`, #2745 item 2)
                    const before = branchDeclaration(
                        container,
                        names.slice(0, reach[ind]!),
                        visited,
                        indexed,
                    );
                    if (before.status === "types") {
                        return before;
                    }
                }
                // The one it declares by the first name has none of a name
                // after it (`$h.x`) that another branch's has
                return {
                    status: "missing",
                    container,
                    branch: isElse ? "else" : kind,
                    ordinal: isElse ? 1 : caseOrdinal,
                    name: declaration.absent.name,
                };
            }
        }
        const declarations = perPart.map(([declaration]) =>
            "absent" in declaration
                ? {
                      // what lacks the name after it, which is then a
                      // property of it (`$x.value`), so that its type is
                      // what the every-branch rule compares
                      type: declaration.type,
                      itemType: declaration.itemType,
                      canBeAbsent: declaration.canBeAbsent ?? false,
                  }
                : (declaration as {
                      type?: string;
                      itemType?: string;
                      canBeAbsent: boolean;
                      unreadableBelow?: boolean;
                      unreadable?: SerializedComponent;
                  }),
        );
        // Compared by what each stands for (`standsFor`, LISTS-2.4), nested
        // choosers too (#2745 item 3)
        const compare = (
            declarations: {
                type?: string;
                itemType?: string;
                canBeAbsent: boolean;
                unreadableBelow?: boolean;
                unreadable?: SerializedComponent;
            }[],
        ): BranchDeclaration => {
            const knownTypes = declarations
                .map(({ type }) => type)
                .filter((type): type is string => type !== undefined);
            // A collection is compared as "a collection of T", not by its tag
            // (CHOICES-1.5, `collectionItemType`).
            const typeKey = ({
                type,
                itemType,
            }: {
                type?: string;
                itemType?: string;
            }) =>
                itemType !== undefined
                    ? `collection of ${valueTypeKey(itemType)}`
                    : type;
            const knownDeclarations = declarations.filter(
                (declaration) => declaration.type !== undefined,
            );
            // Whether every one known is a collection, and of those, the
            // ones whose item type the load reads (`collectionItemType`)
            const allCollections =
                knownDeclarations.length > 0 &&
                knownDeclarations.every(
                    (declaration) => declaration.itemType !== undefined,
                );
            const readableDeclarations = knownDeclarations.filter(
                (declaration) =>
                    declaration.itemType !== undefined &&
                    declaration.itemType !== UNREADABLE_ITEM_TYPE,
            );
            const readableAlike = readableDeclarations.every(
                (declaration) =>
                    typeKey(declaration) === typeKey(readableDeclarations[0]),
            );
            // Collections whose item types are alike, or can't be read
            // (`itemTypeUnreadable`): their tags are not compared (CHOICES-1.5), nor, for one whose item type can't be read, is a
            // tag compared in its place (#2745 item 1, DIAGNOSTICS-2.7)
            const collectionsAlike = allCollections && readableAlike;
            // (a nested branch container's too, `unreadableBelow`, whose
            // `itemType` is that of the ones it read)
            // (one whose `for` is not an error and that is not a `<collect>`
            // with no `componentType`, each reported already, if any:
            // `reportedAtCollection`)
            const isUnreadable = ({
                itemType,
                unreadableBelow,
            }: (typeof declarations)[number]) =>
                itemType === UNREADABLE_ITEM_TYPE || unreadableBelow;
            const unreadableFirst = declarations.findIndex(
                (declaration) =>
                    isUnreadable(declaration) &&
                    !reportedAtCollection(declaration.unreadable),
            );
            const unreadableAt = !collectionsAlike
                ? -1
                : unreadableFirst >= 0
                  ? unreadableFirst
                  : declarations.findIndex(isUnreadable);
            // Collections whose item types are known and differ (a
            // `<repeat>` of maths and one of texts) differ whatever their tags
            // (CHOICES-1.5): the message names their item types. Those
            // read differ whatever the others hold.
            const itemTypesDiffer =
                knownDeclarations.length === declarations.length &&
                knownDeclarations.length > 1 &&
                allCollections &&
                !readableAlike;
            // Integer, number and math are one type (LISTS-2.5), for a
            // lone value as for a collection's items (#2781 decision 2)
            const differs = collectionsAlike
                ? undefined
                : (knownTypes.find(
                      (type) =>
                          valueTypeKey(type) !== valueTypeKey(knownTypes[0]),
                  ) ?? (itemTypesDiffer ? knownTypes[0] : undefined));
            const canBeAbsent =
                (kind === "case" && !parts.some(({ isElse }) => isElse)) ||
                parts.length === 0 ||
                declarations.some(({ canBeAbsent }) => canBeAbsent);
            if (differs !== undefined) {
                // the last name the branches declare, before a property
                const property =
                    maxReach !== undefined && maxReach < names.length;
                const named = names
                    .slice(0, property ? maxReach : names.length)
                    .filter((name) => name !== INDEX);
                let ordinal = 0;
                const itemTypes = itemTypesDiffer
                    ? {
                          firstItemType: readableDeclarations[0].itemType!,
                          secondItemType: readableDeclarations.find(
                              (declaration) =>
                                  valueTypeKey(declaration.itemType!) !==
                                  valueTypeKey(
                                      readableDeclarations[0].itemType!,
                                  ),
                          )!.itemType!,
                          // for a property after them, which is compared by
                          // their tags (`branchNameOf`)
                          collectionTags: declarations.map(({ type }, ind) => {
                              const isElse =
                                  kind === "case" && parts[ind].isElse;
                              if (!isElse) {
                                  ordinal++;
                              }
                              return {
                                  tag: type!,
                                  branch: isElse ? ("else" as const) : kind,
                                  ordinal: isElse ? 1 : ordinal,
                              };
                          }),
                      }
                    : undefined;
                return {
                    status: "types",
                    container,
                    branch: kind,
                    firstType: knownTypes[0],
                    secondType: differs,
                    types: [...new Set(knownTypes)],
                    name: named[named.length - 1],
                    ...(property && { property: true }),
                    ...(itemTypes && { itemTypes }),
                    canBeAbsent,
                };
            }
            // Every branch known to declare names lacks the same one, the
            // others being copies
            const absentIn = perPart.find(
                ([declaration]) => "absent" in declaration,
            )?.[0] as { absent: Absent } | undefined;
            const tagsDiffer = knownTypes.some(
                (type) => valueTypeKey(type) !== valueTypeKey(knownTypes[0]),
            );
            let ordinalOfCase = 0;
            const branchesOf = parts.map(({ isElse }) => {
                if (!(kind === "case" && isElse)) {
                    ordinalOfCase++;
                }
                return kind === "case" && isElse
                    ? { branch: "else" as const, ordinal: 1 }
                    : { branch: kind, ordinal: ordinalOfCase };
            });
            return {
                status: "ok",
                absent: absentIn?.absent,
                unknownBelow: maxReach === undefined,
                // (of an integer, a number and a math, the widest present,
                // LISTS-2.5)
                type:
                    knownTypes.length === declarations.length && !tagsDiffer
                        ? widestValueType(knownTypes)
                        : undefined,
                ...(collectionsAlike &&
                    knownDeclarations.length === declarations.length && {
                        // integer, number and math are one type: the
                        // widest present (LISTS-2.5). Of those read,
                        // when some can't be (`itemTypeUnreadable`), so that
                        // to a container around, they still differ from
                        // another item type read there; unreadable when
                        // none is read.
                        itemType:
                            readableDeclarations.length === 0
                                ? UNREADABLE_ITEM_TYPE
                                : widestValueType(
                                      readableDeclarations.map(
                                          ({ itemType }) => itemType!,
                                      ),
                                  ),
                    }),
                ...(unreadableAt >= 0 && {
                    itemTypeUnreadable: {
                        tag: declarations[unreadableAt].type,
                        collection: declarations[unreadableAt].unreadable,
                        ...branchesOf[unreadableAt],
                        container,
                        name: names.filter((name) => name !== INDEX)[
                            names.filter((name) => name !== INDEX).length - 1
                        ],
                    },
                }),
                ...(collectionsAlike &&
                    tagsDiffer && {
                        collectionTags: declarations.flatMap(({ type }, ind) =>
                            type === undefined
                                ? []
                                : [{ tag: type, ...branchesOf[ind] }],
                        ),
                    }),
                canBeAbsent,
            };
        };
        return compare(declarations);
    }

    /**
     * The branch container (`branchKind`) at `idx`, through a copy of one
     * (`<conditionalContent name="cc2" extend="$cc"/>`), or other composite
     * (`<group extend="$cc"/>`), which has the branches of the one it
     * copies, or `undefined` if there is none, as for a copy made as a tag
     * that is not a composite (`<math extend="$s"/>`). With
     * `indexed`, a `<select>` of any number of picks (`branchKind`). A copy
     * written with branches of its own (`<select copy="$s"><option>...`)
     * has them after those it copies, and one writing `numToSelect` picks
     * that many, so the container returned then is the one copied with
     * those branches and that `numToSelect`. Found once for each `idx`
     * (`containerByKey`), so that a merged container is made once.
     */
    function branchContainerAt(idx: number, indexed = false) {
        const key = `${idx}|${indexed}`;
        if (!containerByKey.has(key)) {
            containerByKey.set(key, findBranchContainer(idx, indexed));
        }
        return containerByKey.get(key);
    }

    function findBranchContainer(idx: number, indexed: boolean) {
        const visited = new Set<number>();
        let node =
            referents.componentsByIdx.get(idx) ??
            referents.copiesByCreatedIdx.get(idx);
        // The name of the branches found: the nearest copy's, passing
        // copies with no name written that add nothing (`$s` of `<group
        // name="g">$s</group>`), or, when every copy is such, the source's.
        // `null` when the nearest copy that adds branches or `numToSelect`
        // has no name.
        let copyName: SerializedAttribute | null | undefined;
        // the children of each copy on the way, the nearest first
        const added: (SerializedComponent | string)[][] = [];
        let picks: [string, SerializedAttribute] | undefined;
        while (node && node.componentType === "_copy") {
            if (visited.has(node.componentIdx)) {
                return undefined;
            }
            visited.add(node.componentIdx);
            const ref = refOf(node);
            const created = canonicalType(
                literalText(node.attributes?._createComponentOfType),
            );
            if (
                // a tag that is not a composite (`<math extend="$s"/>`)
                // is itself, not what it copies, so names after it are
                // its properties
                (created !== undefined && !isComposite(created)) ||
                !ref ||
                ref.nodeIdx < 0 ||
                (ref.unresolvedPath && ref.unresolvedPath.length > 0)
            ) {
                return undefined;
            }
            const ownPicks = Object.entries(node.attributes ?? {}).find(
                ([name]) => name === "numToSelect",
            );
            if (copyName === undefined) {
                const ownName = node.attributes?._createComponentName;
                // a name made up for it (`_group2`) is not one written
                if (ownName && !literalText(ownName)?.startsWith("_")) {
                    copyName = ownName;
                } else if (
                    ownPicks ||
                    (node.children ?? []).some(
                        (child) =>
                            typeof child !== "string" || child.trim() !== "",
                    )
                ) {
                    copyName = null;
                }
            }
            added.push(node.children ?? []);
            picks ??= ownPicks;
            node =
                referents.componentsByIdx.get(ref.nodeIdx) ??
                referents.copiesByCreatedIdx.get(ref.nodeIdx);
        }
        if (!node) {
            return undefined;
        }
        const ownChildren = added
            .reverse()
            .flat()
            .filter(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
        // Reached through copies, it is named as the nearest named one
        // (`copyName`), the name the reference was written with (`$s2[1]`
        // of `<select name="s2" extend="$s"/>` is about `s2`), even when the
        // copies add nothing.
        if (added.length > 0) {
            const attributes = Object.fromEntries(
                Object.entries(node.attributes ?? {}).filter(
                    ([name]) => !picks || name !== "numToSelect",
                ),
            );
            if (picks) {
                attributes[picks[0]] = picks[1];
            }
            // named as the copy, whose branches these are
            if (copyName) {
                attributes.name = copyName;
            } else if (copyName === null) {
                delete attributes.name;
            }
            node = {
                ...node,
                attributes,
                children: [...(node.children ?? []), ...ownChildren],
            };
        }
        return branchKind(node, indexed) ? node : undefined;
    }

    /**
     * The components the names `names` (`x`, or `h` and `x` of `$h.x`) name
     * in the branches of the branch container `container`, found where a
     * reference from outside them sees them, as `visibleDeclarations` finds
     * their declarations: not in a repeat or the options of a select that
     * picks several, whose names are private. `null` when that is not known
     * from the DoenetML (a name after one that is a copy, or branches not
     * read here, `partsOf`).
     */
    function visibleNamed(
        container: SerializedComponent,
        names: string[],
    ): SerializedComponent[] | null {
        const found: SerializedComponent[] = [];
        // the containers on the way, so that one reached again inside
        // itself is a cycle, while one copied in two branches is not
        const onPath = new Set<number>();
        function inBranches(
            branchContainer: SerializedComponent,
            names: string[],
        ) {
            const kind = branchKind(branchContainer, true)!;
            if (onPath.has(branchContainer.componentIdx)) {
                return false;
            }
            const parts = partsOf(branchContainer, kind);
            if (!parts) {
                return false;
            }
            onPath.add(branchContainer.componentIdx);
            const all = parts.every(({ part }) =>
                among(
                    kind === "case"
                        ? withoutSugarGroup(part.children ?? [])
                        : (part.children ?? []),
                    names,
                ),
            );
            onPath.delete(branchContainer.componentIdx);
            return all;
        }
        function among(
            components: (SerializedComponent | string)[],
            names: string[],
        ): boolean {
            for (const component of components) {
                if (typeof component !== "object") {
                    continue;
                }
                const attributes = component.attributes ?? {};
                if (
                    literalText(attributes.name) === names[0] ||
                    literalText(attributes._createComponentName) === names[0]
                ) {
                    if (names.length === 1) {
                        found.push(component);
                        continue;
                    }
                    const indexed = names[1] === INDEX;
                    const below = branchContainerAt(
                        component.componentIdx,
                        indexed,
                    );
                    if (below) {
                        if (!inBranches(below, names.slice(indexed ? 2 : 1))) {
                            return false;
                        }
                    } else if (indexed || component.componentType === "_copy") {
                        return false;
                    } else if (
                        !among(component.children ?? [], names.slice(1))
                    ) {
                        return false;
                    }
                    continue;
                }
                if (branchKind(component)) {
                    if (!inBranches(component, names)) {
                        return false;
                    }
                    continue;
                }
                if (
                    component.componentType === "repeat" ||
                    component.componentType === "repeatForSequence" ||
                    component.componentType === "select" ||
                    component.componentType === "option"
                ) {
                    continue;
                }
                if (!among(component.children ?? [], names)) {
                    return false;
                }
            }
            return true;
        }
        return inBranches(container, names) ? found : null;
    }

    /**
     * What the branches of the container a reference names its first name in
     * (`$x` and `$cc.x`, which the resolver leaves for the container to
     * resolve, as `node_idx` `cc` with `x` unresolved) declare by that name,
     * or `undefined` when the reference is not to such a container. A name
     * after an index into the picks of a `<select>` (`$s[2].x`, as `node_idx`
     * `s` with `[2]` and `x` unresolved) is held to the same rule, for a
     * select of any number of picks (NAMES-1.3), as is one after an index into a
     * `<conditionalContent>` (`$cc[1].x`). The names of the document after
     * the first (`$h.x`, of a `<group name="h">` in every case) are held to
     * the rule too (`namesOf`), as what they name is decided by the active
     * branch.
     */
    function branchNameOf(copy: SerializedComponent) {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        let path = ref.unresolvedPath ?? [];
        let indexed = isIndexIntoPicks(path);
        let first = isIndexIntoPicks(path) ? path[1] : path[0];
        if (typeof first?.name !== "string" || first.name === "") {
            return undefined;
        }
        const placeholder = referents.componentsByIdx.get(ref.nodeIdx);
        let reachedThrough = false;
        let container =
            branchContainerAt(ref.nodeIdx, indexed) ??
            (placeholder?.componentType === "_placeholder" &&
            !isIndexIntoPicks(path)
                ? repeatItemsAsBranches(placeholder)
                : undefined);
        if (!container) {
            // A container the names reach where the resolver leaves them to
            // an iteration (`$outer[1].cc.r`) or a copy (`$sec2.cc.r`),
            // found as for COPIES-2.4 (`branchWalker`): the names after it are
            // held to the rule as after one the reference names.
            const reached = path.every(
                (part: any) =>
                    part.name === "" ||
                    (typeof part.name === "string" && allNames.has(part.name)),
            )
                ? branchWalker(copy.componentIdx, () => false)(
                      ref.nodeIdx,
                      path,
                      new Set(),
                  )
                : undefined;
            if (!reached || reached.parts.length === 0) {
                return undefined;
            }
            container = reached.container;
            reachedThrough = true;
            path = reached.parts;
            indexed = reached.indexed;
            first = indexed ? path[1] : path[0];
            if (typeof first?.name !== "string" || first.name === "") {
                return undefined;
            }
        }
        const namePath = path.slice(isIndexIntoPicks(path) ? 1 : 0);
        const names = namesOf(namePath);
        let declared: BranchDeclaration = branchDeclaration(
            container,
            names,
            new Set(),
            indexed,
        );
        const followed = names.filter((name) => name !== INDEX).length;
        const property = namePath[followed]?.name;
        if (
            declared.status === "types" &&
            declared.itemTypes &&
            typeof property === "string" &&
            property !== "" &&
            (namePath[followed - 1]?.index ?? []).length === 0
        ) {
            // A property after collections of item types that differ is of
            // each collection, not of its items (`$cc.x.numItems`): it is
            // compared by their tags, below, as for collections of one item
            // type. One after an index (`$cc.x[1].value`) is of an item,
            // whose type differs (`doenet-e0094`, as for `$cc.x[1]`).
            declared = {
                status: "ok",
                canBeAbsent: declared.canBeAbsent,
                collectionTags: declared.itemTypes.collectionTags,
            };
        }
        if (
            declared.status === "ok" &&
            declared.collectionTags &&
            typeof property === "string" &&
            property !== ""
        ) {
            // Collections of one item type, of different tags: a property
            // only some of their tags have (`$cc.x.selectedIndices` of a
            // `<select>` in one case and a `<repeat>` in another) is missing
            // in the others, so what it names changes with what is shown
            // (CHOICES-1.5, DIAGNOSTICS-2.7). One none has names nothing (`doenet-w0200`).
            const has = declared.collectionTags.map((tag) =>
                isComposite(tag.tag)
                    ? [...ownPropertiesOfComposite(allClasses[tag.tag])].some(
                          (own) => own.toLowerCase() === property.toLowerCase(),
                      )
                    : typeHasProperty({
                          componentType: tag.tag,
                          propName: property,
                          componentInfoObjects,
                      }),
            );
            const lacking = has.indexOf(false);
            if (lacking >= 0 && has.includes(true)) {
                const { branch, ordinal, tag } =
                    declared.collectionTags[lacking];
                return {
                    status: "missing",
                    container,
                    branch,
                    ordinal,
                    name: property,
                    propertyOf: {
                        holder: names.filter((name) => name !== INDEX)[
                            followed - 1
                        ],
                        holderType: tag,
                    },
                } as BranchDeclaration;
            }
        }
        if (
            declared.status === "ok" &&
            declared.itemTypeUnreadable &&
            typeof property === "string" &&
            property !== "" &&
            (namePath[followed - 1]?.index ?? []).length === 0
        ) {
            // A property of the collections themselves (`$cc.x.numItems`)
            // needs no item type
            const { itemTypeUnreadable: _, ...rest } = declared;
            declared = rest;
        }
        if (declared.status === "types" && namePath[followed]?.name) {
            // A property after the names (`$x.value`, `value` not a name of
            // the document) is of components of different types
            return { ...declared, property: true };
        }
        if (declared.status === "none" && !allNames.has(first.name)) {
            // A property of the container (`$cc.value`), not a name
            return undefined;
        }
        if (declared.status === "none") {
            // A name the document has, in no branch: the first lacks it.
            const kind = branchKind(container, indexed)!;
            const parts = partsOf(container, kind);
            const firstPart = parts?.[0];
            if (!firstPart) {
                return undefined;
            }
            const isElse = kind === "case" && firstPart.isElse;
            return {
                status: "missing",
                container,
                branch: isElse ? "else" : kind,
                ordinal: 1,
                name: first.name,
            } as BranchDeclaration;
        }
        if (
            declared.status === "types" &&
            !declared.property &&
            (namePath[followed - 1]?.index ?? []).length > 0
        ) {
            declared = { ...declared, intoItems: true };
        }
        return reachedThrough && declared.status === "types"
            ? { ...declared, reachedThrough }
            : declared;
    }

    /**
     * The names at the start of `path`, what a reference leaves unresolved
     * (`h` and `x` of `$h[1].x.value[2]`), with `INDEX` between two names
     * that one index is written between (`$h[1].x`, the name being in the
     * branches of what is indexed, as for `$s[1].x`), and `indices`, the
     * index written at each `INDEX`. They end before a part that is not a
     * name, or, with `documentNames`, a name after the first that no
     * component of the document has (a property, `value`), and after a name
     * with an index not followed by a name, or with more than one index
     * (`trailingIndex`, the `[2]` of `x[2]`). `rest` is what follows them.
     */
    function leadingNames(path: any[], documentNames: boolean) {
        const isName = (part: any, ind: number) =>
            typeof part?.name === "string" &&
            part.name !== "" &&
            (!documentNames || ind === 0 || allNames.has(part.name));
        const names: string[] = [];
        const indices: any[] = [];
        for (const [ind, part] of path.entries()) {
            if (!isName(part, ind)) {
                return { names, indices, rest: path.slice(ind) };
            }
            names.push(part.name);
            const index = part.index ?? [];
            if (index.length === 0) {
                continue;
            }
            if (index.length === 1 && isName(path[ind + 1], ind + 1)) {
                names.push(INDEX);
                indices.push(index[0]);
                continue;
            }
            return {
                names,
                indices,
                trailingIndex: index,
                rest: path.slice(ind + 1),
            };
        }
        return { names, indices, rest: [] };
    }

    /**
     * The names at the start of `path` (`h` and `x` of `$h.x`) whose
     * declarations in the branches are held to the every-branch rule
     * (`leadingNames`): the first, and each after it that is a name of the
     * document, up to one that is a property (`$h.x.value`) or an index
     * with nothing named after it (`$h.x[1]`).
     */
    function namesOf(path: any[]) {
        return leadingNames(path, true).names;
    }

    /**
     * Whether `path`, what a reference leaves unresolved, is one index into
     * the picks of what it names followed by a name (`$s[2].x`).
     */
    function isIndexIntoPicks(path: any[]) {
        return (
            path.length > 1 &&
            path[0].name === "" &&
            (path[0].index ?? []).length === 1
        );
    }

    /**
     * The container `component` as a message names it: its name, or, with
     * none an author wrote, its tag (`hasName`).
     */
    function containerNamed(component: SerializedComponent) {
        const containerName = literalText(component.attributes?.name);
        const hasName =
            containerName !== undefined &&
            containerName !== "" &&
            !containerName.startsWith("_");
        return {
            container: hasName ? containerName : component.componentType,
            hasName: hasName ? "true" : "false",
        };
    }

    /**
     * The warning for a reference to a name the branches declare as
     * collections, where the item type of one can't be read at load
     * (`doenet-w0224`, #2745 item 1): the branch it is in, its tag, and the
     * container, named as `branchNameIssue` names them.
     */
    function itemTypeUnreadableIssue(
        unreadable: NonNullable<
            Extract<BranchDeclaration, { status: "ok" }>["itemTypeUnreadable"]
        >,
    ): { code: string; args: Record<string, string | number> } {
        // the items of a repeat's `for` (`repeatItemsAsBranches`)
        const repeat: SerializedComponent | undefined = (
            unreadable.container as any
        ).itemsOfRepeat;
        const place = repeat
            ? (unreadable.container as any).itemPlaces[unreadable.ordinal - 1]
            : undefined;
        const collection = unreadable.collection;
        const tag =
            (collection ? declaredType(collection) : undefined) ??
            unreadable.tag;
        return {
            code: "doenet-w0224",
            args: {
                name: unreadable.name,
                tag: tag ?? "unknown",
                remedy: unreadableRemedy(collection, tag),
                ...(place?.part
                    ? {
                          branch: place.part.branch,
                          ordinal: place.part.ordinal,
                          ...containerNamed(place.part.container),
                      }
                    : {
                          branch: !repeat
                              ? unreadable.branch
                              : place?.position !== undefined
                                ? "item"
                                : "someItem",
                          ordinal: place?.position ?? unreadable.ordinal,
                          ...containerNamed(repeat ?? unreadable.container),
                      }),
            },
        };
    }

    /**
     * Whether that the items of `collection` can't be read is reported at
     * it already, so not again (DIAGNOSTICS-2.4): a `<repeat>` whose `for` is an
     * error (`forInError`), or a `<collect>` with no `componentType`, which
     * collects nothing (`doenet-w0252`, `collectsNoComponentType`).
     */
    function reportedAtCollection(collection: SerializedComponent | undefined) {
        return forInError(collection) || collectsNoComponentType(collection);
    }

    /**
     * Whether `collection` is a `<repeat>` whose `for` is an error
     * (`doenet-e0081`), shown in place of its iterations: that its items
     * can't be read is not reported again (DIAGNOSTICS-2.4).
     */
    function forInError(collection: SerializedComponent | undefined) {
        if (
            collection?.componentType !== "repeat" ||
            collection.extending !== undefined
        ) {
            return false;
        }
        reader ??= collections.reader;
        return reader.repeatForError(collection) !== undefined;
    }

    /**
     * What `doenet-w0224` suggests for the collection `collection`, of the
     * tag `tag`, whose item type can't be read, so that what it suggests
     * makes it readable: `componentType` on a `<collect>`; `type` on a
     * `<repeat>` whose items its value makes unreadable, which then types
     * them (REPEATS-2.1, `valueTypeAsRead`); otherwise `items`, items of
     * a type the load reads (a `<sort>`'s or `<shuffle>`'s `type` types only
     * the text written in it).
     */
    function unreadableRemedy(
        collection: SerializedComponent | undefined,
        tag: string | undefined,
    ): "componentType" | "type" | "items" {
        if (tag === "collect") {
            return "componentType";
        }
        if (
            collection?.componentType === "repeat" &&
            attributeOf(collection, "type") === undefined
        ) {
            const typed = readingAs(
                { typedRepeats: true, assumeTyped: collection.componentIdx },
                () => itemTypeRead(collection),
            );
            if (typed !== undefined && typed !== UNREADABLE_ITEM_TYPE) {
                return "type";
            }
        }
        return "items";
    }

    /**
     * The diagnostic for a reference whose name the branches of a container
     * do not all declare with one tag, or `undefined` if they do.
     */
    function branchNameIssue(
        declared: BranchDeclaration,
    ): TypeChangeAtLoadError | undefined {
        if (declared.status !== "missing" && declared.status !== "types") {
            return undefined;
        }
        const name = declared.name;
        // the items of a repeat's `for` (`repeatItemsAsBranches`)
        const repeat: SerializedComponent | undefined = (
            declared.container as any
        ).itemsOfRepeat;
        function named(component: SerializedComponent) {
            const containerName = literalText(component.attributes?.name);
            const hasName =
                containerName !== undefined &&
                containerName !== "" &&
                !containerName.startsWith("_");
            return {
                container: hasName ? containerName : component.componentType,
                hasName: hasName ? "true" : "false",
            };
        }
        if (declared.status === "missing") {
            // the item that lacks it, named as the option or case it is,
            // or by its place in the `for` (`placesOfItems`)
            const place = repeat
                ? (declared.container as any).itemPlaces[declared.ordinal - 1]
                : undefined;
            return {
                code: "doenet-e0093",
                args: {
                    name,
                    // a property only some branches' tags have: the tag
                    // that lacks it, not the branch, is what to change
                    ...(declared.propertyOf
                        ? {
                              kind: "property",
                              holder: declared.propertyOf.holder,
                              holderType: declared.propertyOf.holderType,
                          }
                        : { kind: "name" }),
                    ...(place?.part
                        ? {
                              branch: place.part.branch,
                              ordinal: place.part.ordinal,
                              ...named(place.part.container),
                          }
                        : {
                              branch: !repeat
                                  ? declared.branch
                                  : place?.position !== undefined
                                    ? "item"
                                    : "someItem",
                              ordinal: place?.position ?? declared.ordinal,
                              ...named(repeat ?? declared.container),
                          }),
                },
            };
        }
        // a branch's component in error was reported where it is, and a
        // reference to it is a blank (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5): its tag is no type
        // to compare (`<repeat for="">` in one case is `doenet-e0072`, #2794)
        if (
            declared.firstType === "_error" ||
            declared.secondType === "_error"
        ) {
            return undefined;
        }
        const { container, hasName } = named(repeat ?? declared.container);
        return {
            code: "doenet-e0094",
            args: {
                name,
                branch: repeat ? "item" : declared.branch,
                firstType: declared.firstType,
                secondType: declared.secondType,
                container,
                hasName,
                ...(declared.itemTypes
                    ? {
                          kind: "items",
                          firstItemType: declared.itemTypes.firstItemType,
                          secondItemType: declared.itemTypes.secondItemType,
                      }
                    : { kind: "tags" }),
            },
        };
    }

    /**
     * The error (`doenet-w0181`) for an index past the picks of each
     * selector it may index (`indexedInstance`), whatever their counts: the
     * one of the most picks, or `undefined` unless the index is past each.
     */
    function pastEach(
        instances: ReturnType<typeof indexedInstance>[],
    ): TypeChangeAtLoadError | undefined {
        let most: TypeChangeAtLoadError | undefined;
        for (const instance of instances) {
            if (!instance || !("bounds" in instance)) {
                return undefined;
            }
            if (
                !most ||
                Number(instance.bounds.args.count) > Number(most.args.count)
            ) {
                most = instance.bounds;
            }
        }
        return most;
    }

    /**
     * The error (`doenet-w0181`) for a reference into the branches of a
     * container (`$s[2].x`, `$h[2].x` of a `<select name="h">` in each
     * case) with a literal index past what the selector it indexes picks,
     * as its `numToSelect` is written: it names nothing whatever the
     * branches declare. The index into each component a name before it
     * names is checked, as for `$h[2]` (`decide`), and is past the picks
     * only when it is for each (`pastEach`), though their counts differ.
     * `undefined` when no index is known to be. Found once for each copy
     * (`boundsByCopy`), as `checkBranchName` and `decide` both ask.
     */
    function literalBounds(copy: SerializedComponent) {
        if (!boundsByCopy.has(copy.componentIdx)) {
            boundsByCopy.set(copy.componentIdx, findLiteralBounds(copy));
        }
        return boundsByCopy.get(copy.componentIdx);
    }

    function findLiteralBounds(copy: SerializedComponent) {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        return boundsAt(
            ref.nodeIdx,
            ref.unresolvedPath ?? [],
            new Set([copy.componentIdx]),
        );
    }

    /**
     * The error (`doenet-w0181`) for the names and indices `path` that are
     * left after the component `nodeIdx`, as `literalBounds` finds it for a
     * reference (`$s[3].x`, `$h[2].x`), or `undefined`. Asked also at a
     * component a reference reaches only through a copy or an iteration
     * (`$sec2.s[3].x`, `$outer[1].cc.s[3].x`, `branchSourceError`), where
     * the resolver leaves the names to the copy or the repeat. `seen` holds
     * the components already on the way (`namedHolder`).
     */
    function boundsAt(nodeIdx: number, path: any[], seen: Set<number>) {
        const indexed = isIndexIntoPicks(path);
        if (indexed) {
            const instance = indexedInstance(nodeIdx, path[0].index[0], seen);
            if (instance && "bounds" in instance) {
                return instance.bounds;
            }
        }
        const container = branchContainerAt(nodeIdx, indexed);
        if (!container) {
            return undefined;
        }
        // each index between two names, into what the names before it name
        const { names, indices } = leadingNames(
            path.slice(indexed ? 1 : 0),
            false,
        );
        const positions = [...names.keys()].filter((i) => names[i] === INDEX);
        for (const [k, ind] of positions.entries()) {
            const named = visibleNamed(container, names.slice(0, ind));
            if (!named || named.length === 0) {
                return undefined;
            }
            const bounds = pastEach(
                named.map((n) =>
                    indexedInstance(n.componentIdx, indices[k], seen),
                ),
            );
            if (bounds) {
                return bounds;
            }
        }
        return undefined;
    }

    /**
     * Whether `copy` is a reference written as a tag (`<math extend="$x"/>`,
     * or one filling a list tag), which always makes a component of its tag
     * (REFERENCES-1.1, REFERENCES-2.2), so that a name it cannot find is an error.
     */
    function isTag(copy: SerializedComponent) {
        return (
            copy.doenetAttributes?.forList !== undefined ||
            canonicalType(
                literalText(copy.attributes?._createComponentOfType),
            ) !== undefined
        );
    }

    /**
     * The type `copy`, a reference written as a tag, makes: its tag, or, for
     * one filling a list tag, the type of each entry of the list.
     */
    function tagType(copy: SerializedComponent) {
        if (copy.doenetAttributes?.forList !== undefined) {
            const list = referents.componentsByIdx.get(
                copy.doenetAttributes.forList,
            );
            return (
                list && allClasses[list.componentType]?.listEntryComponentType
            );
        }
        return canonicalType(
            literalText(copy.attributes?._createComponentOfType),
        );
    }

    /**
     * Whether `copy` is a reference written as a tag that makes one
     * component, rather than a list or a `<group>` (see `decide`).
     *
     * A tag that makes its list of values itself (`<sequence>`,
     * `<sampleRandomNumbers>`, `<sortIndices>`) is one component, made from
     * one of its own type: a list tag (`<numberList>`) is made from the
     * values it is given, but these are made from their attributes, and are
     * not values a list can become (#2501).
     */
    function isScalarTag(copy: SerializedComponent) {
        if (copy.doenetAttributes?.forList !== undefined) {
            return false;
        }
        const writtenType = tagType(copy);
        return (
            writtenType !== undefined &&
            literalText(copy.attributes._copyInChildren) === "true" &&
            writtenType !== "group" &&
            !isComposite(writtenType) &&
            (allClasses[writtenType]?.listEntryComponentType === undefined ||
                isSelfMadeList(writtenType))
        );
    }

    /**
     * Whether `held` is one component of the type `writtenType`, a tag that
     * makes its list of values itself (`self`). It must be that very tag: a
     * class built on another (a `<selectRandomNumbers>` on a
     * `<sampleRandomNumbers>`, a `<selectFromSequence>` on a `<sequence>`)
     * makes its values another way, so is another kind (COPIES-2.4,
     * #1986).
     */
    function isSelf(held: Holding, writtenType: string) {
        return held.self !== undefined && held.self === writtenType;
    }

    /**
     * Whether a `componentType` is a tag that makes its list of values
     * itself, from its attributes (`<sequence>`, `<sampleRandomNumbers>`,
     * `<sortIndices>`), rather than holding the values it is given, as a
     * `<numberList>` does.
     */
    function isSelfMadeList(componentType: string) {
        return (
            TAGS_MAKING_THEIR_CONTENT.has(componentType) &&
            allClasses[componentType]?.listEntryComponentType !== undefined
        );
    }

    /**
     * Whether the component `componentIdx` is written in what `node` holds:
     * in its children, or in the attributes or an index of a component
     * among them (`<mathInput prefill="$cc.y"/>`, `$l[$cc.y]`), at any
     * depth. Not in an attribute of `node` itself, as the `condition` of a
     * `<case>`, which is read whether or not it is shown.
     */
    function writtenIn(node: SerializedComponent, componentIdx: number) {
        const stack: (SerializedComponent | string)[] = [
            ...(node.children ?? []),
        ];
        while (stack.length > 0) {
            const child = stack.pop()!;
            if (typeof child !== "object") {
                continue;
            }
            if (child.componentIdx === componentIdx) {
                return true;
            }
            for (const attribute of Object.values(child.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    stack.push(attr.component);
                } else if (Array.isArray(attr.children)) {
                    stack.push(...attr.children);
                }
            }
            for (const value of indexContents(child)) {
                stack.push(...value);
            }
            stack.push(...(child.children ?? []));
        }
        return false;
    }

    /**
     * What `copy`, a reference to a name the branches of a container declare
     * that the every-branch rule allows (`checkBranchName`), reads: the
     * components the name names in the branches, found as a reference from
     * outside them finds them (`visibleNamed`), and what follows the name.
     * `undefined` when it names no such name, or what it names is not known
     * from the DoenetML.
     */
    function branchReadOf(copy: SerializedComponent): BranchRead | undefined {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        const path = ref.unresolvedPath ?? [];
        const indexed = isIndexIntoPicks(path);
        const namePath = path.slice(indexed ? 1 : 0);
        if (typeof namePath[0]?.name !== "string" || namePath[0].name === "") {
            return undefined;
        }
        const container = branchContainerAt(ref.nodeIdx, indexed);
        if (!container) {
            return undefined;
        }
        const { names, trailingIndex, rest } = leadingNames(namePath, true);
        if (names.length === 0) {
            return undefined;
        }
        let named = visibleNamed(container, names);
        if (!named || named.length === 0) {
            return undefined;
        }
        // A reference written in one of the branches of a container that
        // shows one (`$cc.y` in a case of `cc`) is there only while that
        // branch is shown, so it names what the name names in that branch,
        // not in the others.
        const holding = branchKind(container)
            ? container.children?.find(
                  (branch): branch is SerializedComponent =>
                      typeof branch === "object" &&
                      writtenIn(branch, copy.componentIdx),
              )
            : undefined;
        if (holding) {
            named = named.filter((component) =>
                contains(holding, component.componentIdx),
            );
            if (named.length === 0) {
                return undefined;
            }
        }
        return {
            named: named.map((component) => component.componentIdx),
            container: container.componentIdx,
            rest: trailingIndex
                ? [{ name: "", index: trailingIndex }, ...rest]
                : rest,
        };
    }

    /**
     * Decide the every-branch, same-type rule for the reference `copy`
     * (`branchDeclaration`). A reference written as a tag records what it
     * finds on the copy (`typeChangeAtLoad`): types that differ, or a name
     * a branch lacks, are an error in its place (CHOICES-1.5), and a literal index
     * past the picks a warning with a missing tag (REFERENCES-1.1). A scalar tag made
     * from a name no case may hold (no `<else>`) is allowed, and missing
     * while no case is active. Any other reference is an error in its place
     * too (`branchNameWarnings`, CHOICES-1.5). Returns whether it was decided here.
     */
    function checkBranchName(copy: SerializedComponent) {
        let declared = branchNameOf(copy);
        if (!declared) {
            return false;
        }
        if (
            declared.status === "ok" &&
            declared.itemTypeUnreadable &&
            !reportedAtCollection(declared.itemTypeUnreadable.collection)
        ) {
            // Collections, the item type of one of which can't be read: not
            // checked, a warning, and the reference shows the one shown
            // (#2745 item 1), bare or on a tag
            itemTypeUnreadableWarnings.push({
                copy,
                ...itemTypeUnreadableIssue(declared.itemTypeUnreadable),
            });
        }
        if (isTag(copy)) {
            // A literal index past what a selector picks (`$s[2].x` of a
            // one-pick select) names nothing whatever the branches declare
            // (`doenet-w0181`, as `decide` finds it for `$s[2]`).
            const bounds = isScalarTag(copy) && literalBounds(copy);
            if (bounds) {
                copy.doenetAttributes = {
                    ...copy.doenetAttributes,
                    typeChangeAtLoad: bounds,
                };
                return true;
            }
            if (
                declared.status === "types" &&
                !declared.property &&
                isScalarTag(copy)
            ) {
                // A scalar tag of a name the branches type differently is
                // the reference's error (`doenet-e0094`), as the bare form
                // and a list tag are (CHOICES-1.5, REFERENCES-1.2; #2781 decision 1):
                // one cause, one message. Through an index into what they
                // declare (`$cc.x[1]`), the tag is made from an item, or an
                // entry, of each: of the item types of collections whose
                // item types differ (#2745 item 5). Types the tag makes one
                // (an `<integer>` and a `<number>` for a `<number>` tag,
                // `typesAs`) are left to the cases below.
                const writtenType = tagType(copy);
                const types =
                    declared.itemTypes && declared.intoItems
                        ? [
                              declared.itemTypes.firstItemType,
                              declared.itemTypes.secondItemType,
                          ]
                        : typesAs(new Set(declared.types), writtenType);
                const issue = branchNameIssue(declared);
                // A component in error in a branch is reported at its
                // cause, once (DIAGNOSTICS-2.4): it is not a type, so it is left to
                // `decide`, as a reference to it is a blank (#2449)
                if (types.includes("_error")) {
                    return false;
                }
                if (types.length > 1 && issue) {
                    copy.doenetAttributes = {
                        ...copy.doenetAttributes,
                        typeChangeAtLoad: issue,
                    };
                    return true;
                }
            }
            // A list tag (`<list extend="$cc.x"/>`, `<mathList
            // extend="$cc.x"/>`) of types that differ is the reference's
            // error (`doenet-e0094`, below), as `<list>$cc.x</list>` is
            // (CHOICES-1.5), not a list tag's mix of types (`doenet-e0066`),
            // whose suggestion would be that same `<list>$cc.x</list>`.
            // A `<group>` tag holds whatever it is made from, which
            // `decide` leaves be, so its type would change with the active
            // branch: the difference is that error too.
            if (
                declared.status === "types" &&
                // (of collections whose item types differ, `types` are the
                // collections' tags, not what the tag is made from)
                !declared.itemTypes &&
                typesAs(new Set(declared.types), tagType(copy)).length === 1
            ) {
                // A property (`$x.value`) of components that each already
                // are the tag's type (an `<integer>` and a `<number>` for a
                // `<number>` tag), as the tag would be allowed made from
                // them (`$x`, `typesAs`, #2447): the property of either is
                // what the tag is made from.
                declared = {
                    status: "ok",
                    canBeAbsent: declared.canBeAbsent,
                };
            }
        }
        const issue = branchNameIssue(declared);
        if (issue) {
            if (isTag(copy)) {
                copy.doenetAttributes = {
                    ...copy.doenetAttributes,
                    typeChangeAtLoad: issue,
                };
            } else {
                branchNameWarnings.push({ copy, ...issue });
            }
            return true;
        }
        return false;
    }

    /**
     * The branch container a reference reaches through (REFERENCES-2.2, CHOICES-1.5), with
     * the kind of branch, whether it is reached by an index into its picks
     * (`indexed`), and the parts of the path from it (`parts`, the names held
     * in its branches, after that index).
     */
    type BranchReached = {
        kind: "case" | "option";
        container: SerializedComponent;
        indexed: boolean;
        parts: any[];
    };

    /**
     * The walk of `throughBranch` (below) for the reference `copyIdx`:
     * `isOtherTag` says whether a branch container the whole path names is
     * the error (`branchSourceError`), or none is (`branchNameOf`, which
     * holds the names after a container to the every-branch rule).
     */
    function branchWalker(
        copyIdx: number,
        isOtherTag: (idx: number) => boolean,
    ) {
        const reached = (
            container: SerializedComponent,
            indexed: boolean,
            parts: any[],
        ): BranchReached | undefined => {
            const kind = branchKind(container, indexed);
            return kind ? { kind, container, indexed, parts } : undefined;
        };
        /**
         * The names of the document at the start of `parts` that a branch
         * container they reach into must hold (`namedThrough`): those up to
         * the first written with an index (`s` of `$cc.s[2].r`, whose
         * picks are looked into only when it is reached), as `leadingNames`
         * reads them; a reference with a part that isn't a name of the
         * document (`$cc.r.hidden`) is not decided here at all.
         */
        const namesHeld = (parts: any[]) => {
            const { names } = leadingNames(parts, true);
            const at = names.indexOf(INDEX);
            return at < 0 ? names : names.slice(0, at);
        };
        /**
         * Whether the names `names` are written in the branches of the
         * container `container` (one may be in one branch only): a
         * container on the way that doesn't hold them (a
         * `<conditionalContent>` beside the section holding the name) is
         * not what the reference names through, nor is one whose own
         * property the name is (`$cc.hidden`), nor one whose branches hold
         * the first name but not the next (`$cc.x.y` of a section `x`
         * holding no `y`, which names nothing). When `visibleNamed` can't
         * tell (`null`) for all the names, as for a name after a copy in a
         * branch (`$cc.y.r` of `<section name="y" copy="$s0"/>`), the first
         * decides; when it can't tell for that either (branches it doesn't
         * read, as an `<option copy="$o">` with children of its own),
         * `unknownIsNamed` does, and only when the first name is written
         * somewhere in the container or in what a copy in it copies
         * (`writtenWithin`), not only elsewhere in the document: a false
         * error is worse than a missed one (DIAGNOSTICS-2.7).
         */
        const namedThrough = (
            container: SerializedComponent,
            names: string[],
            unknownIsNamed: boolean,
        ) => {
            const named =
                visibleNamed(container, names) ??
                (names.length > 1
                    ? visibleNamed(container, names.slice(0, 1))
                    : null);
            return named === null
                ? unknownIsNamed && writtenWithin(container, names[0])
                : named.length > 0;
        };
        /**
         * Whether a component named `name` is written inside `container`,
         * or inside what a copy there copies (`<option copy="$o">` with `o`
         * holding it), through copies of those, not in the template of a
         * repeat, whose names are private. A copy whose reference isn't
         * resolved when the document loads is not looked into.
         */
        const writtenWithin = (
            container: SerializedComponent,
            name: string,
        ) => {
            const visited = new Set<number>();
            const writtenIn = (
                components: (SerializedComponent | string)[],
            ): boolean =>
                components.some((component) => {
                    if (
                        typeof component !== "object" ||
                        visited.has(component.componentIdx)
                    ) {
                        return false;
                    }
                    visited.add(component.componentIdx);
                    const attributes = component.attributes ?? {};
                    if (
                        literalText(attributes.name) === name ||
                        literalText(attributes._createComponentName) === name
                    ) {
                        return true;
                    }
                    if (
                        ["repeat", "repeatForSequence"].includes(
                            component.componentType,
                        )
                    ) {
                        // names in its template are private
                        return false;
                    }
                    const inside = [...(component.children ?? [])];
                    const copied =
                        component.componentType === "_copy"
                            ? refOf(component)
                            : undefined;
                    if (
                        copied &&
                        copied.nodeIdx >= 0 &&
                        (copied.unresolvedPath ?? []).length === 0
                    ) {
                        const source =
                            referents.componentsByIdx.get(copied.nodeIdx) ??
                            referents.copiesByCreatedIdx.get(copied.nodeIdx);
                        if (source) {
                            inside.push(source);
                        }
                    }
                    return writtenIn(inside);
                });
            return writtenIn(container.children ?? []);
        };
        const isRepeat = (idx: number) =>
            ["repeat", "repeatForSequence"].includes(
                referents.referentType(idx) ?? "",
            );
        /**
         * What the component at `idx` holds: its children, and, for a
         * copy, those of what it copies (`<section name="sec2"
         * copy="$sec"/>`, or the template of a repeat a copy of one copies),
         * as the names the resolver leaves to the copy are found there.
         */
        const contentOf = (idx: number) => {
            const node =
                referents.componentsByIdx.get(idx) ??
                referents.copiesByCreatedIdx.get(idx);
            const content = [...(node?.children ?? [])];
            const visited = new Set<number>();
            let current: SerializedComponent | undefined = node;
            while (
                current?.componentType === "_copy" &&
                !visited.has(current.componentIdx)
            ) {
                visited.add(current.componentIdx);
                const copied = refOf(current);
                if (
                    !copied ||
                    copied.nodeIdx < 0 ||
                    (copied.unresolvedPath ?? []).length > 0
                ) {
                    break;
                }
                current =
                    referents.componentsByIdx.get(copied.nodeIdx) ??
                    referents.copiesByCreatedIdx.get(copied.nodeIdx);
                content.push(...(current?.children ?? []));
            }
            return content;
        };
        /**
         * The kind of branch (`case`, `option`) the path parts `parts` reach
         * through from the component at `idx`, which the reference, or a
         * name or an index before them, names, or `undefined` when they
         * always name the same written tag, or name nothing. The same rules
         * hold at the component the resolver stops at (`$cc.r`, `cc` with
         * `r` left) and at each the names reach after it, where the
         * resolver leaves them to an iteration (`$outer[1].cc.r`) or a copy
         * (`$sec2.cc.r` of `<section name="sec2" copy="$sec"/>`):
         *
         * - with nothing left, a branch container of another tag (`$cc`,
         *   `$outer[1].cc`) is the error, as what it shows is;
         * - an index past what a selector picks (`$s[3].r`, `$sec2.s[3].r`,
         *   `$cc.s[3].r` of a select of two in each case) names nothing
         *   whatever the branches hold (`doenet-w0181`, `boundsAt`), and
         *   is decided as before;
         * - an index into the iterations of a repeat looks for the names in
         *   its template (`$outer[1].cc.r`), and one into the picks of a
         *   `<select>` of several (`$s[2].r`) reaches into its options,
         *   when the names after it are held there (`namedThrough`), not a
         *   property of the pick (`$s[2].hidden`); an index into what a
         *   `<conditionalContent>` or a select that picks one shows
         *   (`$cc[1].r`, CHOICES-1.8) is decided as before;
         * - names after a branch container (`$cc.r`, `$s.r`) reach into its
         *   branches when they are held there; a property of the container
         *   (`$cc.hidden`) is decided as before;
         * - names after a repeat with no index name nothing outside it;
         * - names after any other component (a copy, `$sec2.r`) are looked
         *   for in what it holds (`within`).
         *
         * `seen` holds the components on the way to `idx`: one reached again
         * (the copy `sec2` among what it holds, as `<section name="sec2"
         * copy="$sec"/>` written in `sec` holds `sec`'s children) names
         * nothing more, and is left to the circular dependency it is
         * (`doenet-e0005`).
         */
        const throughBranch = (
            idx: number,
            parts: any[],
            seen: Set<number>,
        ): BranchReached | undefined => {
            if (seen.has(idx)) {
                return undefined;
            }
            const onPath = new Set(seen).add(idx);
            if (parts.length === 0) {
                const container = branchContainerAt(idx);
                return container && isOtherTag(idx)
                    ? reached(container, false, parts)
                    : undefined;
            }
            if (boundsAt(idx, parts, new Set([copyIdx]))) {
                return undefined;
            }
            const [first, ...rest] = parts;
            if (first.name === "") {
                if (
                    (first.index ?? []).length !== 1 ||
                    typeof rest[0]?.name !== "string" ||
                    rest[0].name === ""
                ) {
                    return undefined;
                }
                if (isRepeat(idx)) {
                    return within(contentOf(idx), rest, onPath);
                }
                const container = branchContainerAt(idx, true);
                return container &&
                    !branchContainerAt(idx) &&
                    namedThrough(
                        container,
                        namesHeld(rest),
                        allNames.has(rest[0].name),
                    )
                    ? reached(container, true, parts)
                    : undefined;
            }
            if (typeof first.name !== "string") {
                return undefined;
            }
            const container = branchContainerAt(idx);
            if (container) {
                return namedThrough(
                    container,
                    namesHeld(parts),
                    allNames.has(first.name),
                )
                    ? reached(container, false, parts)
                    : undefined;
            }
            return isRepeat(idx)
                ? undefined
                : within(contentOf(idx), parts, onPath);
        };
        /**
         * The kind of branch the names `parts` reach through from among
         * `components`, what a copy or an iteration holds, as a reference
         * from outside them finds the first name: the component of that
         * name decides what follows it (`throughBranch`, its index, if
         * written, first, `$sec2.s[2].r`). A branch container on the way,
         * named or not, counts when its branches hold the names (`r` of
         * `$outer[1].r` in each case of an unnamed `<conditionalContent>`);
         * its own name is a name the reference would write. When its
         * branches can't be read, it counts only as the reference naming
         * it does (`namedThrough`): the names may be written beside it.
         * Names in a repeat or the options of a select written there are
         * private, so are not looked for in them. A component already on
         * the way (in `seen`) is skipped.
         */
        const within = (
            components: (SerializedComponent | string)[],
            parts: any[],
            seen: Set<number>,
        ): BranchReached | undefined => {
            const [first, ...rest] = parts;
            for (const component of components) {
                if (
                    typeof component !== "object" ||
                    seen.has(component.componentIdx)
                ) {
                    continue;
                }
                const attributes = component.attributes ?? {};
                if (
                    literalText(attributes.name) === first.name ||
                    literalText(attributes._createComponentName) === first.name
                ) {
                    const found = throughBranch(
                        component.componentIdx,
                        (first.index ?? []).length > 0
                            ? [{ name: "", index: first.index }, ...rest]
                            : rest,
                        seen,
                    );
                    if (found) {
                        return found;
                    }
                    continue;
                }
                const container = branchContainerAt(component.componentIdx);
                if (container) {
                    if (namedThrough(container, namesHeld(parts), false)) {
                        return reached(container, false, parts);
                    }
                    continue;
                }
                if (
                    [
                        "repeat",
                        "repeatForSequence",
                        "select",
                        "option",
                    ].includes(
                        referents.referentType(component.componentIdx) ?? "",
                    )
                ) {
                    continue;
                }
                const found = within(
                    contentOf(component.componentIdx),
                    parts,
                    new Set(seen).add(component.componentIdx),
                );
                if (found) {
                    return found;
                }
            }
            return undefined;
        };
        return throughBranch;
    }

    /**
     * The error for a tag that makes its own content
     * (`TAGS_MAKING_THEIR_CONTENT`: a `<repeat>`, a `<select>`, a
     * `<collect>`, a `<sort>`, a `<sequence>`, a chooser or sampler, …)
     * made with `extend`, `copy` or `copyWithState` from a reference that
     * can name different written tags as what is shown changes (REFERENCES-2.2): one
     * that is a `<conditionalContent>` or a `<select>` that picks one
     * (`$cc`), or that reaches through one (`$cc.r`, `$s.r`), or through
     * the picks of any `<select>` (`$s[2].r`), also where the resolver
     * leaves the names to an iteration (`$outer[1].cc`, `$outer[1].cc.r`)
     * or a copy (`$sec2.cc.r`) holding one, decided by the same rules at each
     * component on the way (`throughBranch`). Such a tag
     * is made only from a reference that always names the same written tag
     * of its kind, so this is `doenet-e0071`, worded for what is shown
     * (`sourceIs` `branch`), decided when the document loads (DIAGNOSTICS-1.1). Not
     * for one of the same tag (`<conditionalContent extend="$cc"/>`), which
     * is that component again. A name written in one branch only (`$cc.r`
     * of a `<conditionalContent>` with one case) is an error too: it names
     * that tag only while the branch is shown, and nothing otherwise. A
     * reference through other names (`$sec.r`,
     * `$g.r`) or the iterations of a repeat (`$outer[k].inner`) always
     * names the one written tag, and is decided as before, as are a
     * property of the container (`$cc.hidden`) or of a pick
     * (`$s[2].hidden`), which names nothing in the branches, a reference
     * with a part after the names that is not a name of the document (a
     * property, `$cc.r.hidden`, or an unknown name, `$cc.r.x.y`), which is
     * worded as for any value or name not found, and an index past the
     * picks (`$s[3].r` of a select of two, `doenet-w0181`), which names
     * nothing at all.
     */
    function branchSourceError(
        copy: SerializedComponent,
    ): TypeChangeAtLoadError | undefined {
        const writtenType = tagType(copy);
        if (
            writtenType === undefined ||
            writtenType === "group" ||
            !TAGS_MAKING_THEIR_CONTENT.has(writtenType) ||
            literalText(copy.attributes._copyInChildren) !== "true" ||
            copy.doenetAttributes?.forList !== undefined
        ) {
            return undefined;
        }
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        /**
         * Whether the component at `idx` is of a tag the DoenetML gives
         * other than `writtenType` (a `<conditionalContent>` for a
         * `<repeat>`), not that tag again (`<conditionalContent
         * extend="$cc"/>`).
         */
        const isOtherTag = (idx: number) => {
            const sourceType = referents.referentType(idx);
            return (
                sourceType !== undefined &&
                sourceType !== writtenType &&
                !componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: sourceType,
                    baseComponentType: writtenType,
                })
            );
        };
        const throughBranch = branchWalker(copy.componentIdx, isOtherTag);
        const path = ref.unresolvedPath ?? [];
        if (
            !path.every(
                (part: any) =>
                    part.name === "" ||
                    (typeof part.name === "string" && allNames.has(part.name)),
            )
        ) {
            // a property or an unknown name after the names (`$cc.r.hidden`,
            // `$cc.r.x.y`) is decided as before
            return undefined;
        }
        const branch = throughBranch(ref.nodeIdx, path, new Set())?.kind;
        if (!branch) {
            return undefined;
        }
        return {
            code: "doenet-e0071",
            args: {
                makes: isSelfMadeList(writtenType) ? "values" : "content",
                sourceIs: "branch",
                branch,
            },
        };
    }

    /**
     * The decision for one reference written as a tag. A tag that makes its
     * list of values itself (`isSelfMadeList`, a `<sequence>`) is made only
     * from one of its own type (`self`, `verdict`): what the rules for a
     * scalar tag find wrong with anything else, and a property (`$s.value`),
     * whose type the DoenetML does not give, is `doenet-e0071`, which says
     * so rather than suggesting the tag read it as a value, which it can't
     * (#2501). So is an entry of a list or of a property (`$s[1]`,
     * `$s.value[1]`), which is a value. What names nothing is left as found.
     */
    function decide(copy: SerializedComponent) {
        const throughBranch = branchSourceError(copy);
        if (throughBranch) {
            return throughBranch;
        }
        const decision = decideTag(copy);
        const writtenType = tagType(copy);
        if (
            writtenType === undefined ||
            !isSelfMadeList(writtenType) ||
            !isScalarTag(copy)
        ) {
            return decision;
        }
        if (decision === undefined) {
            return namesAProperty(copy) || namesAnEntry(copy)
                ? { code: "doenet-e0071", args: { makes: "values" } }
                : undefined;
        }
        if (
            decision === "allowed" ||
            MISSING_AT_LOAD_CODES.has(decision.code) ||
            decision.code === "doenet-e0093" ||
            decision.code === "doenet-e0094" ||
            decision.code === "doenet-e0095" ||
            decision.code === "doenet-e0005"
        ) {
            return decision;
        }
        return { code: "doenet-e0071", args: { makes: "values" } };
    }

    /**
     * Whether the reference `copy` is made from is a path of names alone,
     * the last of which names no component, so is a property (`$s.value`).
     */
    function namesAProperty(copy: SerializedComponent) {
        const ref = refOf(copy);
        const path = ref?.unresolvedPath ?? [];
        if (!ref || path.length === 0) {
            return false;
        }
        if (
            path.some(
                (part: any) =>
                    part.name === "" || (part.index ?? []).length > 0,
            )
        ) {
            return false;
        }
        const named = descendantsNamed(ref.nodeIdx, path);
        return named !== null && named.length === 0;
    }

    /**
     * Whether the reference `copy` is made from is one index into a list
     * (`$s[1]`, `$nl[$k]`) or into a property (`$s.value[1]`), so names an
     * entry, a value, whichever entry the index picks.
     */
    function namesAnEntry(copy: SerializedComponent) {
        const ref = refOf(copy);
        const path = ref?.unresolvedPath ?? [];
        if (!ref || path.length !== 1 || (path[0].index ?? []).length !== 1) {
            return false;
        }
        if (path[0].name === "") {
            const type = referents.referentType(ref.nodeIdx);
            return (
                type !== undefined &&
                allClasses[type]?.listEntryComponentType !== undefined
            );
        }
        const named = descendantsNamed(ref.nodeIdx, [
            { ...path[0], index: [] },
        ]);
        return named !== null && named.length === 0;
    }

    /**
     * The error for the scalar tag `writtenType` made from the property the
     * reference `copy` names (`<point extend="$n.value"/>`), as from a
     * component of the property's type (`propertyHolding`). A property of
     * several values written as a list of a count other than one is
     * `doenet-e0064` (LISTS-1.3); one of a count not decided, of a composite,
     * or whose type isn't decided, is left to run time, as is a composite
     * tag (`doenet-e0071`).
     */
    function propertyTagError(
        copy: SerializedComponent,
        writtenType: string,
    ): TypeChangeAtLoadError | undefined {
        if (isHolder(writtenType) || writtenType === "group") {
            return undefined;
        }
        const held = propertyHolding(copy);
        if (held.notOne?.reason === "count" && held.notOne.count === 0) {
            // none, as the DoenetML decides (`countOfPropertyAtLoad`: a
            // `<polygon>` written without `vertices`): no tag can be made,
            // as from an empty list written out (`authoredListCountError`)
            return {
                code: "doenet-e0064",
                args: {
                    reason: "count",
                    sourceType: held.notOneTag ?? "list",
                    part: "other",
                    count: 0,
                    holdsNothing: "true",
                    indexSelectsOne: "true",
                },
            };
        }
        if (held.notOne) {
            // a property of several values whose count the DoenetML
            // decides (`writtenListOfProperty`): a list of them (LISTS-1.3),
            // whose index reaches one (`$P.xs[1]`)
            return scalarError(held, writtenType, "list", false);
        }
        return held.unknown ? undefined : fixedTypeError(held, writtenType);
    }

    function decideTag(copy: SerializedComponent) {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        const isList = copy.doenetAttributes?.forList !== undefined;
        if (!isList && !isScalarTag(copy)) {
            return (
                groupSourceError(copy) ??
                ownKindError(copy) ??
                moduleTypeError(copy)
            );
        }
        const writtenType = isList ? undefined : tagType(copy);
        // The type of each entry of a list tag.
        const entryOfList = isList ? tagType(copy) : undefined;
        /** The decision for a tag made from `held`, of the composite `tag`. */
        function verdict(held: Holding, tag: string, direct: boolean) {
            if (!isList && isSelf(held, writtenType!)) {
                // one component of the tag's own type (`self`)
                return "allowed";
            }
            if (held.skip) {
                return undefined;
            }
            return (
                (isList
                    ? listError(held, entryOfList)
                    : scalarError(held, writtenType!, tag, direct)) ?? "allowed"
            );
        }

        /**
         * The indices of the components the names of `namePath` (the last
         * of which may have an index) name in the branches of `container`
         * (`visibleNamed`), or `undefined` when not known or none.
         */
        function namedInBranches(
            container: SerializedComponent,
            namePath: any[],
        ) {
            const { names, rest } = leadingNames(namePath, false);
            if (names.length === 0 || rest.length > 0) {
                return undefined;
            }
            const named = visibleNamed(container, names);
            if (!named || named.length === 0) {
                return undefined;
            }
            return named.map((n) => n.componentIdx);
        }

        const path = ref.unresolvedPath ?? [];
        const seen = new Set([copy.componentIdx]);
        trail = [];

        if (path.length === 0) {
            const added: (SerializedComponent | string)[][] = [];
            const holder = namedHolder(ref.nodeIdx, seen, added);
            if (!holder) {
                const node =
                    referents.componentsByIdx.get(ref.nodeIdx) ??
                    referents.copiesByCreatedIdx.get(ref.nodeIdx);
                if (
                    isList &&
                    node &&
                    entryOfList !== undefined &&
                    isAuthoredListType(node.componentType, componentInfoObjects)
                ) {
                    // A list tag made from a list of other entries
                    // (`<booleanList extend="$ml"/>`): each entry would be
                    // made from one of the other type, so the pair is
                    // decided as for one entry (REFERENCES-2.2, VALUES-1.4).
                    const sourceEntry =
                        allClasses[node.componentType]?.listEntryComponentType;
                    if (
                        sourceEntry === undefined ||
                        !allClasses[sourceEntry] ||
                        becomes(sourceEntry, entryOfList).allowed
                    ) {
                        return undefined;
                    }
                    return {
                        code: "doenet-e0065",
                        args: { sourceType: node.componentType },
                    };
                }
                if (!node || isList || node.componentType === "setup") {
                    return undefined;
                }
                if (node.componentType === "_placeholder") {
                    // The value of a `<repeatForSequence>`, of its `type`
                    const type = referents.referentType(ref.nodeIdx);
                    return type
                        ? fixedTypeError(
                              { types: new Set([type]) },
                              writtenType!,
                          )
                        : undefined;
                }
                if (
                    isAuthoredListType(node.componentType, componentInfoObjects)
                ) {
                    return authoredListCountError(node, writtenType!);
                }
                if (node.componentType === "_copy") {
                    const written = canonicalType(
                        literalText(node.attributes?._createComponentOfType),
                    );
                    const picks = written ? pickAttribute(written) : undefined;
                    if (
                        written &&
                        picks !== undefined &&
                        attributeOf(node, picks) !== undefined
                    ) {
                        // a chooser copy with a count of its own
                        // (`chooserCopyHolding`, `namedHolder`), decided as
                        // the chooser it is
                        return verdict(itemHolding(node, seen), written, true);
                    }
                }
                return fixedTypeError(itemHolding(node, seen), writtenType!);
            }
            const decision = verdict(
                withAdded(
                    asSelf(holder.componentType, () => holding(holder, seen)),
                    added,
                    seen,
                ),
                holder.componentType,
                true,
            );
            if (
                decision === "allowed" &&
                writtenType &&
                contains(holder, copy.componentIdx)
            ) {
                // The tag in what it is of, made from itself without end,
                // whether or not the part holding it is shown now
                // (`doenet-e0005`)
                return {
                    code: "doenet-e0005",
                    args: { componentType: writtenType },
                };
            }
            return decision;
        }

        // Names, the last of which may have one index (`$m2.s[1]`), or one
        // index alone (`$s[1]`), or one index into the picks of a select
        // or into a conditionalContent, and names (`$s[1].x`).
        const last = path[path.length - 1];
        const lastIndex = last.index ?? [];
        if (lastIndex.length > 1) {
            return undefined;
        }
        let nodeIdxs: number[];
        if (isIndexIntoPicks(path)) {
            // A name after an index into the picks of a `<select>`
            // (`$s[2].x`), or into a `<conditionalContent>` (`$cc[1].x`):
            // the components so named in each branch, which
            // `checkBranchName` has found every branch declares.
            const container = branchContainerAt(ref.nodeIdx, true);
            if (!container) {
                // A name after an index into the iterations of a repeat
                // (`$r[1].m`): what is so named in its template, which each
                // iteration makes, though none may be made yet.
                if (
                    !["repeat", "repeatForSequence"].includes(
                        referents.referentType(ref.nodeIdx) ?? "",
                    ) ||
                    lastIndex.length > 0 ||
                    path.length !== 2
                ) {
                    return undefined;
                }
                const named = descendantsNamed(ref.nodeIdx, path.slice(1));
                if (!named || named.length !== 1) {
                    return undefined;
                }
                const node = named[0];
                if (
                    isList ||
                    isComposite(node.componentType) ||
                    node.componentType === "setup"
                ) {
                    return undefined;
                }
                return fixedTypeError(itemHolding(node, seen), writtenType!);
            }
            // An index past the picks names nothing, whatever follows it
            // (a list tag made from it is empty, as below).
            const bounds = literalBounds(copy);
            if (bounds) {
                return isList ? undefined : bounds;
            }
            const named = namedInBranches(container, path.slice(1));
            if (!named) {
                return undefined;
            }
            nodeIdxs = named;
        } else if (path[0].name === "") {
            if (path.length !== 1) {
                return undefined;
            }
            nodeIdxs = [ref.nodeIdx];
        } else if (branchContainerAt(ref.nodeIdx)) {
            // A name in the branches of a container (`$x`, `$cc.x`): those
            // a reference from outside them sees, unless an index between
            // the names (`$h[2].x`) is past what each it indexes picks
            const bounds = literalBounds(copy);
            if (bounds) {
                return isList ? undefined : bounds;
            }
            const named = namedInBranches(
                branchContainerAt(ref.nodeIdx)!,
                path,
            );
            if (!named) {
                return undefined;
            }
            nodeIdxs = named;
        } else {
            const named = descendantsNamed(ref.nodeIdx, [
                ...path.slice(0, -1),
                { ...last, index: [] },
            ]);
            if (named && named.length === 0 && !isList) {
                // a property (`$n.value`, `$t.categories[1]`), of the type
                // its component declares or the DoenetML decides
                return propertyTagError(copy, writtenType!);
            }
            if (!named || named.length === 0) {
                return undefined;
            }
            nodeIdxs = named.map((n) => n.componentIdx);
        }

        if (lastIndex.length === 1) {
            // An index into a selector or a repeat each name names, which
            // is decided when it is for each.
            const instances = nodeIdxs.map((idx) =>
                indexedInstance(idx, lastIndex[0], seen),
            );
            if (instances[0] && "bounds" in instances[0]) {
                // Past the picks of each names nothing whatever happens at
                // run time. A list tag made from it is empty, which the run
                // time reports as it does an index past the entries of a
                // list.
                return isList ? undefined : pastEach(instances);
            }
            const helds: Holding[] = [];
            for (const instance of instances) {
                if (!instance || !("held" in instance)) {
                    return undefined;
                }
                helds.push(instance.held);
            }
            return verdict(
                eitherOf(helds),
                (instances[0] as { tag: string }).tag,
                false,
            );
        }

        // Each component the names can name (`$s.go` of a `<group
        // name="go">` in each option): a composite, as what it holds, or
        // another component, as itself.
        const helds: Holding[] = [];
        let tag: string | undefined;
        for (const idx of nodeIdxs) {
            const hitsBefore = seenHits;
            const added: (SerializedComponent | string)[][] = [];
            const holder = namedHolder(idx, seen, added);
            if (seenHits !== hitsBefore) {
                // what it holds holds itself (`doenet-e0005`)
                return undefined;
            }
            if (holder) {
                tag ??= holder.componentType;
                helds.push(
                    withAdded(
                        asSelf(holder.componentType, () =>
                            holding(holder, seen),
                        ),
                        added,
                        seen,
                    ),
                );
                continue;
            }
            const node =
                referents.componentsByIdx.get(idx) ??
                referents.copiesByCreatedIdx.get(idx);
            if (!node || node.componentType === "setup") {
                return undefined;
            }
            helds.push(itemHolding(node, seen));
        }
        const held = eitherOf(helds);
        if (
            tag === undefined &&
            !held.skip &&
            typesAs(held.types, isList ? entryOfList : writtenType).length <= 1
        ) {
            // Components that are not composites, of one type: whether the
            // tag can be made from that type is decided now
            // (`fixedTypeError`), and the value of the one named when the
            // document runs.
            return isList ? undefined : fixedTypeError(held, writtenType!);
        }
        return verdict(held, tag ?? held.notOneTag ?? "", true);
    }

    /**
     * What is written between the brackets of each index of the reference
     * of `component` (`$l[<integer extend="$cc"/>]`), in the path as
     * written, as `applySugar` and `documentReferents` read it.
     */
    function indexContents(component: SerializedComponent) {
        return (refOf(component)?.originalPath ?? []).flatMap((part: any) =>
            (part.index ?? []).map(
                (piece: any) =>
                    (piece.value ?? []) as (SerializedComponent | string)[],
            ),
        );
    }

    /** Each name written in the document. */
    const allNames = new Set<string>();
    function collectNames(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            for (const attrName of ["name", "_createComponentName"]) {
                const name = literalText(component.attributes?.[attrName]);
                if (name !== undefined) {
                    allNames.add(name);
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    collectNames([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    collectNames(attr.children);
                }
            }
            for (const value of indexContents(component)) {
                collectNames(value);
            }
            collectNames(component.children ?? []);
        }
    }

    /**
     * Whether what is left of the reference of `copy` for run time starts
     * with a property (`$g.nothing`) rather than a name: one no component
     * of the document has. A tag made from a composite is an error when
     * none of what it holds has that property (`missingPropertyError` in
     * `Copy.js`), but not when it is a name that the case now active does
     * not hold (`$cc.c`). An index before it (`$s[1].nothing`) is resolved
     * at run time, leaving the property first.
     */
    function pathStartsWithProperty(copy: SerializedComponent) {
        const ref = refOf(copy);
        let path: any[] = ref?.unresolvedPath ?? [];
        if (ref && ref.nodeIdx >= 0 && path.length > 0) {
            // The names of the document after a branch container
            // (`$x.nothing`, `$cc.h.x.nothing`; not `$cc.nothing`, a
            // property of the container), which the every-branch rule
            // has found every branch declares, are resolved at run time,
            // leaving what follows them first.
            const indexed = isIndexIntoPicks(path);
            const start = indexed ? 1 : 0;
            const first = path[start];
            if (
                typeof first?.name === "string" &&
                allNames.has(first.name) &&
                branchContainerAt(ref.nodeIdx, indexed)
            ) {
                const names = namesOf(path.slice(start));
                path = path.slice(
                    start + names.filter((name) => name !== INDEX).length,
                );
            }
        }
        const first = path.find((part) => part.name !== "");
        return (
            typeof first?.name === "string" &&
            first.name !== "" &&
            !allNames.has(first.name)
        );
    }

    /**
     * The error for a reference whose first step after the component it
     * names is a property that component's tag doesn't have (`$m.bogus` of a
     * `<math>`, `<group extend="$m.VALUE"/>`), when the DoenetML decides the
     * tag: a tag written in the document (plainly, or with `extend` or
     * `copy`), not a composite, whose class no attribute decides. It can
     * never name anything, whatever the document does, so it is an error at
     * load (DIAGNOSTICS-2.7, `doenet-e0106`), with the property in the case the tag has
     * it suggested (NAMES-1.1, DIAGNOSTICS-2.3). `undefined` otherwise, where what the
     * reference reaches is decided as the document runs, which reports a
     * property none of it has (`doenet-w0104` in `Copy.js`): a composite, a
     * repeat's value, or a name some component of the document has
     * (`$sec.t` of a `t` written elsewhere, looked up as a name first).
     */
    function propertyNotOnComponent(
        copy: SerializedComponent,
    ): TypeChangeAtLoadError | undefined {
        const ref = refOf(copy);
        const path: any[] = ref?.unresolvedPath ?? [];
        const propName = path[0]?.name;
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            typeof propName !== "string" ||
            propName === "" ||
            allNames.has(propName)
        ) {
            return undefined;
        }
        const node = referents.componentsByIdx.get(ref.nodeIdx);
        if (node === undefined) {
            return undefined;
        }
        let componentType: string | undefined;
        if (node.componentType === "_copy") {
            // a tag written with `extend` or `copy`, which makes that tag
            // (REFERENCES-1.1); a bare reference has none
            const written = (node.attributes?._createComponentOfType as any)
                ?.primitive?.value;
            componentType =
                written === undefined
                    ? undefined
                    : componentInfoObjects.componentTypeAsWritten(
                          String(written),
                      );
        } else if (!node.componentType.startsWith("_")) {
            componentType = node.componentType;
        }
        const componentClass =
            componentType === undefined
                ? undefined
                : (componentInfoObjects.allComponentClasses as any)[
                      componentType
                  ];
        if (
            !componentClass ||
            // a reference to a `<variantControl>` names nothing to show,
            // with a warning of its own (`doenet-w0199`), one diagnostic for
            // one cause (DIAGNOSTICS-2.4)
            componentType === "variantControl" ||
            isComposite(componentType!) ||
            componentClass.listEntryComponentType !== undefined ||
            componentClass.classForSerializedComponent !==
                (componentInfoObjects.allComponentClasses as any)._base
                    ?.classForSerializedComponent ||
            typeHasProperty({
                componentType: componentType!,
                propName,
                componentInfoObjects,
            }) ||
            // An alias the tag declares is read as the document runs even
            // when what it stands for is not public (`$v.value`, the alias
            // of a vector's `displacementCoords`): a false error is worse
            // than a missed one (DIAGNOSTICS-2.7).
            Object.hasOwn(
                componentInfoObjects.publicStateVariableInfo[componentType!]
                    ?.aliases ?? {},
                propName,
            )
        ) {
            return undefined;
        }
        const reference = doenetMLReferenceAsWritten(ref.originalPath, sources);
        const suggestion = referenceWithPropertyCase({
            reference,
            propName,
            componentTypes: [componentType!],
            componentInfoObjects,
        });
        return {
            code: "doenet-e0106",
            args: {
                componentType: componentType!,
                property: propName,
                ...suggestionArgs(suggestion),
            },
        };
    }

    /**
     * The error for a scalar tag made from the list the author writes
     * `list`, when the DoenetML decides that it does not hold one entry
     * (`listEntryCountAtLoad`), as the run time reports it
     * (`typeChangeStatus` in `Copy.js`); else `undefined`, left to run time.
     */
    function authoredListCountError(
        list: SerializedComponent,
        writtenType: string,
    ): TypeChangeAtLoadError | undefined {
        const entries = collections.countOf(list);
        if (entries?.kind !== "written" || entries.count === 1) {
            return undefined;
        }
        const entryType = collections.entryTagOf(list);
        if (
            entries.count > 0 &&
            entryType !== undefined &&
            !typeFits(entryType, writtenType)
        ) {
            return {
                code: "doenet-e0064",
                args: {
                    reason: "count",
                    sourceType: writtenComponentType(list),
                    part: "other",
                    count: entries.count,
                    holdsNothing: "false",
                    indexSelectsOne: "false",
                    itemsFit: "false",
                },
            };
        }
        return {
            code: "doenet-e0064",
            args: {
                reason: "count",
                // as written: `list` for a `<list>`
                sourceType: writtenComponentType(list),
                part: "other",
                count: entries.count,
                holdsNothing: entries.count === 0 ? "true" : "false",
                // An index selects an entry of a list.
                indexSelectsOne: "true",
            },
        };
    }

    /**
     * The attribute `copy` was written with: `extend`, `copy` or
     * `copyWithState`.
     */
    function howWritten(copy: SerializedComponent) {
        const extending: any = copy.extending ?? {};
        return "CopyAttribute" in extending
            ? "copy"
            : "CopyWithStateAttribute" in extending
              ? "copyWithState"
              : "extend";
    }

    /**
     * The error for a `<group>` made with `extend`, `copy` or
     * `copyWithState` from anything but a composite that holds one thing or
     * a group of things (REFERENCES-2.2, and the decision of November 24, 2026 on
     * Doenet/DoenetML#2670), decided by the tag as written:
     *
     * - from a collection (`<group extend="$r"/>` of a `<repeat>`, a list,
     *   a `<collect>`, a select of several, …; LISTS-1.3,
     *   `collectionTagAsWritten`): a collection keeps its kind, and a
     *   `<group>` of it would be neither the same component (REFERENCES-1.9) nor one
     *   of REFERENCES-2.2's pairs;
     * - from a component that is not a composite (a value such as a
     *   `<math>` or an input, an object such as a `<point>`, or a container
     *   such as a `<p>` or a `<section>`, or the value of a repeat whose
     *   `for` decides it, `$v`; `oneComponentTagAsWritten`): it is one
     *   component, not a group, and keeps its kind too;
     * - from a property or an entry of a list (`$m.value`, `$P.xs`,
     *   `$ml[1]`), or an item of a `<collect>`, `<sort>` or `<shuffle>`
     *   (`$s[2]`, REFERENCES-2.2), as the component or collection it gives,
     *   when the DoenetML decides its type (`valueSourceOf`).
     *
     * The message names the forms that work: `<group>$m</group>`, a group
     * holding it, and `<math extend="$m"/>`, the same component again. A
     * group made from a group (or a `<module>`, built on one), an iteration
     * or a pick (`$r[1]`), a tag that shows one thing (a
     * `<conditionalContent>`, a one-pick `<select>`), or another composite
     * (an `<intersection>`, a `<substitute>`) is left as it is, as are a
     * property of a composite or one whose type the DoenetML does not
     * decide, an entry of a selector or sampler, a part of a choosing tag
     * (`doenet-e0061`) and a component holding an error. The reference is followed through names
     * in what it names (`$cc.r`, `$sec.m`), also after one index into
     * picks, a shown case or iterations (`$s[1].r`, `$outer[1].m`), to a
     * property or an entry at the end (`$sec.m.value`, `$r[1].ml[1]`).
     */
    function groupSourceError(
        copy: SerializedComponent,
    ): TypeChangeAtLoadError | undefined {
        if (
            tagType(copy) !== "group" ||
            literalText(copy.attributes._copyInChildren) !== "true"
        ) {
            return undefined;
        }
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        const path = ref.unresolvedPath ?? [];
        const isName = (part: any) =>
            typeof part.name === "string" &&
            part.name !== "" &&
            (part.index ?? []).length === 0;
        /**
         * What the names `names` after the referent name: in each branch
         * of what it shows or picks (`$cc.m`), else written below it
         * (`$sec.m`); `undefined` for a path that isn't names alone or
         * one index into picks, a shown case or iterations followed by
         * names.
         */
        const namedBy = (
            names: any[],
            startIdx: number = ref.nodeIdx,
        ): SerializedComponent[] | null | undefined => {
            if (names.length === 0) {
                const node =
                    referents.componentsByIdx.get(startIdx) ??
                    referents.copiesByCreatedIdx.get(startIdx);
                return node ? [node] : undefined;
            }
            if (isIndexIntoPicks(names) && names.slice(1).every(isName)) {
                // Names after an index into the picks of a select, the
                // shown case of a conditionalContent (`$s[1].r`), or the
                // iterations of a repeat (`$outer[1].r`): what is so named
                // in each branch, or in the template, which each iteration
                // makes.
                const container = branchContainerAt(startIdx, true);
                return container
                    ? visibleNamed(
                          container,
                          names.slice(1).map((part: any) => part.name),
                      )
                    : ["repeat", "repeatForSequence"].includes(
                            referents.referentType(startIdx) ?? "",
                        )
                      ? descendantsNamed(startIdx, names.slice(1))
                      : undefined;
            }
            if (names.every(isName)) {
                const container = branchContainerAt(startIdx);
                return container
                    ? visibleNamed(
                          container,
                          names.map((part: any) => part.name),
                      )
                    : descendantsNamed(startIdx, names);
            }
            // Names, one of which has one index, followed by at least one
            // name (`$r[1].m` of a repeat `r` in a case, which the
            // reference reaches through the `<conditionalContent>`, so that
            // the path left is `r[1].m`; `$cc.r[1].m`): what the names up to
            // the index name, then what the names after it name in each of
            // those, as after an index into it (above).
            const at = names.findIndex(
                (part: any) => (part.index ?? []).length > 0,
            );
            const indexed = names[at];
            if (
                at < 0 ||
                !isName({ ...indexed, index: [] }) ||
                indexed.index.length !== 1 ||
                at === names.length - 1 ||
                !names.slice(at + 1).every(isName)
            ) {
                return undefined;
            }
            const holders = namedBy(
                [...names.slice(0, at), { ...indexed, index: [] }],
                startIdx,
            );
            if (!holders) {
                return holders;
            }
            const found: SerializedComponent[] = [];
            for (const holder of holders) {
                const inHolder = namedBy(
                    [
                        { name: "", index: indexed.index },
                        ...names.slice(at + 1),
                    ],
                    holder.componentIdx,
                );
                if (!inHolder) {
                    return inHolder;
                }
                found.push(...inHolder);
            }
            return found;
        };
        const named = namedBy(path);
        for (const node of named ?? []) {
            const sourceType = collections.tagOf(node);
            if (sourceType !== undefined) {
                return {
                    code: "doenet-e0065",
                    args: {
                        sourceType,
                        groupFrom: "collection",
                        how: howWritten(copy),
                    },
                };
            }
        }
        // One component, not a composite, in every place the reference may
        // name (each case of a `<conditionalContent>`): one tag, so that
        // the message can name it.
        const oneTypes = new Set(
            (named ?? []).map((node) => oneComponentTagAsWritten(node)),
        );
        const [sourceType] = oneTypes;
        if (oneTypes.size === 1 && sourceType !== undefined) {
            return {
                code: "doenet-e0065",
                args: { sourceType, groupFrom: "one", how: howWritten(copy) },
            };
        }
        // A chooser or sampler that picks one, whose type the DoenetML
        // decides, in every place the reference may name: it stands for
        // the one value it picks (CHOICES-1.8), so it is one component too
        // (Doenet/DoenetML#2676 item 4).
        const picks = (named ?? []).map((node) => onePickOf(node));
        const [pick] = picks;
        if (
            pick !== undefined &&
            picks.every(
                (other) =>
                    other?.chooser === pick.chooser &&
                    other?.sourceType === pick.sourceType,
            )
        ) {
            return {
                code: "doenet-e0065",
                args: { ...pick, groupFrom: "onePick", how: howWritten(copy) },
            };
        }
        if (named === null || (named !== undefined && named.length > 0)) {
            return undefined;
        }
        // A property or an entry of a list, as the component it is
        // (`valueSourceOf`).
        const valueSource = valueSourceOf(path, namedBy);
        return valueSource
            ? {
                  code: "doenet-e0065",
                  args: { ...valueSource, how: howWritten(copy) },
              }
            : undefined;
    }

    /**
     * What a reference that names no component, by the path `path` after
     * its referent, gives, when that is a property or an entry of a list
     * whose type the DoenetML decides (TYPES-1.1; the decision of November
     * 24, 2026 on Doenet/DoenetML#2670), with `namedBy` what names in the
     * path name (`groupSourceError`):
     *
     * - an entry of a list (`$ml[1]`, `$sec.ml[1]`): one component of the
     *   list's entry type (`groupFrom` `one`), and so is an item of a
     *   `<collect>`, `<sort>` or `<shuffle>` whose items are each one
     *   component of one type (`$s[2]`);
     * - a property of a component that isn't a composite (`$m.value`,
     *   `$P.x`, `$P.xs[1]`, `$sec.m.value`, `propertyTypesAtLoad.ts`): one
     *   component of its type, or, for a property of several values
     *   (`$P.xs`) or a list, a collection, named as the list tag that
     *   holds them (`<mathList>`).
     *
     * `undefined` otherwise: an index into anything but a list or one of
     * those (an iteration, a pick, a shown case, which hold what they
     * hold), an entry of a selector or sampler (a pick), a property of a
     * composite, one whose type the DoenetML does not decide, or a path
     * that names several things of different kinds.
     */
    function valueSourceOf(
        path: any[],
        namedBy: (names: any[]) => SerializedComponent[] | null | undefined,
    ): { sourceType: string; groupFrom: "one" | "collection" } | undefined {
        const last = path[path.length - 1];
        const lastIndex = last?.index ?? [];
        const before = path.slice(0, -1);
        if (!last || typeof last.name !== "string") {
            return undefined;
        }
        const agreed = (
            sources: (
                | { sourceType: string; groupFrom: "one" | "collection" }
                | undefined
            )[],
        ) => {
            const keys = new Set(
                sources.map((x) => x && `${x.groupFrom} ${x.sourceType}`),
            );
            return keys.size === 1 && sources[0] ? sources[0] : undefined;
        };
        if (last.name === "") {
            // `$ml[1]`: an entry of the list named
            if (before.length > 0 || lastIndex.length !== 1) {
                return undefined;
            }
            const node = namedBy([])?.[0];
            return node ? agreed([entrySource(node)]) : undefined;
        }
        const components = namedBy([...before, { ...last, index: [] }]);
        if (components === null || components === undefined) {
            return undefined;
        }
        if (components.length > 0) {
            // `$sec.ml[1]`: an entry of the list named in each place
            return lastIndex.length === 1
                ? agreed(components.map(entrySource))
                : undefined;
        }
        // a property of what the names before it name
        const owners = namedBy(before);
        if (!owners || owners.length === 0) {
            return undefined;
        }
        return agreed(
            owners.map((owner) => {
                const componentType = referents.referentType(
                    owner.componentIdx,
                );
                if (componentType === undefined || isComposite(componentType)) {
                    return undefined;
                }
                const property = properties.propertyTypeOf({
                    componentType,
                    node:
                        owner.componentType === "_placeholder"
                            ? undefined
                            : owner,
                    name: last.name,
                    numIndices: lastIndex.length,
                    index: literalIndexOf(lastIndex[0]),
                });
                if (!property || "undecided" in property) {
                    return undefined;
                }
                if (property.several) {
                    // named as the `<list>` that holds them
                    // (`<list extend="$P.xs"/>`, LISTS-1.8)
                    const listTag = `${property.type}List`;
                    return allClasses[listTag]?.listEntryComponentType ===
                        property.type
                        ? { sourceType: "list", groupFrom: "collection" }
                        : undefined;
                }
                return valueTypeSource(property.type);
            }),
        );
    }

    /**
     * What an entry of the list `node` is, as a source of a `<group>`
     * (`valueSourceOf`): one component of its entry type, or of the items'
     * tag for a `<collect>`, `<sort>` or `<shuffle>`. `undefined` for what
     * isn't a list, a selector or sampler (whose entries are picks), a list
     * whose entry type is not known, or one of those three holding a
     * `<group>` of several as an item or items not all known.
     */
    function entrySource(
        node: SerializedComponent,
    ): { sourceType: string; groupFrom: "one" } | undefined {
        const type = referents.referentType(node.componentIdx);
        if (type !== undefined && INDEX_PICKS_ONE_COMPONENT.has(type)) {
            // an item of a `<collect>`, `<sort>` or `<shuffle>`: one
            // component when every item is (not a `<group>` of several,
            // which is one item of content, LISTS-2.4), of the one tag they
            // all have, or of their one type (a number and a math)
            const found = collections.itemsOf(node);
            if (
                found.unknown ||
                found.items.length === 0 ||
                found.items.some((item) => item.kind !== "one")
            ) {
                return undefined;
            }
            const tags = new Set(found.items.map((item) => item.tag));
            const itemType =
                tags.size === 1 ? [...tags][0] : collections.itemTypeOf(node);
            const source =
                itemType === undefined ? undefined : valueTypeSource(itemType);
            return source?.groupFrom === "one"
                ? { ...source, groupFrom: "one" }
                : undefined;
        }
        const listClass = type === undefined ? undefined : allClasses[type];
        if (
            !listClass ||
            type!.startsWith("_") ||
            pickAttribute(type!) !== undefined ||
            listClass.listEntryComponentType === undefined
        ) {
            return undefined;
        }
        const entry =
            node.componentType === "_copy"
                ? listClass.listEntryTypeAttribute === undefined
                    ? listClass.listEntryComponentType
                    : undefined
                : entryType(node);
        const source = entry === undefined ? undefined : valueTypeSource(entry);
        return source?.groupFrom === "one"
            ? { ...source, groupFrom: "one" }
            : undefined;
    }

    /**
     * A value of the type `type`, as a source of a `<group>`: a list is a
     * collection, a component that is not a composite one component;
     * `undefined` for a composite or what is made for the document.
     */
    function valueTypeSource(
        type: string,
    ): { sourceType: string; groupFrom: "one" | "collection" } | undefined {
        if (
            type.startsWith("_") ||
            !allClasses[type] ||
            ["case", "else", "option"].includes(type)
        ) {
            return undefined;
        }
        if (allClasses[type].listEntryComponentType !== undefined) {
            // a value that is a list (a `<slider>`'s `items`), named as the
            // `<list>` that holds it
            return { sourceType: "list", groupFrom: "collection" };
        }
        return isComposite(type)
            ? undefined
            : { sourceType: type, groupFrom: "one" };
    }

    /** The index `piece` is written as, when it is a literal (`2`). */
    function literalIndexOf(piece: any): number | undefined {
        const value = piece?.value;
        return Array.isArray(value) &&
            value.length === 1 &&
            typeof value[0] === "string" &&
            /^\s*[1-9]\d*\s*$/.test(value[0])
            ? Number(value[0])
            : undefined;
    }

    /**
     * The tag of `node` as written, following a reference written as a tag
     * (`<math copy="$x"/>` is a `<math>`) or a bare reference (`$x`) to what
     * it names, or the value of a repeat (`$v`, `$r[1].v`) as its `for`
     * decides it (`referentType`), when that is one component that is not
     * a composite (see `groupSourceError`); otherwise `undefined`: a
     * composite, a list (a collection), anything else made for the
     * document (`_`), a repeat's value whose type its `for` does not
     * decide, a part of a choosing tag, a component holding an error, or a
     * reference whose target the DoenetML does not give (a property,
     * `$P.x`).
     */
    function oneComponentTagAsWritten(
        node: SerializedComponent,
        seen = new Set<number>(),
    ): string | undefined {
        if (seen.has(node.componentIdx)) {
            return undefined;
        }
        seen.add(node.componentIdx);
        let type: string | undefined = node.componentType;
        if (type === "_copy") {
            type = canonicalType(
                literalText(node.attributes?._createComponentOfType),
            );
            if (type === undefined) {
                const ref = refOf(node);
                const target =
                    ref &&
                    ref.nodeIdx >= 0 &&
                    (ref.unresolvedPath ?? []).length === 0
                        ? (referents.componentsByIdx.get(ref.nodeIdx) ??
                          referents.copiesByCreatedIdx.get(ref.nodeIdx))
                        : undefined;
                return target
                    ? oneComponentTagAsWritten(target, seen)
                    : undefined;
            }
        } else if (type === "_placeholder") {
            // `$v`, the value of a repeat: what its `for` makes it, when the
            // DoenetML decides that (REPEATS-2.1)
            type = referents.referentType(node.componentIdx);
        } else if (holdsError(node)) {
            return undefined;
        }
        if (
            type === undefined ||
            type.startsWith("_") ||
            !allClasses[type] ||
            isComposite(type) ||
            allClasses[type].listEntryComponentType !== undefined ||
            ["case", "else", "option"].includes(type)
        ) {
            return undefined;
        }
        return type;
    }

    /**
     * When `node` is a chooser or sampler other than a `<select>` (a
     * `<selectFromSequence>`, a `<selectRandomNumbers>`, a
     * `<sampleRandomNumbers>`, …) that picks one, whose entries' type the
     * DoenetML decides, its tag (`chooser`) and that type (`sourceType`):
     * it stands for the one value it picks (CHOICES-1.8), as a `<number>` does, so
     * a `<group>` made from it is one made from a component that isn't a
     * composite (REFERENCES-2.2, `groupSourceError`). How many it picks is written on
     * it, or, on a copy that doesn't say, on what it copies, as for
     * `collectionWritten`; so is its entries' type. `undefined` otherwise:
     * a `<select>`, whose pick is an option holding what it holds, one that
     * picks several or a number the DoenetML does not give, or one whose
     * type is a reference.
     */
    function onePickOf(
        node: SerializedComponent,
    ): { chooser: string; sourceType: string } | undefined {
        const found = chooserOf(node, new Set());
        return found?.picksOne &&
            found.sourceType !== undefined &&
            allClasses[found.sourceType]
            ? { chooser: found.chooser, sourceType: found.sourceType }
            : undefined;
    }

    /**
     * For `onePickOf`: the chooser or sampler other than a `<select>`
     * `node` is written as (`chooser`), whether it picks one (`picksOne`),
     * and its entries' type, if the DoenetML decides it (`sourceType`), each
     * read from what a copy copies when not written on it.
     */
    function chooserOf(
        node: SerializedComponent,
        seen: Set<number>,
    ): { chooser: string; picksOne: boolean; sourceType?: string } | undefined {
        if (seen.has(node.componentIdx)) {
            return undefined;
        }
        seen.add(node.componentIdx);
        const isCopy = node.componentType === "_copy";
        const chooser = isCopy
            ? canonicalType(
                  literalText(node.attributes?._createComponentOfType),
              )
            : node.componentType;
        if (
            chooser === undefined ||
            chooser === "select" ||
            pickAttribute(chooser) === undefined ||
            holdsError(node)
        ) {
            return undefined;
        }
        const ref = isCopy ? refOf(node) : undefined;
        const target =
            ref && ref.nodeIdx >= 0 && (ref.unresolvedPath ?? []).length === 0
                ? (referents.componentsByIdx.get(ref.nodeIdx) ??
                  referents.copiesByCreatedIdx.get(ref.nodeIdx))
                : undefined;
        // what it copies, when that is the same chooser
        const fromTarget = target && chooserOf(target, seen);
        const copied = fromTarget?.chooser === chooser ? fromTarget : undefined;
        // by the one definition of a one-shown-thing (CHOICES-1.8): its own
        // count written as a literal `1`, or, with none written, a copy's
        // source picks one
        const picksOne = isCopy
            ? copyPicksOne(node, collections.componentAt, componentInfoObjects)
            : isOnePickChooserWritten(node, componentInfoObjects);
        const typeAttributeName = allClasses[chooser]?.listEntryTypeAttribute;
        const sourceType: string | undefined =
            !isCopy ||
            (typeAttributeName !== undefined &&
                attributeOf(node, typeAttributeName) !== undefined)
                ? entryType({ ...node, componentType: chooser })
                : typeAttributeName === undefined
                  ? allClasses[chooser]?.listEntryComponentType
                  : copied?.sourceType;
        return { chooser, picksOne, sourceType };
    }

    /**
     * The error for a tag that makes its content itself
     * (`TAGS_MAKING_THEIR_CONTENT`: a `<repeat>`, a `<select>`, a
     * `<collect>`, a `<sort>`, …) made with `extend` or `copy` from
     * anything but the same tag (COPIES-2.4): `doenet-e0071`, however
     * the source is written, as for a property (`$n.value`), which the run
     * time reports (`typeChangeStatus` in `Copy.js`). Decided here for a
     * component the reference names with nothing left for run time
     * (`<repeat extend="$n"/>`), and for an index into one (`$r[1]`, an
     * iteration; `$l[2]`, an entry), which is an item, never the tag. A tag
     * that makes its list of values itself (`<sequence>`) is decided as a
     * scalar tag (`decide`). Left to run time, as for `moduleTypeError`: a
     * reference to anything made for the document (`_`), a part of a
     * choosing tag (`doenet-e0061`), a component holding an error, and an
     * extend writing attributes or children of a tag that makes its content,
     * which would change that content (`extendChangesContentErrors`).
     */
    function ownKindError(
        copy: SerializedComponent,
    ): TypeChangeAtLoadError | undefined {
        const writtenType = tagType(copy);
        if (
            writtenType === undefined ||
            writtenType === "group" ||
            literalText(copy.attributes._copyInChildren) !== "true" ||
            !TAGS_MAKING_THEIR_CONTENT.has(writtenType) ||
            !isComposite(writtenType) ||
            isSelfMadeList(writtenType)
        ) {
            return undefined;
        }
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        const path = ref.unresolvedPath ?? [];
        const sourceType = referents.referentType(ref.nodeIdx);
        if (sourceType === undefined || sourceType.startsWith("_")) {
            return undefined;
        }
        const indices = path[0]?.index ?? [];
        // An index after a `<conditionalContent>` or a one-pick `<select>`,
        // read here as one after what it shows (`[1]` before it,
        // `oneShownIndexAtLoad.ts`), reaches into what it shows (CHOICES-1.8)
        const intoShown = isShownIndex(indices[0]);
        if (
            path.length === 1 &&
            path[0].name === "" &&
            indices.length - (intoShown ? 1 : 0) === 1 &&
            // a copy of a `<select>`, which may pick one, is left to run
            // time
            (intoShown ||
                (sourceType !== "conditionalContent" &&
                    sourceType !== "select"))
        ) {
            // An index: an item or an entry of what it indexes, never the
            // tag (`<repeat extend="$cc[1]"/>` of a case holding a repeat is
            // its first iteration). An entry of a list is a value, as the
            // run time words it.
            return {
                code: "doenet-e0071",
                args: {
                    makes: "content",
                    sourceIs:
                        !intoShown &&
                        allClasses[sourceType]?.listEntryComponentType !==
                            undefined &&
                        !isComposite(sourceType)
                            ? "value"
                            : "other",
                },
            };
        }
        if (path.length > 0) {
            return undefined;
        }
        const node =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        if (
            !node ||
            sourceType === "setup" ||
            ["case", "else", "option"].includes(sourceType) ||
            holdsError(node) ||
            sourceType === writtenType ||
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: sourceType,
                baseComponentType: writtenType,
            })
        ) {
            return undefined;
        }
        const writesAnything =
            Object.keys(copy.attributes ?? {}).some(
                (name) => !name.startsWith("_") && name !== "name",
            ) ||
            (copy.children ?? []).some(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
        if (writesAnything && TAGS_MAKING_THEIR_CONTENT.has(sourceType)) {
            return undefined;
        }
        return {
            code: "doenet-e0071",
            args: { makes: "content", sourceIs: "other" },
        };
    }

    /**
     * The error for a `<module>` written as an extend or copy of a component
     * that is not a module (`<module extend="$q"/>` of a `<math>`), as the
     * run time reports it (`doenet-e0065`, `typeChangeStatus` in `Copy.js`),
     * where the reference names, with nothing left for run time, a component
     * written in the DoenetML. Left to run time are a reference to a
     * reference (`_copy`) and anything else made for the document (`_`), a
     * part of a choosing tag (`doenet-e0061`), an input, a component whose
     * reference reads a value of it (`readsImplicitProp`, as the responses
     * of an `<answer>`), a component holding an error, and a tag that makes its
     * content with attributes or children written on the extend, which
     * would change that content (`extendChangesContentErrors`), reported
     * first.
     */
    function moduleTypeError(
        copy: SerializedComponent,
    ): TypeChangeAtLoadError | undefined {
        const writtenType = tagType(copy);
        const moduleClass = allClasses.module;
        if (
            writtenType === undefined ||
            !(
                writtenType === "module" ||
                allClasses[writtenType]?.prototype instanceof moduleClass
            ) ||
            literalText(copy.attributes._copyInChildren) !== "true"
        ) {
            return undefined;
        }
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return undefined;
        }
        const node = referents.componentsByIdx.get(ref.nodeIdx);
        const sourceType = node?.componentType;
        if (
            sourceType === undefined ||
            sourceType.startsWith("_") ||
            !allClasses[sourceType] ||
            readsImplicitProp(sourceType, writtenType) ||
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: sourceType,
                baseComponentType: "_input",
            }) ||
            ["case", "else", "option"].includes(sourceType) ||
            // made an error itself when the document runs, if it cannot
            // show the error it holds (`<math><bogus/></math>`)
            holdsError(node) ||
            sourceType === writtenType ||
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: sourceType,
                baseComponentType: writtenType,
            })
        ) {
            return undefined;
        }
        const writesAnything =
            Object.keys(copy.attributes ?? {}).some(
                (name) => !name.startsWith("_") && name !== "name",
            ) ||
            (copy.children ?? []).some(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
        if (writesAnything && TAGS_MAKING_THEIR_CONTENT.has(sourceType)) {
            return undefined;
        }
        return { code: "doenet-e0065", args: { sourceType } };
    }

    /**
     * The name of the component the literal index `index` selects among
     * what each of `parts` holds, when it is the same in all of them, as
     * `$s[1].q` names it in place of `$s[1][1]` (`doenet-w0191`).
     */
    function sharedChildName(
        parts: { part: SerializedComponent }[],
        index: any,
    ): string | undefined {
        const value = index?.value;
        const k =
            Array.isArray(value) &&
            value.length === 1 &&
            typeof value[0] === "string" &&
            /^\s*[1-9]\d*\s*$/.test(value[0])
                ? Number(value[0])
                : undefined;
        if (k === undefined) {
            return undefined;
        }
        let shared: string | undefined;
        for (const { part } of parts) {
            const item = heldItems(part)[k - 1];
            const nameAttribute: any =
                typeof item === "object" ? item.attributes?.name : undefined;
            const name =
                typeof nameAttribute?.primitive?.value === "string"
                    ? nameAttribute.primitive.value
                    : literalText(nameAttribute);
            if (
                name === undefined ||
                name === "" ||
                name.startsWith("_") ||
                (shared !== undefined && name !== shared)
            ) {
                return undefined;
            }
            shared = name;
        }
        return shared;
    }

    /**
     * What one option or case `part` holds: its children but blank text and
     * its `<setup>`, where a `<group>` written as the one component stands
     * for what it holds, as an index or a property passes into it
     * (Doenet/DoenetML#2643 item 5).
     */
    function heldItems(part: SerializedComponent) {
        const held = (holder: SerializedComponent) =>
            withoutSugarGroup(holder.children ?? []).filter((child) =>
                typeof child === "string"
                    ? child.trim() !== ""
                    : child.componentType !== "setup" &&
                      child.componentType !== "_repeatSetup",
            );
        let items = held(part);
        while (
            items.length === 1 &&
            typeof items[0] === "object" &&
            items[0].componentType === "group"
        ) {
            items = held(items[0]);
        }
        return items;
    }

    /**
     * The reference a `<group>` written with `extend` or `copy`, or a bare
     * `$g`, is made from, as written (`$g`, `$sec.g`), when it is only
     * names; otherwise `undefined`.
     */
    function writtenReference(item: SerializedComponent) {
        const path: any[] | undefined = refOf(item)?.originalPath;
        if (
            !path ||
            path.length === 0 ||
            path.some(
                (part) =>
                    typeof part.name !== "string" ||
                    part.name === "" ||
                    (part.index ?? []).length > 0,
            )
        ) {
            return undefined;
        }
        return "$" + path.map((part) => part.name).join(".");
    }

    /**
     * What one option or case of a `<select>` or `<conditionalContent>`
     * holds, for `checkCollectionItems`: nothing, one component (its tag,
     * `undefined` when the DoenetML does not give it or it is itself a
     * composite, whose count is not read here), or several (`count`).
     * `null` when it holds a component in error, about which nothing more
     * is said.
     */
    function partItems(
        part: SerializedComponent,
    ):
        | { kind: "none" }
        | { kind: "one"; type?: string; component?: SerializedComponent }
        | { kind: "several"; count: number; byReference?: string }
        | null {
        const items = heldItems(part);
        if (
            items.some(
                (item) =>
                    typeof item === "object" && item.componentType === "_error",
            )
        ) {
            return null;
        }
        if (items.length === 0) {
            return { kind: "none" };
        }
        if (items.length > 1) {
            return { kind: "several", count: items.length };
        }
        const [item] = items;
        if (typeof item === "string") {
            return { kind: "one", type: "text" };
        }
        if (item.componentType === "_copy" && declaredType(item) === "group") {
            // A `<group>` written with `extend` or `copy`, or a bare `$g` of
            // a group, holds what its source holds (and, written as a tag,
            // what is written in it), read through the source, as a
            // `<group>` written here is read through, so it is decided from
            // the DoenetML in every variant (DIAGNOSTICS-1.1, Doenet/DoenetML#2654
            // item 6).
            const holding = itemHolding(item, new Set());
            const count = holding.skip ? undefined : countOf(holding, true);
            if (count === 0) {
                return { kind: "none" };
            }
            if (count !== undefined && count > 1) {
                return {
                    kind: "several",
                    count,
                    byReference: writtenReference(item),
                };
            }
            const [type] = holding.types;
            return {
                kind: "one",
                type:
                    count === 1 &&
                    holding.types.size === 1 &&
                    holding.unknown === undefined &&
                    !isHolder(type)
                        ? type
                        : undefined,
            };
        }
        // A reference as the one component (`<option>$m</option>`) counts
        // as what it names, when that is one component whose tag the
        // DoenetML gives (`declaredType`; #2548 item 4).
        const type = declaredType(item);
        return {
            kind: "one",
            type: type === undefined || isHolder(type) ? undefined : type,
        };
    }

    /**
     * An index after a `<select>` or `<conditionalContent>` (`$s[1]`,
     * `$s[1][2]`) when some options or cases hold nothing and others hold
     * something: it names nothing in the ones holding nothing, and what is
     * reported there (`doenet-w0188`, `doenet-w0100`, by
     * `reportChildIndex` in `refResolutionDependencies.ts`) is which is
     * picked or shown now, a value or a random pick: an info, as after a
     * `<conditionalContent>` with an empty `<else>` (`emptyInSome`, DIAGNOSTICS-2.2,
     * DIAGNOSTICS-1.1). An option or case holding a `<select>` (of one) or a
     * `<conditionalContent>` written in it holds what that one's options or
     * cases hold (`mayHold`). When every one holds nothing, or only text, it
     * names nothing in every variant, which the DoenetML decides: a warning,
     * as before.
     */
    function checkEmptyParts(copy: SerializedComponent) {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return;
        }
        const [first] = ref.unresolvedPath ?? [];
        if (!first || first.name !== "" || !(first.index?.length >= 1)) {
            return;
        }
        const container = branchContainerAt(ref.nodeIdx, true);
        if (!container) {
            return;
        }
        const held = mayHoldOfParts(container, branchKind(container, true)!);
        if (held?.empty && held.something) {
            copy.doenetAttributes = {
                ...copy.doenetAttributes,
                emptyInSome: true,
            };
        }
    }

    /**
     * Whether some of the options or cases (`kind`) of `container` hold
     * nothing (`empty`), and whether some hold something other than text
     * (`something`), as `mayHold` gives each. `null` when one holds a
     * component in error, or there are none.
     */
    function mayHoldOfParts(
        container: SerializedComponent,
        kind: "case" | "option",
    ): { empty: boolean; something: boolean } | null {
        const parts = partsOf(container, kind);
        if (!parts || parts.length === 0) {
            return null;
        }
        const held = parts.map(({ part }) => mayHold(part));
        if (held.some((h) => h === null)) {
            return null;
        }
        return {
            empty: held.some((h) => h!.empty),
            something: held.some((h) => h!.something),
        };
    }

    /**
     * Whether the option or case `part` may hold nothing (`empty`), and
     * whether it may hold something other than text (`something`): past a
     * `<select>` of one or a `<conditionalContent>` written as the one
     * component it holds, from that one's options or cases
     * (`<option><select>…<option><group/></option>…</select></option>`).
     */
    function mayHold(
        part: SerializedComponent,
    ): { empty: boolean; something: boolean } | null {
        const h = partItems(part);
        if (h === null) {
            return null;
        }
        if (h.kind === "none") {
            return { empty: true, something: false };
        }
        if (h.kind === "one" && h.type === undefined) {
            const [item] = heldItems(part);
            const kind =
                typeof item === "object" ? branchKind(item) : undefined;
            if (kind !== undefined) {
                return mayHoldOfParts(item as SerializedComponent, kind);
            }
        }
        return {
            empty: false,
            something: h.kind === "several" || h.type !== "text",
        };
    }

    /**
     * The load-time checks of what a property or an index after a
     * `<select>` or `<conditionalContent>` reaches in its options or cases,
     * decided from the DoenetML over every one of them, not from what is
     * picked or shown now (DIAGNOSTICS-1.1):
     *
     * - when some hold one component and others several, an index or a
     *   property after it (`$s[1][2]`, `$s.x`, `$s[1].x`) passes into the
     *   ones holding one, and is read from each component of the others,
     *   so what it means depends on the pick or the case (#2520 item 1):
     *   `doenet-w0191`, naming those holding several. Also when every one
     *   holds several: an index or a property after a wrapper of several
     *   names nothing (NAMES-1.3, LISTS-2.4), which the DoenetML decides
     *   here, so it is a warning, whether or not one is picked or shown
     *   (`severalAtLoad`, read by `wrapperOfSeveralDiagnostics` in
     *   `Copy.js` and `reportChildIndex` in `refResolutionDependencies.ts`).
     *   A `<group>` written as the one component stands for what it holds;
     * - when each holds one component, and some of their types have a
     *   property and others lack it (`$cc.x` of a `<math>` case and a
     *   `<text>` `<else>`), it is a warning, and each component lacking it
     *   gives a blank (`blankWhereNoProperty`, LISTS-2.4, #2452). A
     *   property none of them has stays `doenet-w0104`, at run time.
     *
     * Not decided when a part holds a component whose type, or count, the
     * DoenetML does not give (a reference to a composite, a nested
     * `<select>`). A property the container has itself (`$s.hide`), or the
     * pick has (`$s[1].hide`), is its own, and not checked.
     */
    function checkCollectionItems(copy: SerializedComponent) {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return;
        }
        const path: any[] = ref.unresolvedPath ?? [];
        const [first] = path;
        if (!first) {
            return;
        }
        let kind: "index" | "property";
        let property: string | undefined;
        const firstIndex = first.index ?? [];
        if (first.name === "") {
            const next = path[1];
            if (firstIndex.length >= 2) {
                kind = "index";
            } else if (
                firstIndex.length === 1 &&
                typeof next?.name === "string" &&
                next.name !== "" &&
                !allNames.has(next.name)
            ) {
                kind = "property";
                property = next.name;
            } else {
                return;
            }
        } else if (
            typeof first.name === "string" &&
            !allNames.has(first.name)
        ) {
            kind = "property";
            property = first.name;
        } else {
            return;
        }
        const container = branchContainerAt(ref.nodeIdx, true);
        if (!container) {
            return;
        }
        if (
            kind === "property" &&
            typeHasProperty({
                componentType:
                    first.name === "" ? "group" : container.componentType,
                propName: property!,
                componentInfoObjects,
            })
        ) {
            // the container's own (`$s.hide`), or the pick's (`$s[1].hide`)
            return;
        }
        if (kind === "property" && ownSettingOfWrapper(property)) {
            // a setting every component has, which a pick or a case holding
            // several keeps as its own (`ownSettingOfWrapper`), and one
            // holding one passes to what it holds
            return;
        }
        const branch = branchKind(container, true)!;
        const parts = partsOf(container, branch);
        if (!parts || parts.length === 0) {
            return;
        }
        const containerName = literalText(container.attributes?.name);
        const hasName =
            containerName !== undefined &&
            containerName !== "" &&
            !containerName.startsWith("_");
        const containerText = hasName ? containerName : container.componentType;

        const held = parts.map(({ part }) => partItems(part));
        if (held.some((h) => h === null)) {
            return;
        }
        const several: { ordinal: number; isElse: boolean }[] = [];
        let anyOne = false;
        let caseOrdinal = 0;
        for (const [ind, h] of held.entries()) {
            const isElse = branch === "case" && parts[ind].isElse;
            if (!isElse) {
                caseOrdinal++;
            }
            if (h!.kind === "several") {
                several.push({ ordinal: caseOrdinal, isElse });
            } else if (h!.kind === "one") {
                if (h!.type === undefined) {
                    // a reference to a composite, or a composite, may hold
                    // one component or several
                    return;
                }
                anyOne = true;
            }
        }
        if (several.length > 0) {
            // An index or a property after a wrapper of several names
            // nothing (NAMES-1.3, LISTS-2.4: `doenet-w0188` or
            // `doenet-w0193` at run time). Decided here when every option or
            // case holds several, so it is not reported again there; when
            // only some do, what is reported there is which is picked or
            // shown now, an info (DIAGNOSTICS-2.2, DIAGNOSTICS-1.1; Doenet/DoenetML#2643 items
            // 4 and 5).
            copy.doenetAttributes = {
                ...copy.doenetAttributes,
                severalAtLoad: anyOne ? "some" : "every",
            };
            const withElse = several.some((s) => s.isElse);
            const byReference = held.find(
                (h) => h!.kind === "several" && h!.byReference !== undefined,
            ) as { byReference: string } | undefined;
            // The suggestion names `P` after the select or conditional
            // (`$s.P.x`), or after its index (`$s[1].P.x`, the only form
            // after a select that picks several, LISTS-2.3).
            collectionItemWarnings.push({
                copy,
                kind,
                code: "doenet-w0191",
                childName:
                    kind === "index" && !anyOne
                        ? sharedChildName(parts, firstIndex[1])
                        : undefined,
                args: {
                    what: kind,
                    branch,
                    ordinals: several
                        .filter((s) => !s.isElse)
                        .map((s) => String(s.ordinal)),
                    withElse: withElse ? "true" : "false",
                    container: containerText,
                    hasName: hasName ? "true" : "false",
                    // A group holding several made from a reference
                    // (`<group extend="$g"/>`, `$g`): a name inside `g` is
                    // the copy's own (NAMES-1.4), so the advice names the group
                    // too (`$s.h.P.x`)
                    source: byReference?.byReference ?? "",
                },
            });
            return;
        }
        if (kind !== "property") {
            return;
        }
        const ones = held.filter(
            (h): h is { kind: "one"; type: string } => h!.kind === "one",
        );
        const lacking = ones.find(
            (h) =>
                !typeHasProperty({
                    componentType: h.type,
                    propName: property!,
                    componentInfoObjects,
                }),
        );
        const having = ones.filter((h) =>
            typeHasProperty({
                componentType: h.type,
                propName: property!,
                componentInfoObjects,
            }),
        );
        if (!lacking || having.length === 0) {
            // every one has it, or none has it (`doenet-w0104`, at run time)
            return;
        }
        collectionItemWarnings.push({
            copy,
            kind,
            code: "doenet-w0192",
            args: {
                property: property!,
                lackingType: lacking.type,
                container: containerText,
                hasName: hasName ? "true" : "false",
                branch,
            },
        });
        copy.doenetAttributes = {
            ...copy.doenetAttributes,
            blankWhereNoProperty: true,
        };
    }

    /**
     * The `<conditionalContent>`s or one-pick `<select>`s an index of the
     * reference of `copy` comes right after, for `checkIndexIntoBranches`:
     * the one container read as `[1]` before the index when the resolver
     * stopped at it (`oneShownIndexAtLoad.ts`), or the containers that names
     * it left unresolved name, the last name with the index: one through a
     * copy (`$m2.s[1]` of a `<module name="m2" extend="$m"/>`), or one in
     * each branch or item the names pass through (`$s.cc[1]` of a one-pick
     * select, `$outer.cc[1]`, `$s[2].cc[1]` of a select of several,
     * `$r[1].cc[1]`), all of which the index may reach (CHOICES-1.5). `realIndices`
     * is how many indices the author wrote there, and `whole` whether
     * nothing follows them. `undefined` for any other reference.
     */
    function indexIntoBranchesOf(copy: SerializedComponent):
        | {
              containers: SerializedComponent[];
              realIndices: number;
              whole: boolean;
          }
        | undefined {
        const ref = refOf(copy);
        const path: any[] = ref?.unresolvedPath ?? [];
        if (!ref || ref.nodeIdx < 0 || path.length === 0) {
            return undefined;
        }
        const start =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        let names = path;
        const [first] = path;
        if (first.name === "") {
            if (isShownIndex(first.index?.[0])) {
                if ((first.index?.length ?? 0) < 2) {
                    return undefined;
                }
                const container = branchContainerAt(ref.nodeIdx);
                return container
                    ? {
                          containers: [container],
                          realIndices: first.index.length - 1,
                          whole: path.length === 1,
                      }
                    : undefined;
            }
            // an index into the items of a repeat or the picks of a select
            // of several, then names (`$r[1].cc[1]`, `$s[2].cc[1]`)
            if (
                path.length < 2 ||
                (first.index?.length ?? 0) !== 1 ||
                !start ||
                !(
                    start.componentType === "repeat" ||
                    start.componentType === "repeatForSequence" ||
                    (start.componentType === "select" &&
                        !start.doenetAttributes?.onePick)
                )
            ) {
                return undefined;
            }
            names = path.slice(1);
        }
        const at = names.findIndex((part) => (part.index ?? []).length > 0);
        if (at < 0 || names.slice(0, at + 1).some((part) => !part.name)) {
            return undefined;
        }
        const lookup = [...names.slice(0, at), { ...names[at], index: [] }];
        if (!start) {
            return undefined;
        }
        // After a pick of a select of several (`names !== path`), the names
        // are looked up in each of its options, as in each case or option
        // of a container that shows one; after an item of a repeat, in the
        // repeat.
        const named = reachedInEach(
            start,
            lookup,
            names === path
                ? branchKind(start)
                : start.componentType === "select"
                  ? "option"
                  : undefined,
        );
        if (!named || named.length === 0) {
            return undefined;
        }
        const [firstNamed] = named;
        if (
            named.some(
                (node) =>
                    node.componentType !== firstNamed.componentType ||
                    (node.componentType !== "conditionalContent" &&
                        !node.doenetAttributes?.onePick),
            )
        ) {
            return undefined;
        }
        return {
            containers: named,
            realIndices: names[at].index.length,
            whole: at === names.length - 1,
        };
    }

    /**
     * The components the names `lookup` reach from `node`, for
     * `indexIntoBranchesOf`, as the run time looks them up: in each case or
     * option of `node` when it has them (`kind`), and of each
     * `<conditionalContent>` or one-pick `<select>` a name before the last
     * names (`$outer.s.cc[1]`), counting a case or option once however
     * often it is copied (two `<option copy="$o"/>`); otherwise the one
     * component written with the name in what is looked in
     * (`descendantsNamedIn`). `undefined` when one looked in holds other
     * than one so named (none, which the every-branch rule reports,
     * `checkBranchName`, or several), or that is not known from the
     * DoenetML, as when a case or option copies one it is in (`onPath`, the
     * containers looked in on the way), a cycle the run time reports.
     */
    function reachedInEach(
        node: SerializedComponent,
        lookup: any[],
        kind: "case" | "option" | undefined,
        onPath: Set<number> = new Set(),
    ): SerializedComponent[] | undefined {
        if (kind) {
            if (onPath.has(node.componentIdx)) {
                return undefined;
            }
            onPath = new Set(onPath).add(node.componentIdx);
            const parts = partsOf(node, kind);
            if (!parts) {
                return undefined;
            }
            const counted = new Set<number>();
            const reached: SerializedComponent[] = [];
            for (const { part } of parts) {
                if (counted.has(part.componentIdx)) {
                    continue;
                }
                counted.add(part.componentIdx);
                const inPart = reachedInEach(part, lookup, undefined, onPath);
                if (!inPart) {
                    return undefined;
                }
                reached.push(...inPart);
            }
            return [...new Set(reached)];
        }
        if (lookup.length === 0) {
            return [node];
        }
        const named = descendantsNamedIn(node, lookup.slice(0, 1));
        if (!named || named.length === 0) {
            return undefined;
        }
        if (named.length > 1) {
            // several in the cases or options of one container that shows
            // one written in `node` without the name (`<select>` in a case,
            // `$outer.cc[1]`), whose names are seen from outside it
            const holder = branchHolderOf(node.children ?? [], named);
            return holder
                ? reachedInEach(holder, lookup, branchKind(holder), onPath)
                : undefined;
        }
        const [next] = named;
        return reachedInEach(
            next,
            lookup.slice(1),
            lookup.length > 1 ? branchKind(next) : undefined,
        );
    }

    /**
     * The `<conditionalContent>` or one-pick `<select>` among `components`,
     * or in a component among them that is not a repeat or a select or
     * option (whose names are not seen from outside), that holds each of
     * `named`, for `reachedInEach`, or `undefined` if there is none.
     */
    function branchHolderOf(
        components: (SerializedComponent | string)[],
        named: SerializedComponent[],
    ): SerializedComponent | undefined {
        for (const component of components) {
            if (
                typeof component !== "object" ||
                !named.every((node) => contains(component, node.componentIdx))
            ) {
                continue;
            }
            if (branchKind(component)) {
                return component;
            }
            if (
                component.componentType === "repeat" ||
                component.componentType === "repeatForSequence" ||
                component.componentType === "select" ||
                component.componentType === "option" ||
                component.componentType === "_copy"
            ) {
                return undefined;
            }
            return branchHolderOf(component.children ?? [], named);
        }
        return undefined;
    }

    /**
     * An index right after a `<conditionalContent>` or a `<select>` that
     * picks one reaches into what the case or pick shown holds (CHOICES-1.8, read
     * as `[1]` before it here, `oneShownIndexAtLoad.ts`). It means one thing
     * whatever is shown only when every case or option holds at most one
     * component, all of one type: otherwise it is an error at the reference,
     * decided from every case or option (CHOICES-1.5, DIAGNOSTICS-1.1): `doenet-e0095`, in
     * the reference's place, bare (`branchNameWarnings`) or written as a tag
     * (`typeChangeAtLoad`). A case or option holding a component whose type
     * or count the DoenetML does not give is left to run time. Returns
     * whether it was decided here.
     *
     * When it qualifies, a scalar tag made from it is typed here as made
     * from an entry of what each holds, when that is a list or a math.
     */
    function checkIndexIntoBranches(copy: SerializedComponent) {
        const found = indexIntoBranchesOf(copy);
        if (!found) {
            return false;
        }
        const { containers, realIndices, whole } = found;
        // What each container's cases or options hold; the index may reach
        // into any of them.
        const branch = branchKind(containers[0]);
        if (!branch) {
            return false;
        }
        // the first container with a branch of several, which the message
        // names, with its cases or options that hold several
        let severalIn: SerializedComponent | undefined;
        let several: { ordinal: number; isElse: boolean }[] = [];
        // the reference a group holding several is made from, in an option
        // or case of `severalIn` (`$g` of `<group extend="$g"/>`)
        let byReference: string | undefined;
        const types: string[] = [];
        for (const container of containers) {
            if (branchKind(container) !== branch) {
                return false;
            }
            const parts = partsOf(container, branch);
            if (!parts || parts.length === 0) {
                return false;
            }
            const held = parts.map(({ part }) => partItems(part));
            if (
                held.some(
                    (h) =>
                        h === null ||
                        (h.kind === "one" && h.type === undefined),
                )
            ) {
                return false;
            }
            const severalHere: { ordinal: number; isElse: boolean }[] = [];
            let byReferenceHere: string | undefined;
            let caseOrdinal = 0;
            for (const [ind, h] of held.entries()) {
                const isElse = branch === "case" && parts[ind].isElse;
                if (!isElse) {
                    caseOrdinal++;
                }
                if (h!.kind === "several") {
                    severalHere.push({ ordinal: caseOrdinal, isElse });
                    byReferenceHere ??= h!.byReference;
                } else if (h!.kind === "one" && !types.includes(h!.type!)) {
                    types.push(h!.type!);
                }
            }
            if (!severalIn && severalHere.length > 0) {
                severalIn = container;
                several = severalHere;
                byReference = byReferenceHere;
            }
        }
        const container = severalIn ?? containers[0];
        const containerName = literalText(container.attributes?.name);
        const hasName =
            containerName !== undefined &&
            containerName !== "" &&
            !containerName.startsWith("_");
        const common = {
            branch,
            container: hasName ? containerName : container.componentType,
            hasName: hasName ? "true" : "false",
        };
        let issue: TypeChangeAtLoadError | undefined;
        if (several.length > 0) {
            issue = {
                code: "doenet-e0095",
                args: {
                    ...common,
                    reason: "several",
                    ordinals: several
                        .filter((s) => !s.isElse)
                        .map((s) => String(s.ordinal)) as any,
                    withElse: several.some((s) => s.isElse) ? "true" : "false",
                    // A name given inside the group it is made from is
                    // private to the copy (NAMES-1.4), so the advice is to
                    // name the group in each (`$s.h.P`)
                    byReference: byReference === undefined ? "false" : "true",
                    source: byReference ?? "",
                },
            };
        } else if (typesAs(new Set(types), undefined).length > 1) {
            issue = {
                code: "doenet-e0095",
                args: {
                    ...common,
                    reason: "types",
                    // a typed list is written `<list>` (the parser rewrites
                    // a typed list tag to one)
                    firstType: tagOfListType(types[0]),
                    secondType: tagOfListType(types[1]),
                    ordinals: [] as any,
                    withElse: "false",
                },
            };
        }
        if (issue) {
            if (isTag(copy)) {
                copy.doenetAttributes = {
                    ...copy.doenetAttributes,
                    typeChangeAtLoad: issue,
                };
            } else {
                branchNameWarnings.push({ copy, ...issue } as any);
            }
            return true;
        }
        // Every one holds one component of one type, or nothing: a scalar
        // tag made from one index into it (`$cc[2]`) is made from an entry
        // of that type, decided here when it is a list's or a math's.
        if (
            types.length === 1 &&
            realIndices === 1 &&
            whole &&
            isScalarTag(copy)
        ) {
            const [type] = types;
            const entry =
                allClasses[type]?.listEntryComponentType ??
                (type === "math" ? "math" : undefined);
            const writtenType = tagType(copy);
            if (entry !== undefined && writtenType !== undefined) {
                const error = fixedTypeError(
                    { types: new Set([entry]) },
                    writtenType,
                );
                copy.doenetAttributes = {
                    ...copy.doenetAttributes,
                    typeChangeAtLoad: error ?? "allowed",
                };
                return true;
            }
        }
        return false;
    }

    /**
     * An index into a `<select>` written with no options (`$s[1]`, bare or
     * on a tag) names nothing whatever the variant, as nothing can give it
     * an option: an error at load, at the reference (`doenet-e0103`, DIAGNOSTICS-2.7,
     * #2745 item 6). It was the info `doenet-i0054` on a tag ("names
     * nothing now") and a late `doenet-w0181` bare. A select written with
     * `copy` or `extend`, or with anything in it, is not decided here.
     * Returns whether it was decided here.
     */
    function checkIndexIntoSelectOfNone(copy: SerializedComponent) {
        const ref = refOf(copy);
        if (!ref || ref.nodeIdx < 0) {
            return false;
        }
        const [first] = ref.unresolvedPath ?? [];
        if (first?.name !== "" || (first.index ?? []).length === 0) {
            return false;
        }
        const select = referents.componentsByIdx.get(ref.nodeIdx);
        if (
            select?.componentType !== "select" ||
            select.extending !== undefined ||
            (select.children ?? []).some(
                (child) => typeof child === "object" || child.trim() !== "",
            )
        ) {
            return false;
        }
        const selectName = literalText(select.attributes?.name);
        const issue: TypeChangeAtLoadError = {
            code: "doenet-e0103",
            args: {
                hasName:
                    selectName !== undefined &&
                    selectName !== "" &&
                    !selectName.startsWith("_")
                        ? "true"
                        : "false",
                name: selectName ?? "",
            },
        };
        if (isTag(copy)) {
            copy.doenetAttributes = {
                ...copy.doenetAttributes,
                typeChangeAtLoad: issue,
            };
        } else {
            branchNameWarnings.push({ copy, ...issue } as any);
        }
        return true;
    }

    function visit(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            if (
                isAuthoredListType(
                    component.componentType,
                    componentInfoObjects,
                ) &&
                collections.countOf(component)?.kind === "byValue"
            ) {
                // How many entries it holds is decided by a value, so a tag
                // made from it is missing, with an info, while it does not
                // hold one (`typeChangeStatus` in `Copy.js`, DIAGNOSTICS-2.2).
                component.doenetAttributes = {
                    ...component.doenetAttributes,
                    entryCountByValue: true,
                };
            }
            if (
                component.componentType === "_copy" &&
                component.doenetAttributes?.typeChangeAtLoad?.code ===
                    "doenet-w0200"
            ) {
                // a name or a property after a collection, decided already
                // (LISTS-2.3, `namesAfterCollectionsAtLoad.ts`)
            } else if (
                component.componentType === "_copy" &&
                (checkIndexIntoSelectOfNone(component) ||
                    checkIndexIntoBranches(component) ||
                    checkBranchName(component))
            ) {
                // decided by the every-branch rule
            } else if (component.componentType === "_copy") {
                const read = branchReadOf(component);
                if (read) {
                    branchReads.set(component, read);
                }
                const decision = decide(component);
                if (decision !== undefined) {
                    component.doenetAttributes = {
                        ...component.doenetAttributes,
                        typeChangeAtLoad: decision,
                    };
                }
                if (pathStartsWithProperty(component)) {
                    component.doenetAttributes = {
                        ...component.doenetAttributes,
                        pathStartsWithProperty: true,
                    };
                }
                const current = component.doenetAttributes?.typeChangeAtLoad;
                const notOnComponent =
                    current === undefined || current === "allowed"
                        ? propertyNotOnComponent(component)
                        : undefined;
                if (notOnComponent) {
                    component.doenetAttributes = {
                        ...component.doenetAttributes,
                        typeChangeAtLoad: notOnComponent,
                    };
                }
                const mark = component.doenetAttributes?.typeChangeAtLoad;
                if (mark === undefined || mark === "allowed") {
                    checkCollectionItems(component);
                    checkEmptyParts(component);
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children);
                }
            }
            for (const value of indexContents(component)) {
                visit(value);
            }
            visit(component.children ?? []);
        }
    }

    // A name or a property after a collection names nothing (LISTS-2.3), decided
    // first, with the every-branch rule below for a name in branches, so
    // that the checks below leave a reference decided there as it is.
    const nameAfterCollectionDiagnostics = checkNamesAfterCollectionsAtLoad({
        serializedComponents,
        componentInfoObjects,
        sources,
        branches: {
            containerAt: (idx, indexed) => branchContainerAt(idx, indexed),
            declares: (container, names, indexed) => {
                const declared = branchDeclaration(
                    container,
                    names,
                    new Set(),
                    indexed,
                );
                // Collections of item types that differ are each a
                // collection: a property after them is of each, compared by
                // their tags (`branchNameOf`), as for collections of one
                // item type (CHOICES-1.5).
                return declared.status === "types" && declared.itemTypes
                    ? "ok"
                    : declared.status;
            },
            named: (container, names) => visibleNamed(container, names),
            parts: (container) => {
                const kind = branchKind(container, true);
                return kind
                    ? partsOf(container, kind)?.map(({ part }) => part)
                    : undefined;
            },
        },
    });

    collectNames(serializedComponents);
    visit(serializedComponents);

    return {
        branchNameWarnings,
        // not beside an error the reference has for another cause (a tag
        // that can't be made from it, `doenet-e0071`): nothing more is
        // reported of it (DIAGNOSTICS-2.4)
        itemTypeUnreadableWarnings: itemTypeUnreadableWarnings.filter(
            ({ copy }) => {
                const mark = copy.doenetAttributes?.typeChangeAtLoad;
                return !(
                    typeof mark === "object" &&
                    mark !== null &&
                    String(mark.code).startsWith("doenet-e")
                );
            },
        ),
        collectionItemWarnings,
        branchReads,
        nameAfterCollectionDiagnostics,
    };
}

/**
 * The tag an author writes for a component type: `list` for a typed list
 * (`mathList`, …), which is written `<list>` (the parser rewrites a typed
 * list tag to one), else the type.
 */
function tagOfListType(componentType: string): string {
    return Object.values(LIST_TYPES).includes(componentType)
        ? "list"
        : componentType;
}
