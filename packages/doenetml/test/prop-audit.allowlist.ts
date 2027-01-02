/**
 * The explained exceptions for `prop-audit.audit.tsx`: each a prop the
 * cells view sends that no renderer reads on the spec corpus, or a tag
 * with no renderer in text mode, with the reason it is not a gap. A "gap:"
 * entry is one, with its fix pending. An entry that is read again fails
 * the audit until it is removed.
 */

/** `element.prop`: why it is sent and not read. */
export const UNREAD: Record<string, string> = {
    "abs.draggable":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "abs.numericalAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "abs.positionFromAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "answer.colorCorrectness":
        "read by each input from its own colorCorrectness, which the core resolves onto it; the answer's own copy is not drawn (DoenetViewer answer.tsx does not read it)",
    "answer.shortDescription":
        "an answer is named through its inputs and its check-work button, each with its own shortDescription; DoenetViewer answer.tsx does not read it",
    "aside.divisionType":
        "internal to the core, and DoenetViewer does not read it either",
    "aside.sectionNumber":
        "a list item's number, as the JavaScript core names it; division.tsx draws the same number from codeNumber",
    "aside.titleChildName":
        "a list item's title element, as the JavaScript core names it; division.tsx draws the same element from title",
    "aside.useListItemGridLayout":
        "read only for a list item that is neither boxed nor titled (division.tsx:232); the corpus's case is not one",
    "blockQuote.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "ceil.draggable":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "ceil.numericalAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "ceil.positionFromAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "clampNumber.draggable":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "clampNumber.numericalAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "clampNumber.positionFromAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "codeEditor.value":
        "the editor draws immediateValue, as DoenetViewer codeEditor.tsx does",
    "description.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "description.madeByReference":
        "internal to the core, and DoenetViewer does not read it either",
    "div.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "div.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "div.page":
        "a page's mark for a printout's layout (ADR 0058); on screen a page is a div, as DoenetViewer draws it",
    "div.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "division.divisionType":
        "internal to the core, and DoenetViewer does not read it either",
    "division.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "division.sectionNumber":
        "a list item's number, as the JavaScript core names it; division.tsx draws the same number from codeNumber",
    "division.titleChildName":
        "a list item's title element, as the JavaScript core names it; division.tsx draws the same element from title",
    "division.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "document.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "document.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "evaluate.draggable":
        "read when it is drawn on a JSXGraph board (graph-value.tsx); the corpus places one only in a prefigure graph, a still picture",
    "feedback.heading":
        "internal to the core, and DoenetViewer does not read it either: a feedback has no heading of its own on screen",
    "figure.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "floor.draggable":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "floor.numericalAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "floor.positionFromAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "fractionInput.disabled":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "fractionInput.labelHasLatex":
        "read only for a label the view sends as text alone (ownLabel, _labeled-input.tsx); a fractionInput's <label> is drawn as its element (labelElementId), with its markup",
    "fractionInput.minComponentWidth":
        "resolved by the core onto each box as its minWidth, which the box reads; the input's own copy is not drawn",
    "graph.madeByReference":
        "internal to the core, and DoenetViewer does not read it either",
    "image.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "image.renderInlineForListItem":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "legend.madeByReference":
        "sent for the order PreFigure draws in, and PreFigure's picture leaves a legend out; DoenetViewer does not read it",
    "li.label":
        'DoenetViewer does not draw it either (list.tsx: "TODO: incorporate label")',
    "li.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "li.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "matrixInput.answerJustSubmitted":
        "DoenetViewer doesn't color a matrix's boxes or describe its table by its credit (matrixInput.tsx reads it only for its check-work button, which the prototype's answer draws)",
    "matrixInput.colorCorrectness":
        "DoenetViewer's matrixInput.tsx does not read it either: it never colors a matrix's boxes, and its check-work button shows the credit whatever colorCorrectness says",
    "matrixInput.creditAchieved":
        "DoenetViewer doesn't color a matrix's boxes or describe its table by its credit (matrixInput.tsx reads it only for its check-work button, which the prototype's answer draws)",
    "matrixInput.externalLabel":
        "its table is named by the <label for> itself, by its id (externalLabelElementId), so the label's text is not needed",
    "matrixInput.minComponentWidth":
        "resolved by the core onto each box as its minWidth, which the box reads; the input's own copy is not drawn",
    "mdn.draggable":
        "read when it is drawn on a JSXGraph board (graph-value.tsx); the corpus places one only in a prefigure graph, a still picture",
    "mrow.typesetByParent":
        "read by the md that typesets its rows; an mrow alone is not drawn",
    "ol.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "ol.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "orbitalDiagramInput.disabled":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "orbitalDiagramInput.labelPosition":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
    "p.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "p.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "p.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "paginator.currentPage":
        "the paginator draws its current page; a <paginatorControls> reads its own currentPage and numPages, and DoenetViewer has no paginator renderer",
    "paginator.numPages":
        "the paginator draws its current page; a <paginatorControls> reads its own currentPage and numPages, and DoenetViewer has no paginator renderer",
    "parsons.labelHasLatex":
        "read only for a label the view sends as text alone (ownLabel, _labeled-input.tsx); a parsons's <label> is drawn as its element (labelElementId), with its markup",
    "parsons.labelPosition":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
    "pre.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "pretzel.colorCorrectness":
        "DoenetViewer's pretzel.tsx does not read it either: it colors its check-work button, which shows the credit whatever colorCorrectness says, and never its boxes",
    "pretzel.mode": "neither viewer reads it: the pretzel draws its own frame",
    "proof.divisionType":
        "internal to the core, and DoenetViewer does not read it either",
    "proof.sectionNumber":
        "a list item's number, as the JavaScript core names it; division.tsx draws the same number from codeNumber",
    "proof.titleChildName":
        "a list item's title element, as the JavaScript core names it; division.tsx draws the same element from title",
    "proof.useListItemGridLayout":
        "read only for a list item that is neither boxed nor titled (division.tsx:232); the corpus's case is not one",
    "round.draggable":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "round.numericalAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "round.positionFromAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "row.bottomBorder":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "row.hAlign":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "row.header":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "sideBySide.renderInlineForListItem":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "slopeField.normalize":
        "only a <vectorField> has the attribute, and its renderer reads it; the core sends both fields one record, and a slope field's segments are all one length",
    "span.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "span.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "span.wraps":
        "internal to the core, and DoenetViewer does not read it either",
    "stack.listItemInlineAlignment":
        "read only by a sideBySide in a list item (side-by-side.tsx), which places its panels by it; DoenetViewer's containerBlock.tsx does not read it",
    "subsetOfRealsInput.disabled":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "subsetOfRealsInput.labelPosition":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
    "subsetOfRealsInput.line":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "table.codeNumber":
        "internal to the core, and DoenetViewer does not read it either",
    "table.divisionDepth":
        "internal to the core, and DoenetViewer does not read it either",
    "table.divisionType":
        "internal to the core, and DoenetViewer does not read it either",
    "table.xrefLabel":
        "internal to the core, and DoenetViewer does not read it either",
    "tabular.bottomBorder":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "tabular.endBorder":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "tabular.hAlign":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "tabular.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "tabular.startBorder":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "tabular.vAlign":
        "resolved by the core onto each cell, which reads its own; the row or tabular copy is not drawn",
    "ul.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "ul.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "video.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "video.renderInlineForListItem":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "video.state":
        "read in an effect that drives a real player (video.tsx:293), which jsdom has not",
    "video.time":
        "read in an effect that drives a real player (video.tsx:293), which jsdom has not",
    "wrapNumberPeriodic.draggable":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "wrapNumberPeriodic.numericalAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
    "wrapNumberPeriodic.positionFromAnchor":
        "not drawn by either viewer: a math function inside a point's coordinates (interaction.md); the point is what is drawn and dragged",
};

/** A tag with no text-mode renderer: why that is right. */
export const NO_RENDERER: Record<string, string> = {
    pile: "neither viewer draws a <pile> alone: it is drawn only in a graph",
};
