import MathList from "./MathList";

/**
 * A list of tuples: a math list (D46 part 1 item 11), whose text is split
 * into entries by the rule for lists, as a math list's is, so that `(1, 2)
 * (3, 4)` is two tuples. Its sugar is the math list's, which reports
 * brackets that don't balance (`doenet-i0058`).
 */
export default class TupleList extends MathList {
    static componentType = "tupleList";

    static componentDocs = {
        summary:
            "A list of math tuples, parsed from parenthesized comma-separated pieces",
    };

    static includeBlankStringChildren = false;
}
