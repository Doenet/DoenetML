import MathList from "./MathList";

/**
 * A list of tuples: a math list (LISTS-2.8), whose text is split
 * into entries by the rule for lists, as a math list's is, so that `(1, 2)
 * (3, 4)` is two tuples. Its sugar is the math list's, which reports
 * brackets that don't balance (`doenet-i0058`).
 */
export default class TupleList extends MathList {
    static componentType = "tupleList";
    // Not a tag: the parser rewrites `<tupleList>` to a `<list>` (#2678), and
    // this class is what a `<list>` of its type is made when the document
    // loads (`utils/dast/listTypesAtLoad.ts`).
    static excludeFromSchema = true;

    static componentDocs = {
        summary:
            "A list of math tuples, parsed from parenthesized comma-separated pieces",
    };

    static includeBlankStringChildren = false;
}
