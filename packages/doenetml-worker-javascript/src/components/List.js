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
 * collection (COLL-1's many things) built as a composite, as a `<shuffle>`
 * is, that keeps its items in the order written. So, as for a `<shuffle>`:
 * an index picks an item (`$l[2]`), `numItems` counts them, a name or a
 * property after it is its own (COLL-2), a `<list>` or other collection in
 * it is flattened into its items, a `<group>` of several is one item, and a
 * `<sort>` or `<shuffle>` of it flattens it (COLL-4). It shows its items with
 * commas between them when they are objects, and one after another when
 * they are content (D46 part 1 item 12; the load sets `asList` false for
 * content).
 *
 * The attributes are what the schema shows for `<list>`: every attribute
 * any typed list takes, with `type`. A `<list>` of objects or content takes
 * only the attributes every component has, and `asList`: the others are
 * `doenet-e0004` at load (D76).
 */
export default class List extends Shuffle {
    static componentType = "list";

    static componentDocs = {
        summary:
            "A list of maths, numbers, texts, booleans, points, vectors or intervals, of the type its `type` says or its items have, or of other components (objects or content)",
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
            // a tag name, matched exactly (D63.4); one in another case is
            // given the tag's spelling, with a warning, for now
            valueNamesComponentType: true,
            highlighted: true,
            description:
                "The type of the list's entries. Omit it and the entries are of the type of the components in the list, with text beside them read as that type; text alone is read as math.",
            validValues: [
                {
                    value: "math",
                    description: "A list of maths (the default for text).",
                },
                { value: "number", description: "A list of numbers." },
                { value: "text", description: "A list of texts." },
                { value: "boolean", description: "A list of booleans." },
                { value: "point", description: "A list of points." },
                { value: "vector", description: "A list of vectors." },
                { value: "interval", description: "A list of intervals." },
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
