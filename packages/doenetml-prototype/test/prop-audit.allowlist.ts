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
    "angle.emphasizeRightAngle":
        "not drawn by either viewer: the corpus's only angle is one with a point missing (values.md), which draws nothing",
    "angle.labelForGraph":
        "not drawn by either viewer: the corpus's only angle is one with a point missing (values.md), which draws nothing",
    "angle.labelHasLatex":
        "not drawn by either viewer: the corpus's only angle is one with a point missing (values.md), which draws nothing",
    "angle.movable":
        "not drawn by either viewer: the corpus's only angle is one with a point missing (values.md), which draws nothing",
    "angle.numericalThirdPoint":
        "not drawn by either viewer: the corpus's only angle is one with a point missing (values.md), which draws nothing",
    "angle.radius":
        "not drawn by either viewer: the corpus's only angle is one with a point missing (values.md), which draws nothing",
    "answer.colorCorrectness":
        "read by each input from its own colorCorrectness, which the core resolves onto it; the answer's own copy is not drawn (DoenetViewer answer.tsx does not read it)",
    "answer.shortDescription":
        "an answer is named through its inputs and its check-work button, each with its own shortDescription; DoenetViewer answer.tsx does not read it",
    "aside.divisionType":
        "internal to the core, and DoenetViewer does not read it either",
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
    "division.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "document.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "document.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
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
        "gap: the old viewer draws it and the prototype does not yet (criterion 2 audit, W: fix pending); DoenetViewer fractionInput.tsx:80 typesets the label",
    "graph.controlsPosition":
        "read only with addControls, which the corpus's case for this element does not write",
    "graph.graphicalDescendantsForControls":
        "read only with addControls, which the corpus's case for this element does not write",
    "graph.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "graph.madeByReference":
        "internal to the core, and DoenetViewer does not read it either",
    "graph.xTickScaleFactor":
        "gap: the old viewer draws it and the prototype does not yet (criterion 2 audit, W: fix pending); DoenetViewer utils/jsxgraph.ts:264 scales the tick labels",
    "graph.yTickScaleFactor":
        "gap: the old viewer draws it and the prototype does not yet (criterion 2 audit, W: fix pending); DoenetViewer utils/jsxgraph.ts:264 scales the tick labels",
    "image.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "image.renderInlineForListItem":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "li.label":
        'DoenetViewer does not draw it either (list.tsx: "TODO: incorporate label")',
    "li.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "li.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "matrixInput.externalLabel":
        "read only with a label placed outside the input; the corpus's case for a matrixInput has none",
    "mrow.typesetByParent":
        "read by the md that typesets its rows; an mrow alone is not drawn",
    "ol.listDepth":
        "internal to the core, and DoenetViewer does not read it either",
    "ol.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "ol.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "orbitalDiagramInput.disabled":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "orbitalDiagramInput.labelPosition":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
    "orbitalDiagramInput.shortDescription":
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
    "parsons.horizontalAlign":
        "read per block and with a label (parsons.tsx:444, :521); a <parsons/> alone has neither",
    "parsons.labelHasLatex":
        "read per block and with a label (parsons.tsx:444, :521); a <parsons/> alone has neither",
    "parsons.labelPosition":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
    "pre.listItemInlineAlignment":
        "read only in a list item: the list item passes it through context, and the corpus's case for this element is not in a list",
    "pretzel.mode": "neither viewer reads it: the pretzel draws its own frame",
    "proof.divisionType":
        "internal to the core, and DoenetViewer does not read it either",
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
    "span.numSubmissions":
        "internal to the core, and DoenetViewer does not read it either",
    "span.suppressAnswerSubmitButtons":
        "internal to the core, and DoenetViewer does not read it either",
    "span.wraps":
        "internal to the core, and DoenetViewer does not read it either",
    "subsetOfRealsInput.disabled":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "subsetOfRealsInput.labelPosition":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
    "subsetOfRealsInput.line":
        "DoenetViewer does not draw it either (criterion 2: nothing the old viewer drew is missing)",
    "subsetOfRealsInput.shortDescription":
        "DoenetViewer does not read it either (criterion 2: nothing the old viewer drew is missing)",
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
    "text.fixed":
        "read only for a clickable text (DoenetViewer text.tsx:301 too); the corpus's case is not clickable",
    "text.madeByReference":
        "internal to the core, and DoenetViewer does not read it either",
    "ul.listDepth":
        "internal to the core, and DoenetViewer does not read it either",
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
