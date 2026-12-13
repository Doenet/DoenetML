import Shuffle from "./Shuffle";
import MathList from "./MathList";
import BaseComponent from "./abstract/BaseComponent";
import { COUNT_PROPERTIES_NOT_ON_LIST } from "../utils/listTypes";

/**
 * `<list>`: the one tag for a list (D46 part 1). Its entry type is decided
 * when the document loads (`utils/dast/listTypesAtLoad.ts`): from a literal
 * `type`, else from the components in it, else math for text alone.
 *
 * A `<list>` of values, points, vectors or intervals is then made the typed
 * list of that type (`<mathList>`, `<pointList>`, …), marked as written as
 * `<list>` (`doenetAttributes.writtenAs`), so every behavior is that list's,
 * and messages name `<list>`.
 *
 * A `<list>` of components with no typed list (D-B of PR 69): objects such as
 * `<atom>`s or `<line>`s, or content such as `<p>`s and `<group>`s kept
 * whole as records (D46 part 2), stays a `<list>`, and is this class: a
 * collection (LISTS-1.3's many things) built as a composite, as a `<shuffle>`
 * is, that keeps its items in the order written. So, as for a `<shuffle>`:
 * an index picks an item (`$l[2]`), `numItems` counts them, a name or a
 * property after it is its own (LISTS-2.3), a `<list>` or other collection in
 * it is flattened into its items, a `<group>` of several is one item, and a
 * `<sort>` or `<shuffle>` of it flattens it (LISTS-2.5). It shows its items with
 * commas between them when they are objects, and one after another when
 * they are content (D46 part 1 item 12; the load sets `asList` false for
 * content).
 *
 * The attributes are what the schema shows for `<list>`: every attribute
 * any typed list takes, with `type`. A `<list>` of objects or content takes
 * only the attributes every component has, and `asList`: the others are
 * `doenet-e0004` at load (DIAGNOSTICS-2.8).
 */
export default class List extends Shuffle {
    static componentType = "list";
    // Its items are a set of like things it holds, so a `copy` given
    // children adds them after its source's, as a container's does (D71
    // item 8, D78 decision 2, `copyChildrenReplaceContent` in `Copy.js`).
    static holdsItems = true;

    static componentDocs = {
        summary:
            "A list of maths, numbers, texts, booleans, objects such as points, or content, of the type its `type` says or its items have",
    };

    // The blanks between its children separate the entries of a typed list
    // (`1 $a $b` is three), so they are kept until the load decides its type
    // and the sugar splits its text, as a typed list keeps them
    // (`AuthoredValueList`).
    static includeBlankStringChildren = true;
    static removeBlankStringChildrenPostSugar = true;

    // Its items are in the order written: nothing is chosen, so adding a
    // child to a `copyWithState` of it changes no choice (`Copy.js`).
    static choiceChildTypes = undefined;
    static choiceTextChildren = false;

    // the children a list of any type takes: a typed list's (a
    // `<pointList>`'s constraints too), and any component
    static additionalSchemaChildren = [
        "string",
        "math",
        "number",
        "text",
        "boolean",
        "point",
        "vector",
        "interval",
        "_constraint",
        "_base",
    ];

    static createAttributesObject() {
        // a typed list's attributes, the same as `<mathList>`'s (the superset
        // of every typed list's), so that those of a `<list>` made a typed
        // list are expanded as that list's are
        const attributes = MathList.createAttributesObject();

        attributes.type = {
            createPrimitiveOfType: "string",
            // a tag name, matched exactly (TYPES-2.5); one in another case is
            // given the tag's spelling, with a warning, for now
            valueNamesComponentType: true,
            // a value type, an object tag or `content` (LISTS-2.8, `listTypeNamed`
            // in `utils/listTypes.ts`), decided at load: the schema's values
            // are every one of them, and these are offered
            namesListType: true,
            highlighted: true,
            description:
                "The type of the list's items: a value type (`math`, `number`, `text` or `boolean`), the tag of an object (`point`, `polygon`, `atom`, …), which admits that tag and the tags built on it, or `content`. Omit it and the items are of the type of the components in the list, with text beside them read as that type; text alone is read as math.",
            suggestedValues: [
                {
                    value: "math",
                    description:
                        "A list of maths (the default for text). A `<number>` or `<integer>` in it is a math.",
                },
                {
                    value: "number",
                    description:
                        "A list of numbers: text is read as numbers (`1/3` is 0.333…), and a `<math>` in it holds its numerical value.",
                },
                { value: "text", description: "A list of texts." },
                { value: "boolean", description: "A list of booleans." },
                {
                    value: "content",
                    description:
                        "A list of content, such as paragraphs and sections, shown one after another.",
                },
                { value: "point", description: "A list of points." },
                { value: "vector", description: "A list of vectors." },
                {
                    value: "interval",
                    description: "A list of intervals.",
                },
            ],
        };

        // every `<list>` takes `asList`, its default set by kind (D46 part 1
        // item 12): the load sets it false for content
        attributes.asList = {
            ...attributes.asList,
            description:
                "Whether to show the items separated by commas (true) or one after another with no separator (false). The default is true, except for a list of content, such as paragraphs.",
        };

        return attributes;
    }

    // Text beside its items is left out at load (only commas and blanks are
    // allowed there), so nothing is split.
    static returnSugarInstructions() {
        return [];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // only `numItems` counts the items of a `<list>`
        for (const name of COUNT_PROPERTIES_NOT_ON_LIST) {
            delete stateVariableDefinitions[name];
        }

        // the items in the order written
        stateVariableDefinitions.componentOrder = {
            shadowVariable: true,
            returnDependencies: () => ({
                numComponents: {
                    dependencyType: "stateVariable",
                    variableName: "numComponents",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    componentOrder: [
                        ...Array(dependencyValues.numComponents).keys(),
                    ].map((x) => x + 1),
                },
            }),
        };

        return stateVariableDefinitions;
    }

    // Its variants are its descendants', as a `<group>`'s are: there is no
    // order to choose.
    static determineNumberOfUniqueVariants(args) {
        return BaseComponent.determineNumberOfUniqueVariants.call(this, args);
    }

    static getUniqueVariant(args) {
        return BaseComponent.getUniqueVariant.call(this, args);
    }
}
