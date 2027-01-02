# Viewer chrome: buttons, panel headers, and other UI the reader interacts
# with. Rendered on the main thread and selected by `uiLocale`.
#
# Message ids are lower-kebab-case Fluent identifiers, optionally with a
# single `.attribute` suffix (`submit-button`, `answer-status.correct`).
#
# This catalog is the source of truth for every other locale: `lint:i18n`
# rejects a translation that defines a key missing here. Run
# `npm run codegen -w @doenet/i18n` after editing.


## Answer submission — the check-work button and the status it reports.

answer-checking = Checking...
answer-submitting = Submitting...

# Announced to a screen reader while the submission is in flight. Separate
# from the button's own text, which is abbreviated.
answer-checking-status = Checking answer
answer-submitting-status = Submitting answer

answer-correct = Correct
answer-incorrect = Incorrect

# Shown instead of a correctness verdict when the activity withholds
# correctness: the response was recorded, nothing is claimed about it.
answer-response-saved = Response Saved

# Partial credit. `-credit` is used when repeated attempts reduce the credit
# available, `-correct` when they do not, and `-short` on a button too narrow
# for a word.
answer-percent-credit = { $percent }% Credit
answer-percent-correct = { $percent }% Correct
answer-percent-short = { $percent } %

max-credit-available = Max credit available: { $percent }%

# Fluent formats `{ $count }` with `Intl.NumberFormat`, so a four-digit
# attempt count renders as "1,000" where the hand-built string said "1000".
# That is the one place English output is not byte-identical to what this
# replaced, and grouping is the locale-correct rendering, so it stands.
attempts-remaining =
    { $count ->
        [0] no attempts remaining
        [one] { $count } attempt remaining
       *[other] { $count } attempts remaining
    }

# Appended to an input's accessible name once its response has been graded,
# so a screen reader reports the verdict along with the field.
validation-correct = (Correct)
validation-incorrect = (Incorrect)
validation-partially-correct = (Partially correct)

# Tooltip on the badge that reports how many responses have been submitted to
# one answer, shown only to a host that asked for it. `$answerId` is the
# answer's authored name and is never translated.
answer-show-responses =
    { $count ->
        [one] Show { $count } response to { $answerId }
       *[other] Show { $count } responses to { $answerId }
    }


## Disclosure panels

feedback-heading = Feedback

# Follows a disclosure panel's own heading — "Solution (click to open)" — and
# is shared by `<solution>`, `<hint>`, and a collapsible `<section>`. The whole
# parenthetical is one message: where the word for open or close falls inside
# it is the translator's business.
collapsible-click-to-open = (click to open)
collapsible-click-to-close = (click to close)

# Placeholder inside a panel that has been opened before its contents have
# arrived from the core. Shared by `<solution>` and a collapsible `<section>`.
collapsible-initializing = Initializing...

# Tooltip on a footnote marker, naming what activating it will do.
footnote-show = Show footnote
footnote-hide = Hide footnote

# Tooltip on the ⓘ affordance that reveals an input's description.
description-more-information = more information


## Media attribution

# The sentence under an image's description that credits its author and
# license, as `DoenetViewer` writes it. Each placeable is a link or a phrase
# from the messages below: `$work` is the work's title or the word for an
# image, `$author` its author, `$licenses` one license or several joined by
# `image-attribution-or`.
image-attribution-image = Image
image-attribution-title = “{ $title }”
image-attribution-by = { $work } by { $author }
image-attribution-author-only = { $work }.
image-attribution-public-domain = { $work } is in the public domain ({ $licenses }).
image-attribution-licensed = { $work } is licensed under { $licenses }.
# A Creative Commons license, named by its code: "a CC BY 4.0 license".
image-attribution-cc-license = a { $license } license
# Any other license known by name: "the GNU Free Documentation License".
image-attribution-named-license = the { $license }
# Dual licensing: "CC BY or the GFDL". Applied pairwise for more than two.
image-attribution-or = { $first } or { $second }

## Controls

slider-previous = Prev
slider-next = Next

keyboard-open = Open Keyboard
keyboard-close = Close Keyboard

# Accessible name of the button that drops one selected choice from an inline
# `<choiceInput selectMultiple>`. The button itself is drawn as a bare cross,
# so `$choice` — the choice's own text, which is never translated — is the
# only thing that says which chip it belongs to.
choice-input-remove-choice = Remove { $choice }

# Accessible names of a matrix input's size controls, whose visible labels are
# the symbols `r-` `r+` `c-` `c+`.
matrix-remove-row = Remove row
matrix-add-row = Add row
matrix-remove-column = Remove column
matrix-add-column = Add column

# Modes and actions of the subset-of-reals input's control strip. The button
# that selects all of the reals is the symbol `R`, not a word, and stays in
# place.
subset-add-remove-points = Add/Remove points
subset-toggle-points-intervals = Toggle points and intervals
subset-move-points = Move Points
subset-clear = Clear

# Buttons that edit an orbital diagram: rows hold boxes, boxes hold up to
# three spin arrows.
orbital-add-row = Add Row
orbital-remove-row = Remove Row
orbital-add-box = Add Box
orbital-remove-box = Remove Box
orbital-add-up-arrow = Add Up Arrow
orbital-add-down-arrow = Add Down Arrow
orbital-remove-arrow = Remove Arrow

# Accessible name of the text field naming one row of an orbital diagram,
# counting from 1.
orbital-row-label = Label for row { $row }

# Labels the answer column of a pretzel exercise's grid.
pretzel-answer = Answer

## Matching
##
## The controls of a `<matching>` problem, where the reader matches each item
## (premise) in one column to one or more matches (responses) in the other.
## $premise and $response are the plain text of an item; $letter is the
## letter badge (A, B, C…) shown on each match.
matching-default-name = Match the items
matching-match-select-label = Match { $premise } to
matching-match-group-label = Matches for { $premise }
matching-not-matched = Not matched
matching-matched-to = Matched to: { $letters }
matching-choose-matches = Choose matches for { $premise }
matching-remove = Remove { $premise } from { $letter }
matching-reset = Reset
matching-instructions = Drag an item onto a match, or choose its match in the list on the item and press Match. A matched item moves under its match, where you can move or remove it.
matching-instructions-multiple = Drag an item onto a match, or use the control on each item to choose its matches. An item can have more than one match.
matching-announce-matched = { $premise } matched to { $letter }, { $response }.
# The same, for a match with no text of its own (an image, a graph).
matching-announce-matched-letter = { $premise } matched to { $letter }.
matching-announce-unmatched = { $premise } removed from { $letter }.
matching-announce-reset = All matches cleared.
# Single-match mode: a removed item goes back to the items column; $list is
# that column's heading.
matching-announce-returned = { $premise } removed from { $letter } and returned to { $list }.
matching-move-select-label = Move { $premise } to
# Single-match mode: the button beside each select that applies its choice.
# The select alone changes nothing. The -label forms are the accessible names.
matching-apply-match = Match
matching-apply-match-label = Match { $premise }
matching-apply-move = Move
matching-apply-move-label = Move { $premise }
matching-all-placed = All items are matched. Use the controls under each match to move or remove an item.
# Single-match mode: the note beside a list whose choice has not been
# applied with its Match (or Move) button yet.
matching-pending-match = Not matched yet: press Match
matching-pending-move = Not moved yet: press Move
# Shown and announced when Check Work is pressed while $count items have a
# choice that is not applied yet; nothing is submitted. Written so that it
# does not depend on the number, so it needs no plural forms.
matching-pending-check-blocked = Items with a choice that isn't applied yet: { $count }. Press Match or clear the choice.
# The accessible name of the list of items placed under the match with
# letter badge $letter.
matching-placed-list-label = Items matched to { $letter }
# Item feedback after Check Work (only when the author turns it on): a mark
# inside each matched item that needs another look. It never says where the
# item goes. -item-name is how a marked item is named on its controls; $item
# is the item's text, followed by the mark (matching-feedback-check-item).
matching-feedback-check-item = Check this item
matching-feedback-item-name = { $item } (Check this item)
# Announced after Check Work; $count is the number of marked items.
# Written with the number last, so that no language needs a plural form.
matching-feedback-summary = Items marked Check this item: { $count }.

## The controls of a `<cardSort>`, where the reader sorts cards into piles of
## their own making. The piles have no labels: each is named by its number
## and its first card. $card and $onto are the plain text of a card, $number a
## pile's number, and $list the heading of the cards not yet in a pile
## (author-set, "Cards" by default).
cardsort-default-name = Sort the cards
# Names a card whose content has no text (an image or a graph); $number is the
# number shown on the card.
cardsort-card-fallback = card { $number }
cardsort-instructions = Every card must go in a pile. A card that goes with no other gets a pile of its own. Drag a card onto another card, onto a pile or onto New pile, or choose a pile in the list on the card and press Move.
# Shown only when the author asks for it; $count is the number of piles in
# the correct sorting. Written with the number last, so that no language needs
# a plural form.
cardsort-num-piles-hint = Number of piles to make: { $count }.
# A pile's name, used in its heading, in the lists of piles and in
# announcements. $card is the pile's first card (cut at 40 characters) and
# $more the number of its other cards.
cardsort-pile-name =
    { $more ->
        [0] Pile { $number }: { $card }
       *[other] Pile { $number }: { $card } and { $more } more
    }
# Options in the list on each card.
cardsort-option-pool = { $list } (no pile)
cardsort-option-new-pile = New pile
# The drop zone, always the last of the piles, that starts a new pile.
cardsort-new-pile-zone = New pile
# Shown inside whatever a dragged card would be dropped on.
cardsort-drop-hint = Drop here
cardsort-remove = Put { $card } back in { $list }
cardsort-pool-empty = All cards are in piles.
# Shown and announced after Check Work while cards are left out of every pile.
# $count is how many; written with the number last, so that no language needs
# a plural form.
cardsort-not-placed = Cards not in a pile: { $count }.
cardsort-announce-moved = { $card } put in { $pile }.
cardsort-announce-new-pile = { $card } put in a new pile, Pile { $number }.
cardsort-announce-new-pile-with = { $card } and { $onto } put in a new pile, Pile { $number }.
cardsort-announce-returned = { $card } returned to { $list }.
# Appended to the message about a move that left a pile with no cards.
cardsort-announce-pile-removed = Pile { $number } is empty and was removed.
cardsort-announce-reset = All cards returned to { $list }.
cardsort-feedback-check-card = Check this card
# How a marked card is named on its controls; $card is the card's text,
# followed by the mark (cardsort-feedback-check-card).
cardsort-feedback-card-name = { $card } (Check this card)
# Announced after Check Work; $count is the number of marked cards.
# Written with the number last, so that no language needs a plural form.
cardsort-feedback-summary = Cards marked Check this card: { $count }.

# Caption above the table a `<summaryStatistics>` renders. It used to name the
# data column being summarized; the statistics now come from values written in
# the document, so there is no column to name and the message takes no
# placeable. The table's own headings (`mean`, `stdev`, `quartile1`, …) are the
# statistic ids an author references, not prose, and stay in place.
#
# Every translation of the old message named the column inside the sentence —
# «Resumen estadístico de { $column }» — so none of them survives the placeable
# being dropped, and the key was removed from the other catalogs rather than
# truncated to whatever precedes the connector. Those locales fall back to
# English here until the caption is translated again.
summary-statistics-caption = Summary statistics


## Math input

# Accessible name of the popover that previews the typed expression, and of
# the rendered expression inside it.
math-input-preview-region = math expression preview
math-input-preview = Preview
math-input-invalid-expression = Invalid expression:


## Document status

# Shown while the core is still starting up and nothing can be rendered yet.
viewer-initializing = Initializing...


## Errors

# Prefixes an error message wherever one is shown in place of content: an
# `<error>` the core reported, the error boundary's fallback, and the
# placeholder left where a renderer chunk failed to load.
error-heading = Error

# Follows the error's own message inside that box, saying where in the source
# the error was found. $span selects the sentence — one line or a range of
# them — as a key rather than a phrase, so a translation is free to reorder the
# whole of it. $startLine and $endLine are line numbers, and arrive as text
# rather than as numbers so that line 1234 is not grouped as "1,234": a line
# number is an identifier, not a quantity.
error-found-at =
    { $span ->
        [line] Found on line { $startLine }.
       *[lines] Found on lines { $startLine }–{ $endLine }.
    }

# Banner above a document that compiled with at least one error in it.
document-contains-errors = This document contains errors!

# Headings of the tooltip the editor shows over a squiggle, naming what kind
# of diagnostic it is. `-information` and `-hint` are styled identically but
# are two different words; `-hint` is unreachable today, since nothing Doenet
# raises is an LSP hint, and is here so the set is complete.
diagnostic-heading-error = Error
diagnostic-heading-warning = Warning
diagnostic-heading-information = Info
diagnostic-heading-hint = Hint

# Headings of the same tooltip over an accessibility diagnostic, which says
# what kind of problem it is rather than how severe. Level 1 is a failure
# against the WCAG AA success criteria; level 2 is Doenet's own advice, which
# no standard requires.
accessibility-heading-level-1 = WCAG AA Accessibility Violation
accessibility-heading-level-2 = Accessibility alert

# Shown in place of the document when a renderer threw and the error boundary
# caught it.
something-went-wrong = Something went wrong.

# Shown in place of a single renderer whose code chunk never arrived.
renderer-load-failed = a renderer failed to load. Please reload the page.

# Shown in an error box in place of one element whose renderer failed while
# drawing it: `name` is the element's tag name, `detail` what was thrown (the
# renderer's own words, untranslated). The second stands for `detail` when
# what was thrown has no message that can be shown, so it begins in lower case.
renderer-failed = <{ $name }> could not be shown: { $detail }
renderer-failed-unshowable = an error that cannot be shown

# Shown in place of the document when the core worker could not be started
# after retries, rather than leaving the pane blank.
core-start-failed = This document could not be started. Please reload the page.

# Shown in place of the document when its load failed with no message of
# its own to show.
document-load-failed = The document could not be loaded.

# Replaces `core-start-failed` when several documents were starting at the
# same time — counted across every same-origin tab, so not necessarily all on
# the page the reader sees. Naming the contention keeps the reader from
# concluding the service is broken.
core-start-failed-busy = This document could not be started. Several documents were starting at once, which can take longer on a slower device. Reloading the page may help once the other documents have finished.

# Shown for a core-start failure the reader can still retry, next to the
# button that does it (`core-start-retry`). It leaves out the advice to
# reload that the messages above carry: the button is the cheaper action,
# and a reader told to reload will reload the whole page — restarting every
# other document on it, which is what produced the failure in the first
# place on a page that was already busy.
core-start-failed-retry = This document could not be started.

# The contended variant of `core-start-failed-retry`, named for the same
# reason `core-start-failed-busy` is: a reader who is told that several
# documents were starting at once has a reason to try again in a moment
# rather than concluding the service is broken.
core-start-failed-busy-retry = This document could not be started. Several documents were starting at once, which can take longer on a slower device.

# Shown when the document itself could not be built, rather than the core
# failing to start for a transient reason. No retry is offered and no reload
# is advised, because the failure is deterministic: the same source through
# the same code fails the same way. The cause follows this sentence.
core-start-failed-document = This document could not be built. There is a problem in the document itself, so reloading will not help.

# Shown when a file the viewer needs, such as its WebAssembly, could not be
# loaded from where the page serves it. Which file, and why, follows in
# parentheses, untranslated.
core-start-missing-file = This document could not be started, because a file it needs could not be loaded. Please reload the page.

# Shown while a file the viewer needs takes more than a few seconds to
# download, in the place the document will appear.
document-still-loading = This document is still loading. On a slow connection, this can take a few minutes.

# Shown in place of a document that was working until something the reader
# did created a circular dependency in it, which stops the document. It says
# nothing about reloading: a reload starts the document again, but the same
# step leads to the same problem. The cause follows this sentence.
document-stopped = This document stopped working because of a problem in the document itself.

# Label of the button that starts a failed document over without reloading
# the page. Offered once per document; a retry that fails too falls back to
# `core-start-failed` / `core-start-failed-busy`, which advise the reload.
core-start-retry = Try again

# Shown beside a document that is on screen and working, when the host
# answered `SPLICE.getState` with an error and so the document started
# without the reader's saved work (#1741). The host's own wording follows
# this lead-in, so it says what was lost rather than why.
saved-state-unavailable = Your saved work could not be loaded.

# Follows `saved-state-unavailable` when the reason is that the saved work was
# written by an earlier version of Doenet, whose saved state this version
# cannot read (#1944). The document starts fresh; credit already recorded is
# unaffected, since it is stored separately from the work itself.
saved-state-from-older-version = It was saved by an earlier version of Doenet, so this activity has started fresh.

# Follows `saved-state-unavailable` when the saved work cannot be read for any
# other reason: it is damaged, a later version of Doenet saved it, or the
# activity has changed since in a way the work does not fit.
saved-state-started-fresh = This activity has started fresh.

# Follows the `saved-state-unavailable` notice. While it is up the viewer sends
# the host nothing, so the saved work the host could not hand back is not
# overwritten by the fresh document (#2759). Says what the reader gives up by
# carrying on, and that the button below is the way out.
saved-state-held = Your saved work is being kept, so nothing you do here is saved unless you replace it.

# Label of the button beside `saved-state-held`. Pressing it gives up the saved
# work for good: the document on screen is saved in its place from then on.
saved-state-replace = Replace saved work with this

# The message shown when the host has not answered for 5 seconds with the
# reader's saved work (#5943). Until it does, the document can be read but
# not changed. `saved-work-waiting` is the lead-in, in bold;
# `saved-work-wait-or-start` follows it.
saved-work-waiting = Your saved work hasn't loaded yet.
saved-work-wait-or-start = You can keep waiting, or start without it.

# Follows `saved-state-unavailable` in the same message when the host has
# answered, with work saved before the activity was changed.
saved-work-other-version = It belongs to another version of this activity.

# Follows either where the viewer saves the work, and so would replace what was
# saved before.
saved-work-may-be-replaced = If you start now, your earlier work may be replaced.

# Label of the button after these. Pressing it starts the document afresh;
# saved work that arrives later is ignored.
saved-work-start-without = Start without saved work

## Parsons problems — `<parsons>`, where blocks are dragged into order.

# Headings of the two lists: the shuffled blocks not yet used, and the
# student's arrangement.
parsons-source-heading = Drag from here
parsons-solution-heading = Your solution

# Button that returns every block to the unused list.
parsons-reset = Reset

# Read by a screen reader when a block takes focus.
parsons-instructions =
    Drag blocks into the solution, or press Enter or Space to move a block between the lists. Use the arrow keys to reorder.
parsons-instructions-indent = Use the Left and Right arrow keys to change indentation.

# Announced to a screen reader after a move. $block is the block's own text,
# which is never translated; $position and $indent are numbers.
parsons-moved-to-solution = Moved { $block } to solution position { $position }
parsons-moved-to-solution-indent = Moved { $block } to solution position { $position }, indent { $indent }
parsons-moved-to-source = Moved { $block } back to the unused blocks
parsons-block-indent = { $block } indent { $indent }
parsons-reset-done = All blocks returned to the unused blocks

# A student can leave rows of the solution empty, as spacing. This is the
# tooltip on such a row, and the announcement after clicking it.
parsons-remove-empty-row = Empty row (click to remove)
parsons-empty-row-removed = Empty row removed

## The prototype viewer's controls (`packages/doenetml`) that the
## main viewer draws differently or not at all.

# Shown inside a video player by a browser that cannot play it.
video-not-supported = Your browser does not support the <video> tag.

# Accessible name of a pretzel exercise's field, where the student types the
# answer's place in the sequence, or X for a distractor.
pretzel-response-label = Enter number in sequence for this answer or X if it is a distractor

## A diagram drawn by PreFigure: a `<graph renderer="prefigure">` or a
## `<chart>`, which the viewer builds into a picture, shows while it builds,
## and announces to a screen reader.

# The accessible name of a diagram with no short description.
prefigure-diagram = Diagram
# Shown in the diagram's place, and announced, while it is built.
prefigure-building = Building...
# Shown in the diagram's place, and announced, when it could not be built;
# $message is the error, as the browser or the build service gave it.
prefigure-build-error = Error: { $message }. Check the Console (F12) for CORS details if this failed immediately.
# The same, when the build answered with a picture that is not safe to show.
prefigure-invalid-svg = Error: Invalid or unsafe SVG in build response.
# The same, when the build answered with no picture.
prefigure-no-svg = Error: No SVG found in response.

## The graph's controls panel (`addControls` on a `<graph>`): sliders and
## inputs that move the points and shapes in it, as `DoenetViewer` draws them.
## `$label` names what a control moves: its label, or a message below such
## as `graph-controls-point`. `$number` counts the objects of a kind in the
## graph from 1, or names a line segment's endpoint (1 or 2).

# Accessible names of the panel and of each kind's list of controls.
graph-controls = Graph controls
graph-controls-points = Point controls
graph-controls-line-segments = Line segment controls
graph-controls-vectors = Vector controls
graph-controls-triangles = Triangle controls
graph-controls-polygons = Polygon controls
graph-controls-rectangles = Rectangle controls
graph-controls-regular-polygons = Regular polygon controls
graph-controls-circles = Circle controls

# The heading of an object's controls when it has no label.
graph-controls-point = Point { $number }
graph-controls-line-segment = Line segment { $number }
graph-controls-vector = Vector { $number }
graph-controls-triangle = Triangle { $number }
graph-controls-polygon = Polygon { $number }
graph-controls-rectangle = Rectangle { $number }
graph-controls-regular-polygon = Regular polygon { $number }
graph-controls-circle = Circle { $number }

# The button that shows or hides an object's controls.
graph-controls-expand = Expand control details
graph-controls-collapse = Collapse control details
graph-controls-expand-for = Expand control details for { $label }
graph-controls-collapse-for = Collapse control details for { $label }

# Under an input whose text is not a number, or not a point's two
# coordinates.
graph-controls-invalid-number = Enter a valid number or numeric expression.
graph-controls-invalid-pair = Enter an ordered pair like (x,y) with numeric values.

# Headings of the sections of an object's controls, and the label of the
# input that takes both of a point's coordinates.
graph-controls-coordinates = Coordinates
graph-controls-center = Center
graph-controls-dimensions = Dimensions
graph-controls-head = Head
graph-controls-tail = Tail
graph-controls-endpoint = Endpoint { $number }
graph-controls-radius = Radius

# Labels of a rectangle's and a circle's size sliders.
graph-controls-width-label = width
graph-controls-height-label = height
graph-controls-radius-label = radius

# Accessible names of a point's sliders and inputs.
graph-controls-coordinates-for = coordinates for { $label }
graph-controls-x-coordinate-for = x coordinate for { $label }
graph-controls-y-coordinate-for = y coordinate for { $label }
graph-controls-x-input-for = x input for { $label }
graph-controls-y-input-for = y input for { $label }
graph-controls-x-value-input-for = x value input for { $label }
graph-controls-y-value-input-for = y value input for { $label }

# Accessible names of the controls of a shape's center.
graph-controls-center-of = center of { $label }
graph-controls-center-coordinates-for = center coordinates for { $label }
graph-controls-center-x-coordinate-for = center x coordinate for { $label }
graph-controls-center-y-coordinate-for = center y coordinate for { $label }
graph-controls-center-x-input-for = center x input for { $label }
graph-controls-center-y-input-for = center y input for { $label }

# Accessible names of a rectangle's, a circle's and a regular polygon's
# size controls.
graph-controls-width-for = width for { $label }
graph-controls-height-for = height for { $label }
graph-controls-radius-for = radius for { $label }
graph-controls-width-input-for = width input for { $label }
graph-controls-height-input-for = height input for { $label }
graph-controls-radius-input-for = radius input for { $label }

# Accessible names of the controls of a line segment's endpoint `$number`.
graph-controls-endpoint-for = endpoint { $number } for { $label }
graph-controls-endpoint-coordinates-for = coordinates for endpoint { $number } for { $label }
graph-controls-endpoint-x-coordinate-for = endpoint { $number } x coordinate for { $label }
graph-controls-endpoint-y-coordinate-for = endpoint { $number } y coordinate for { $label }
graph-controls-endpoint-x-input-for = endpoint { $number } x input for { $label }
graph-controls-endpoint-y-input-for = endpoint { $number } y input for { $label }

# The parts of a vector its controls move, and their controls' labels and
# accessible names; `$part` is one of the three parts.
graph-controls-vector-head = head
graph-controls-vector-tail = tail
graph-controls-vector-displacement = displacement
graph-controls-part-x = { $part } x
graph-controls-part-y = { $part } y
graph-controls-part-for = { $part } for { $label }
graph-controls-part-coordinates-for = coordinates for { $part } for { $label }
graph-controls-part-x-for = { $part } x for { $label }
graph-controls-part-y-for = { $part } y for { $label }
graph-controls-part-x-input-for = { $part } x for { $label } input
graph-controls-part-y-input-for = { $part } y for { $label } input
