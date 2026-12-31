/**
 * What the cells core is known not to send after a change, for
 * `./cellsUpdates.ts`: each case, by its file and name, with the
 * kinds of what a page misses (a property, `children`, or `new element`).
 * Take out what is fixed; add nothing: a new miss is a fault to fix.
 */
export const KNOWN_MISSED: Record<string, string[]> = {
    // A clickable text whose action is shown or hidden: `clickTarget` is read without being recorded.
    "principles/actions.md: a text is drawn as one to click only while the action that names it is shown":
        ["clickTarget"],
    // A list made from a `<case>`'s list of atoms keeps its blank entry.
    "principles/choices.md: with no else, a list made from a name in the case is one blank entry while no case is shown, and the case's items while it is":
        ["children", "new element"],
    // A vector that goes from one coordinate to two.
    "principles/values.md: a vector's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two":
        ["numericalEndpoints"],
    "principles/values.md: a vector's content from an input is an info at load beside an x, which overrides it when it has one coordinate; of two, it gives y":
        ["numericalEndpoints"],
    // An item whose first child is hidden or shown.
    "tags/li.md: what is hidden at the start of an item is passed over, and the number moves as it is hidden and shown":
        ["firstChildListItemAlignment"],
    // An error box: where the boxes go is worked out only when the document
    // is built (`read_diagnostics` in the core's view), so a case that turns
    // leaves them where they were.
    "principles/copies.md: a repeat, a select, a collect, a sort, a sequence, a chooser or a sampler made from what isn't the same written tag is an error at load, in a case not shown too, the same after a reload; one made from its own kind is not":
        ["children", "new element"],
    "principles/diagnostics.md: an error in a case not shown is decided at load, and shows its box at the case's place":
        ["children", "new element"],
    "principles/diagnostics.md: an error in a case not shown, among text, shows its box at the case's place, the text around it shown":
        ["children", "new element"],
    "principles/diagnostics.md: a text in the case of a conditional and a math beside a text in its else, each extending the conditional, are an error each at load, and nothing more as the case changes":
        ["children", "new element"],
    "principles/diagnostics.md: a tag that can't be made from its source, written in a case or a template not shown yet, is an error at load, and nothing more once it is shown":
        ["children", "new element"],
    "principles/diagnostics.md: an unknown tag, and a bare reference to a name whose type depends on the branch, in a case or a template not shown yet, are errors at load, and nothing more once shown":
        ["children", "new element"],
    "principles/diagnostics.md: a math in a case extending the conditional that holds it is a cycle, an error at load, and nothing more once the case is shown":
        ["children", "new element"],
    "principles/diagnostics.md: an extend that would change what its source makes, written in a case or a template not shown yet, is an error at load, and nothing more once it is shown":
        ["children", "new element"],
    "principles/diagnostics.md: an extend that changes a sequence, one in an iteration or a select's pick, in a case or an option not shown, is an error at load, in every variant":
        ["children", "new element"],
    "principles/diagnostics.md: shuffleOrder on an extend of a choice input a select picked, in a case not shown, is an error at load":
        ["children", "new element"],
    "principles/diagnostics.md: an award or a choice made with extend or copyWithState, in a case or a template not shown yet, is an error at load, and nothing more once it is shown":
        ["children", "new element"],
    "principles/diagnostics.md: a select that can't make as many picks as it asks for, in a case, a template or an option not shown, is an error at load, in every variant, and nothing more once it is shown":
        ["children", "new element"],
    "principles/diagnostics.md: a tag of one value made from a list, of any entries, in a case, a template or an option not shown, is an error at load, in every variant, and nothing more once it is shown":
        ["children", "new element"],
    "principles/diagnostics.md: a reference that can never name anything, and an attribute a tag doesn't have, in a case or a template not shown yet, are errors at load, and nothing more once shown":
        ["children", "new element"],
    "principles/diagnostics.md: a number whose attribute names nothing, in a case or a template not shown yet, is an error at the reference at load, and is made once shown, with its box after it":
        ["children", "new element"],
    "principles/diagnostics.md: a reference to a name in a conditional is a blank while the case shown has it in error, and its value again after, with the one error throughout":
        ["children", "new element"],
    "principles/diagnostics.md: an answer whose feedback, written after it, holds a reference that names nothing works, with the box where the feedback is":
        ["children", "new element"],
    "principles/names.md: maths in the cases of two conditionals, each extending the other conditional, are a cycle, an error at each extend's reference at load, and the else of each is shown":
        ["children"],
    "principles/names.md: a tag holding a reference to itself, or a value reading its own, in a case not shown yet, is an error at the reference at load, and nothing more once the case is shown":
        ["children"],
    "principles/names.md: a text holding a reference to itself in an em, in a case not shown yet, is an error at the reference at load, and nothing more once the case is shown":
        ["children"],
    "principles/names.md: a name every case declares, read by what one case's reads, bare or by a property, is an error at each reference at load, and nothing more as the case shown changes":
        ["children"],
    "principles/names.md: in a case or an option, a name read through the conditional or the select is that branch's own, so what another branch's reads makes no cycle, in an attribute too":
        ["children", "new element"],
    "principles/names.md: an index into a repeat in its own template, and an answer's current response in its award, in a conditional not shown yet, are an error at the reference at load, and nothing more once it is shown":
        ["children"],
    "principles/names.md: a reference to a point inside a section or a paragraph in its own label, in a conditional not shown yet, is an error at load, and nothing more once it is shown":
        ["children"],
    "principles/names.md: a reference to a container in the label of a point it holds, in a case not shown yet, is an error at load, and nothing more once it is shown":
        ["children"],
    "principles/references.md: content written in an extend in a case not shown is an error at load, its box at the case's place from the start, through a reload":
        ["children", "new element"],
    "principles/references.md: a label alone in an extend of a number, in a case not shown, is an error at load, its box at the case's place from the start":
        ["children", "new element"],
    "principles/references.md: an angle from a point in a case not shown is an error at load":
        ["children", "new element"],
    "principles/references.md: a group made from a collection, by extend, copy or copyWithState, is an error at load, through a name, an index and a case not shown, the same after a reload":
        ["children", "new element"],
    "principles/references.md: a group made from one component that isn't a composite is an error at load, by extend, copy or copyWithState, through a name, with children inside, and in a case not shown, the same after a reload":
        ["children", "new element"],
    "principles/references.md: a group made from a chooser that makes its values and picks one, or from one pick of one that picks several, is an error at load, in a case not shown too, the same after a reload; a group holding one is not":
        ["children", "new element"],
    "principles/references.md: a group made from a property, a coordinate, a vertex, or an entry of a list, a sequence, a collect, a sort or a shuffle is an error at load, in a case not shown too, the same after a reload":
        ["children", "new element"],
    "principles/references.md: a math made from an iteration, a group, a case or an option holding a list is an error at load, whatever the case shown, through a reload; an index into it is an entry, and a list made from iterations holding a list is their entries":
        ["children", "new element"],
    "principles/references.md: a math made from an iteration, a case or a group holding a list is an error at load, whatever the list holds, one entry, none or a count an input decides, in a case not shown too, through a change and a reload":
        ["children", "new element"],
    "principles/references.md: a repeat made from a reference that can name different written repeats, or from a property, a wrapper or one branch, is an error at load, by extend, copy or copyWithState, in a case not shown too, the same after a change and a reload":
        ["children", "new element"],
    "principles/saving.md: a copyWithState of a matrix input made while a box of it holds an edit starts with the edit entered":
        ["children", "new element"],
    "principles/types.md: a tag that can't be made from a property is an error at load in a case not shown yet, and a property has its type through a group and a number":
        ["children", "new element"],
};
