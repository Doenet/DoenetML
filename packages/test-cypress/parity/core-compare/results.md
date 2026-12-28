# What the two cores show: results

Written by `run.mjs` (see `README.md`). 8440 documents: 6605 spec cases, 1835 docs examples.

| group | documents |
| --- | ---: |
| same | 4560 |
| kinds differ (set aside: counted by kind) | 1590 |
| shows: an error box (set aside) | 885 |
| shows: draws at random (set aside) | 512 |
| shows differ where the case states nothing | 252 |
| diagnostics only (set aside) | 236 |
| shows: the JavaScript core differs from the case (set aside) | 208 |
| shows differ in a docs example | 136 |
| shows: the cells core differs from the case, marked | 26 |
| a step fails on one core | 17 |
| js fails to load | 8 |
| shows: both as the case states (set aside) | 5 |
| shows: the cells core differs from the case, not marked | 3 |
| cells fails to load | 2 |

## shows differ where the case states nothing (252)

- case principles/actions.md: a list input bound to an extend of a list with entries of its own writes each entry and refuses another count, and one with none takes any count, as its source does (step 1)
- case principles/actions.md: an updateValue of an extend of a list with entries of its own writes each entry, its source's too (step 1)
- case principles/actions.md: in a triggerSet, the actions beside one the target's tag doesn't have still run, and nothing chained to that one does (step 1)
- case principles/actions.md: what is chained to an action runs though the action's target isn't shown (step 3)
- case principles/answers.md: a list input of one entry read whole, beside responses typed only as the document runs, is one field holding a list (load)
- case principles/answers.md: a list input of one entry, or none, recorded through considerAsResponses (load)
- case principles/answers.md: a number made from an answer's submitted response is a blank before the first submission, and the last response submitted after it (load)
- case principles/answers.md: an answer in a repeat records the item its award reads (load)
- case principles/answers.md: before the first submission, a boolean response is a blank, and a boolean made from it is false (load)
- case principles/answers.md: before the first submission, the record of one response is a blank, and so is an answer made into a math or a text; made into a boolean it is false (load)
- case principles/answers.md: referencesAreResponses keeps only the reference it names, copied from an answer with no input, after its index changes (load)
- case principles/answers.md: referencesAreResponses naming an input, a number or a point, alone or inside a math, holds written out, copied and in an extend of its answer or section (load)
- case principles/answers.md: the response is one response holding the list, kept through a reload (load)
- case principles/answers.md: with no input of its own, an answer with nothing entered earns no credit from a condition of the input alone, under not or beside true (step 1)
- case principles/attributes.md: a change to an extend's fixed turns its source's on and off, one in a fixed paragraph stays fixed, and one that writes its own changes only that (step 1)
- case principles/attributes.md: a change to the fixed of an extend, a list's or one of another type too, goes to its source; to one written on the extend, by reference, or to a copy's, only there (step 5)
- case principles/attributes.md: a change to the fixLocation of an extend, of its own type or another, goes to its source (step 3)
- case principles/attributes.md: a number attribute written empty is read as not written, with a warning, unlike one with no value (load)
- case principles/copies.md: a copy made while its source is a blank follows what the source reads once there is a value, and a copy of the source's value stays a blank (load)
- case principles/copies.md: a copy of a math's value keeps how the math was simplified and expanded when it was made (step 1)
- case principles/copies.md: a copy of a tag made from a property keeps the display settings the tag showed, taken from the source or its default, as the source changes (step 1)
- case principles/copies.md: a point copied from a choice input keeps the choice it was made with, and one made while nothing is chosen stays missing, with an info, through a reload (load)
- case principles/copies.md: a point copied with state from a math that is no tuple is missing, with an info, and stays so when the math becomes one, through a reload (load)
- case principles/copies.md: a point's coordinates as a list, a vertex, and a number collected from a property follow their source's display settings; a copy of that number keeps them (load)
- case principles/copies.md: a response written in a copy of a considerAsResponses comes after the source's, through a reload (load)
- case principles/copies.md: a sequence made from an iteration picked by a written number past the end is a blank, with a warning (load)
- case principles/copies.md: children written in a copy of a conditionalContent of one case join that case, under the copy's condition (load)
- case principles/copies.md: derivVariable written on a copy or an extend of a derivative replaces its derivVariables (load)
- case principles/copies.md: entries written in a copy of a matrix's row or column replace the source's, a point too, as the coordinates of one row do (load)
- case principles/copies.md: math written in a copy of a math input is what the copy is bound to, as on an input written on its own, and typing in the copy writes through a formula (load)
- case principles/copies.md: variable written on a copy or an extend of a derivative of a formula replaces its variables (load)
- case principles/copies.md: variable written on a copy or an extend of a function replaces its variables, and variables its variable (load)
- case principles/diagnostics.md: a chart with no short description is reported, one with a short description isn't (load)
- case principles/diagnostics.md: a convertBoolean written empty, on a number or on a copy, is read as not written, with a warning (load)
- case principles/diagnostics.md: a decorative graph or chart isn't reported (load)
- case principles/diagnostics.md: an array among a shape's points, in a list or as an attribute, is a warning at what is written, naming the array and the tuple (load)
- case principles/diagnostics.md: an attribute the type of a chart doesn't draw with is a warning at it, with the type written, or that of what a copy or an extend is made from (load)
- case principles/diagnostics.md: displayDigits written empty on a math is read as not written, with a warning at it, and the math and references to it show (load)
- case principles/diagnostics.md: text, a cell or a sequence where a tabular or a row uses none is a warning at it (load)
- case principles/inheritance.md: a copy follows the reference in its source's fixed, over its paragraph's, not a change to the source, nor what fixes the source from outside (step 3)
- case principles/inheritance.md: a copy made after the reader changes its source's fixed or fixLocation doesn't take the change, through a reload (step 3)
- case principles/inheritance.md: a copy of a property or a list's entry isn't fixed by the paragraph its source sits in, and one of an entry follows the fixed written on the list (load)
- case principles/inheritance.md: a copy of a property, and the entries of a property, have no label (load)
- case principles/inheritance.md: a copy of a text or a math made by extend from a point fixed only by its graph has its value and isn't fixed, and one written fixed on the way is (load)
- case principles/inheritance.md: a function drawn as text is in its paragraph's text color, and its curve in a graph in its own style (load)
- case principles/inheritance.md: a repeatForSequence's value and index are fixed: a drag moves only the coordinates that don't read them (load)
- case principles/inheritance.md: a repeatForSequence's value and index take a drag with fixed="false" on it, and what is computed from them follows (load)
- case principles/inheritance.md: an extend of a fixed math written fixed="false", and extends of that extend, in a fixed paragraph or not, are all fixed (load)
- case principles/inheritance.md: an extend of a sequence's entry or a repeat's value is fixed, a copy of it or of that extend isn't, nor an extend of an entry of a sequence written fixed="false" (load)
- case principles/interaction.md: a circle's center or a point it goes through, and a point's coords or content, whose coordinates read one value (step 3)
- case principles/interaction.md: a drag back through a product writes a decimal in a math, and an entry keeps the kind of number typed (step 1)
- case principles/interaction.md: a drag back through a product writes a decimal in the input, not a fraction (step 1)
- case principles/interaction.md: a list of vectors of one, two and three coordinates, written in it, keeps each entry's own, shown, referred to, dragged and written (step 1)
- case principles/interaction.md: a math input bound to an angle, or to a math made from one, changes the math the angle is made from, or its radians or degrees; one its points measure changes nothing (load)
- case principles/interaction.md: a point following a math changes dimension with it, and then takes edits of its new dimension alone (step 1)
- case principles/interaction.md: a point's coordinate written as a product, typed, keeps the kind of number typed, and dragged, writes a decimal (step 2)
- case principles/interaction.md: a shape reading a tuple written in LaTeX whole and by its x moves rigidly by where its attracted vertex lands, rigid or not (step 1)
- case principles/interaction.md: a vertex of a polygon, a polyline, a triangle or a rectangle, or a whole polygon, whose coordinates read one value (step 7)
- case principles/interaction.md: a whole rectangle whose corners' writes disagree deforms, and a rigid one doesn't move (step 2)
- case principles/interaction.md: an entry through a product keeps the kind of number typed, in a math (step 2)
- case principles/interaction.md: an entry through a product keeps the kind of number typed, in a math input (step 2)
- case principles/interaction.md: arithmetic on tuples written to a list of vectors, to an entry, to its tail or to the whole list, is written as the coordinates it gives (load)
- case principles/interaction.md: arithmetic on tuples, typed or a newValue, is written as the coordinates it gives, or refused when it gives another number of them (load)
- case principles/interaction.md: the tail of an entry of a list of vectors keeps the entry's dimension (step 1)
- case principles/interaction.md: writes that differ by rounding alone, to a math written in LaTeX, agree: the shape moves rigidly, rigid or not (step 1)
- case principles/lists.md: a boolean made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is (load)
- case principles/lists.md: a copy or an extend of a list writing displayDigits fills in what an entry doesn't set, and copies keep the source's settings and the entry's own (load)
- case principles/lists.md: a list input's value is a list of maths, its entries and count, summed, in brackets, in a list and a blank with a warning outside brackets (load)
- case principles/lists.md: a math made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is (load)
- case principles/lists.md: a math made from an entry of a list that is a coordinate, a sequence's entry or an entry of a fixed list is fixed, or fixed in place, as that is, in a sort of the list or beside a value too (load)
- case principles/lists.md: a mathList reading a repeat of rounds, an extend of it or two of its entries shows each round's digits (load)
- case principles/lists.md: a number made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is (load)
- case principles/lists.md: a number with no value is NaN, which has no numerical value, so it is ordered by its text, and equals nothing, another NaN included; a number made from a blank is a blank, through a reload (load)
- case principles/lists.md: a text made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is (load)
- case principles/lists.md: a text, or a list of texts, in a list of booleans is a blank with a warning, as in a `<boolean>` (load)
- case principles/lists.md: an angle, an interval or a matrix in a copy of a list of booleans is false with a warning, and so is a sequence by reference, as beside a reference to it in a list (load)
- case principles/lists.md: an empty list shows nothing, is a blank in a math, sums to 0 with a warning, counts 0, and adds nothing to a list (load)
- case principles/lists.md: an entry of a list or a sort of another list's entries follows its source's fixed, and which entry an index picks (load)
- case principles/lists.md: an entry whose own displayDigits follow an input is shown with them in the list and by index, and a copy of it holds its value with them (step 1)
- case principles/lists.md: in a list writing no display setting, a round and a math input's value show their own digits; a list's displayDigits decides over them (load)
- case principles/names.md: a child whose name is also a property's is what its name reaches, in the paragraph, its extend and its copy, bare as on a tag (load)
- case principles/names.md: a function call left unclosed evaluates nothing, so its $$ is an error, and the closed call inside it is evaluated (load)
- case principles/names.md: a row of a matrix refuses a number, or a row of another length, typed into an input bound to it (pinned; no principle states it) (load)
- case principles/names.md: a row of a matrix takes a row of its length from an input, in a math, a math input and a list's entry (load)
- case principles/names.md: names in the iteration an input picks, and a point and a coordinate of its line that inputs pick, follow the inputs and the iterations as they come and go (step 2)
- case principles/names.md: one index selects a row of a matrix as a vector, in a `<matrix>`, a math, a math input or a matrix input, after value and matrix too (load)
- case principles/properties.md: a div in a span doesn't interrupt its count (load)
- case principles/properties.md: a section in an extend of a div is numbered where it is shown (load)
- case principles/properties.md: sections in a solution are numbered from 1, through a div, and the count around it goes on (load)
- case principles/properties.md: the value and an entry of an unordered math are new values, compared in order (load)
- case principles/properties.md: the value of an entry of a list or a collect is shown though the entry is hidden, and a tag made from it has none of the entry's style or hide (load)
- case principles/references.md: a choice input and its extends, one named and one disabled, share one selection, which a bare reference shows too, through a reload (load)
- case principles/references.md: a missing point's coordinate is a blank in a paragraph, a math and a text (load)
- case principles/references.md: a number from a conditionalContent of texts follows the case shown (step 1)
- case principles/references.md: a number from a text holding a spelling a number doesn't read, or only spaces, is missing, with an info (load)
- case principles/references.md: a number from a text input stays missing, with an info, while each text typed is no number, through a reload (load)
- case principles/references.md: a number from a text input that holds a word is missing, with an info (load)
- case principles/references.md: a number from a text of an expression, or of a word, is missing, with an info (load)
- case principles/references.md: a point extending the vertex an input picks, with a label of its own naming the index, follows it; while no vertex is picked, the point and its label are missing (step 2)
- case principles/references.md: a point from a choice input stays missing, with an info, while each choice made is no tuple, though another is one, through a reload (load)
- case principles/references.md: a point from a conditional of tuples and a math from it follow the case shown, a drag writes that case, and a copied point keeps the case it was made from, through a reload (step 1)
- case principles/references.md: a point from a math input or a choice input that holds no tuple is missing, with an info (load)
- case principles/references.md: a point from a math stays missing, with one info, while each value typed is no tuple, through a reload (load)
- case principles/references.md: a point from a math that is no tuple, by extend or by copy, is missing, with an info (load)
- case principles/references.md: a point from an entry of a list that holds a math input or a math of one stays missing, with an info, while each value typed is no tuple, through a reload (load)
- case principles/references.md: a point from the submitted responses of an answer with one response is missing, with an info, before a submission, and one from its current responses is that response (load)
- case principles/references.md: a point from the value property of a math input has its coordinates, or is missing, with an info, while the value is no tuple (load)
- case principles/references.md: a tag made from the choice of a choice input shows a blank before a choice, and the choice after (load)
- case principles/references.md: a text from an iteration and a math from a list entry stay missing, with an info at each, while each index typed, or none, names nothing, through a reload (load)
- case principles/references.md: a value added in an extend of a chart is read as the chart's own are, a number one more and a boolean a type mix, a warning at it, through a reload (load)
- case principles/references.md: an input reached by an index stays a blank, with an info, while each index typed names nothing, through a reload (load)
- case principles/references.md: an ion in a number or a boolean is a blank with a warning (load)
- case principles/references.md: each kind of tag made from what a case holds is missing, with an info, while the case isn't shown, unlike the tag written empty (load)
- case principles/references.md: in a value tag's content, a line, a function, a label or an m a tag can't read is a blank with a warning, written there or by reference (load)
- case principles/references.md: in an answer with no input, a reference in a condition and the extend written out are the same responses, and one marked as the response is the only one (load)
- case principles/repeats.md: points written from copies of a repeat's value, and from a copy of a number that reads it, take a drag except where the copied number reads the value, and come back as they were (step 5)
- case principles/types.md: a choice input whose choices are all maths has math values (load)
- case principles/types.md: a number response computed from a blank is recorded as a blank, and one with no value as NaN (load)
- case principles/types.md: a piece that doesn't parse is a blank, with a warning at the tag holding it, and a piece ＿ a blank with none, through a reload (load)
- case principles/types.md: a property with no value now is a missing response of its type, a text or a number, and earns nothing (load)
- case principles/types.md: a response that may be missing has its entry's type, and is recorded as a missing value of it (load)
- case principles/types.md: a value read inside a math, a floor or a sum in an award is recorded as the number, math, boolean or text it is, and a missing one as a missing value of its type (load)
- case principles/types.md: an award comparing two entries of a list at a repeat's index records both and credits them when equal, one past the end missing (step 1)
- case principles/values.md: a blank entry of a list in a repeat is a blank by its path from outside, in a number and on a tag, and equals nothing (load)
- case principles/values.md: a boolean in an expression of a number, an integer, a sum, a list of numbers or the maths of a repeat is a type mix, and so is a list of booleans in a math (load)
- case principles/values.md: a list of booleans in a list of maths, and a list of maths, points or vectors in a boolean, are type mixes; an entry counted or compared, and two lists compared, are not (load)
- case principles/values.md: a list tag made from a blank entry holds that one blank, until the entry has a value (load)
- case principles/values.md: a list's blank entry is a blank wherever it is read, makes the list equal to nothing, and is kept by a copy of it (load)
- case principles/values.md: a list's entry, by an index written or followed, a point's coordinate and a value in an iteration, each referenced in a paragraph, are what a collect finds there (load)
- case principles/values.md: a number among a sum's items is shown with the sum's digits beside a blank, whatever made the blank (load)
- case principles/values.md: a number operator over a list with a blank entry is a blank, and a count counts the entry (load)
- case principles/values.md: a number whose content is a blank is a blank, by name, as its value, in a tag made from it, whole or in an expression, until it has a value (load)
- case principles/values.md: a point whose attributes give every coordinate it has uses no blank content, and one short of a coordinate is a blank (load)
- case principles/values.md: a point, a vector and a shape made from a blank entry of a list are blanks, and so are the shape's measures, until it has a value (load)
- case principles/values.md: a point's content from an input, of one coordinate, is overridden by x, an info while it is; of two, it gives y (load)
- case principles/values.md: a point's content whose value has one coordinate is overridden by x, an info while it is, and gives y when it has two (load)
- case principles/values.md: a vector whose attributes give every component uses no blank content; its content is used beside a head and a tail (load)
- case principles/values.md: a vector whose head or tail is a blank point is a blank, unless its other attributes give it, and so are a point, a vector and a circle placed by one (load)
- case principles/values.md: a vector's content from an input, of one coordinate, is overridden by x, an info while it is; of two, it gives y (load)
- case principles/values.md: a vector's content whose value has one coordinate is overridden by x, an info while it is, and gives y when it has two (load)
- case principles/values.md: an image's aspectRatio not written is a blank, takes a value from an input bound to it, and is a blank once cleared; a copy made before keeps the blank, through a reload (load)
- case principles/values.md: an image's aspectRatio written and then cleared through an input bound to it is a blank wherever it is read, until it has a value again; a copy made before keeps its value (step 1)
- case principles/values.md: in a repeat, a point or a vector whose content is an entry a list doesn't have is a blank, and one with a blank as a coordinate holds it (load)
- case principles/values.md: the value of a choice input whose chosen choice is no longer shown is a blank, which equals nothing (load)
- case principles/values.md: valueOnBlank replaces a blank an author wrote, and not a text that isn't a number, which is NaN (load)
- case principles/values.md: y or z alone gives at least two coordinates, content and a displacement of one value give one, and x alone drags in the plane (load)
- case tags/animateFromSequence.md: a change of animationInterval while it runs applies from the next step, not the one under way (step 4)
- case tags/animateFromSequence.md: a written animationOn starts it at load, moving the target to the value nearest it (load)
- case tags/animateFromSequence.md: an animationInterval that a value gives as 0 or less is read as not written, with an info while it is (load)
- case tags/answer.md: a list input in a case not shown is an empty list response, current and submitted (load)
- case tags/answer.md: a set compares as a set under matchByExactPositions, which there is a warning (step 1)
- case tags/answer.md: numAwardsCredited read from an input, 1 using the largest credit and more adding up the largest, at most 1 (step 3)
- case tags/answer.md: the input added is reached by the answer, and what is typed in it is the response, as typed (load)
- case tags/answer.md: two empty lists are equal in a when, whatever its settings (step 1)
- case tags/answer.md: with selectMultiple, none chosen gives 0, even where no choice is right (step 2)
- case tags/aside.md: postponeRendering changes no value read elsewhere (load)
- case tags/boolean.md: a boolean's text is in the document's language, and its value isn't (load)
- case tags/boolean.md: a chain holds when each adjacent pair does, whatever the signs (load)
- case tags/boolean.md: a text written to a boolean takes the words of the document's language (load)
- case tags/boolean.md: NaN equals nothing, another NaN and itself included (load)
- case tags/boolean.md: the allowed error is a part of the larger number, so order doesn't matter (load)
- case tags/callAction.md: a section, a tabular and a stickyGroup take addChildren too (load)
- case tags/chart.md: a chart with no type draws nothing, with a warning, and keeps its data (load)
- case tags/chart.md: a hidden series isn't a series of the chart, and a hidden chart keeps its series (load)
- case tags/chart.md: a reference to a number list is the chart's data, its categories a reference to a text list (load)
- case tags/chart.md: a series made from an empty math list grows by one value per click, and a reload keeps it (step 1)
- case tags/chart.md: a type that names no chart is an error at the attribute (load)
- case tags/chart.md: a value beside a series is a warning at the chart, and isn't data (load)
- case tags/chart.md: an extend keeps its source's type and data (load)
- case tags/chart.md: categories written as words, by reference, or none (load)
- case tags/chart.md: references to single numbers side by side in each series (load)
- case tags/chart.md: settings written and left to their defaults (load)
- case tags/chart.md: single numbers side by side are the values, in the order written (load)
- case tags/chart.md: the series are numbered on from the chart's style, and a written one is kept (load)
- case tags/chart.md: the title, a hidden title, and the title of a hidden chart (load)
- case tags/chart.md: the type is a keyword in any letter case (load)
- case tags/chart.md: the values follow a number the reader enters (load)
- case tags/circle.md: three points written in a line make no circle, with a warning (load)
- case tags/circle.md: three through points, one constrained to a grid, dragged whole and through the extends (step 4)
- case tags/circle.md: two through points, one constrained to a grid, dragged whole and through the extends (step 6)
- case tags/codeEditor.md: a code editor a change is written back to isn't marked changed (step 1)
- case tags/derivative.md: it takes its function's variables, in their order, as its inputs (load)
- case tags/derivative.md: of a function and of a math whose formula is a tuple (load)
- case tags/derivative.md: of a parabola through its minimum, again and again, and with respect to its variable (load)
- case tags/fractionInput.md: the properties of a fraction input, and a change from elsewhere marks nothing (step 1)
- case tags/functionIterates.md: a count from a math input that goes below 0 is an info, and as if not written (step 1)
- case tags/functionIterates.md: a formula, variables and an initial value from math inputs, blank with an info until all three have one size (load)
- case tags/functionIterates.md: a numerical function's iterates after one outside its domain are blanks (load)
- case tags/functionIterates.md: an initial value from a math input that changes size, an info at function (step 1)
- case tags/functionIterates.md: read as numbers, the iterates from one outside the domain on are blanks (load)
- case tags/functionIterates.md: the iterates in a math are a blank, with a warning (load)
- case tags/graph.md: a boolean input's anchor, position, draggable, disabled, fixed and fixLocation from inputs, and inputs bound to each of them (step 6)
- case tags/graph.md: a bound that isn't a number and a scale that isn't positive are refused (step 1)
- case tags/graph.md: a callAction and a triggerSet take their anchor, position and draggable from inputs or bound to inputs, and fixLocation and fixed hold them as they hold a text (step 9)
- case tags/graph.md: a grid of two spacings written as products, read from inputs, is an info while they are empty or one isn't positive (load)
- case tags/graph.md: a math's anchor, position, draggable, fixed and fixLocation from inputs, and inputs bound to each of them (step 6)
- case tags/graph.md: a number's anchor, position, draggable, fixed and fixLocation from inputs, and inputs bound to each of them (step 6)
- case tags/graph.md: a text input's anchor, position, draggable, disabled, fixed and fixLocation from inputs, and inputs bound to each of them (step 6)
- case tags/graph.md: an update-value button's anchor, position, draggable, disabled, fixed and fixLocation from inputs, and inputs bound to them (step 6)
- case tags/graph.md: the axis labels changed through inputs, kept on reload (step 1)
- case tags/graph.md: the display settings changed through inputs, kept on reload (step 3)
- case tags/indexOf.md: a NaN target equals no item, an item that is NaN included, so it gives 0 (load)
- case tags/label.md: a label of an m takes a change to its value in the m (load)
- case tags/label.md: a label of one math takes a change to its value, text or latex in the math (load)
- case tags/label.md: a label of text and math takes no change to its value, text or latex, with a warning at each input (load)
- case tags/label.md: a point's label of one math, or one m, takes LaTeX typed or from an updateValue, with or without its delimiters (load)
- case tags/line.md: a line through one point twice, written, is no line, with a warning (load)
- case tags/line.md: a line through two points a reader drags onto each other is no line, with an info (load)
- case tags/line.md: a number written into the equation takes the drag (step 1)
- case tags/lineSegment.md: a midpoint written through an input translates the segment, also one with a coordinate that isn't a number (load)
- case tags/lineSegment.md: a point extending an endpoint of a segment placed by a midpoint is the endpoint, dragged alone (step 3)
- case tags/lineSegment.md: a segment placed by a slope and no length, dragged straight down, writes back Infinity and keeps the drop through a reload (step 1)
- case tags/lineSegment.md: a vertical segment placed by a slope and a length, dragged, keeps the slope Infinity and puts the direction in the length's sign (step 1)
- case tags/lineSegment.md: the slope of a segment with a coordinate that is blank or isn't a number is a blank (load)
- case tags/mathInput.md: a clamped integer written as the content takes an entry rounded and clamped, and refuses one that isn't a number (step 3)
- case tags/mathInput.md: a prefill entered again with a LaTeX space before it is no change (load)
- case tags/mathInput.md: an empty number written as the content takes an entry evaluated, and refuses one that isn't a number (step 4)
- case tags/mathInput.md: an entry in an input bound to another's immediate value changes that input alone (step 2)
- case tags/mathInput.md: an input bound to a fixed math holds what is typed until it is entered, and then snaps back, an emptied one too (step 1)
- case tags/matrixInput.md: a resize from elsewhere marks nothing (step 1)
- case tags/matrixInput.md: an updateValue of the input with a matrix of another size resizes it (step 1)
- case tags/matrixInput.md: bound by a reference child, its boxes are the math's entries and its size the math's (load)
- case tags/matrixInput.md: bound to another matrix input, a resize resizes that one (step 1)
- case tags/number.md: a missing operand typed into an input a number reads is a blank, with no diagnostic (step 1)
- case tags/number.md: convertBoolean of false is as if it weren't written (load)
- case tags/parabola.md: a blank vertex makes a blank parabola, until the vertex has a value (load)
- case tags/parabola.md: a point goes to the nearest point of y = x², and a drag rests on it (load)
- case tags/parabola.md: a vertex and a point, the point dragged, a coefficient changed, the vertex dragged (load)
- case tags/parabola.md: a vertex or through written on an extend replaces the source's (load)
- case tags/parabola.md: a vertex, and a vertex with a point (load)
- case tags/parabola.md: an index selects a through point, and one from an input that names none is a blank (load)
- case tags/parabola.md: displayDigits on the parabola rounds its coefficients, equation and vertex (load)
- case tags/parabola.md: fixLocation or fixed: a coefficient typed snaps back (load)
- case tags/parabola.md: flipFunction on a parabola is an error at the attribute, and the parabola is made without it (load)
- case tags/parabola.md: points a reader can drag, standing above each other, make no parabola, with an info (load)
- case tags/parabola.md: points written that no parabola passes through make none, with a warning at through (load)
- case tags/parabola.md: the coefficients, the equation, the vertex and the through points (load)
- case tags/parabola.md: through no point, one, two, three, and three on a line (load)
- case tags/parabola.md: through three points, a point dragged, a coefficient or the vertex changed (load)
- case tags/parabola.md: through two points, a coefficient or the vertex changed, a point dragged, a reload, and the points together (load)
- case tags/parabola.md: with no point or one, a coefficient or the vertex changed, and the point dragged (load)
- case tags/point.md: a coordinate may be complex, written or typed (step 1)
- case tags/shortDescription.md: a chart can be decorative (load)
- case tags/shortDescription.md: a chart is named by its short description (load)
- case tags/shortDescription.md: a chart's short description follows a text input's value (load)
- case tags/slider.md: a slider is labeled by its label, or by its name (load)
- case tags/solution.md: a paragraph in a solution in an extended section is reached through the extend's name (load)
- case tags/solution.md: an extended solution shows its own paragraph after the source's, each reached through its name (load)
- case tags/spreadsheet.md: a cell extended from a place of a grid that empties is missing while the place isn't there, and back when it is (load)
- case tags/spreadsheet.md: the width written on a column is its property (load)
- case tags/table.md: rows written in a table make one tabular, and the title stays the table's (load)
- case tags/vector.md: a vector of one dimension is dragged along its one axis, by its head, its tail or whole (step 2)

## shows differ in a docs example (136)

- example concepts/essentialConcepts.mdx#97d533b67f (load)
- example concepts/references.mdx#2e54e44bfc (load)
- example concepts/references.mdx#98cb0e30ca (load)
- example reference/animateFromSequence.mdx#17c39dd849 (load)
- example reference/answer.mdx#0e5abc8a4b (load)
- example reference/bestFitLine.mdx#122835f366 (load)
- example reference/bestFitLine.mdx#249835da9a (load)
- example reference/bestFitLine.mdx#2fc40efb28 (load)
- example reference/bestFitLine.mdx#3f0c990020 (load)
- example reference/bestFitLine.mdx#44f4c154b5 (load)
- example reference/bestFitLine.mdx#579ff89366 (load)
- example reference/bestFitLine.mdx#860e94963d (load)
- example reference/bestFitLine.mdx#93df60f465 (load)
- example reference/bestFitLine.mdx#b1d1bf4af7 (load)
- example reference/bestFitLine.mdx#c744023328 (load)
- example reference/bestFitLine.mdx#dd1f638533 (load)
- example reference/bestFitLine.mdx#f98664fe50 (load)
- example reference/bestFitLine.mdx#ff84918db9 (load)
- example reference/blockQuote.mdx#67a894e7fa (load)
- example reference/blockQuote.mdx#ccb8e035c3 (load)
- example reference/chart.mdx#07e56601a4 (load)
- example reference/chart.mdx#1bab837cd7 (load)
- example reference/chart.mdx#2e0e5e7811 (load)
- example reference/chart.mdx#30bb5fbbd3 (load)
- example reference/chart.mdx#49d29c45c1 (load)
- example reference/chart.mdx#599f94acf2 (load)
- example reference/chart.mdx#5f55945300 (load)
- example reference/chart.mdx#61e4d3e993 (load)
- example reference/chart.mdx#7fd64d97c4 (load)
- example reference/chart.mdx#93a5911983 (load)
- example reference/chart.mdx#9a4cac0c66 (load)
- example reference/chart.mdx#af33d179a2 (load)
- example reference/chart.mdx#d5a2d81f13 (load)
- example reference/chart.mdx#d7e963f587 (load)
- example reference/chart.mdx#e72a0e4189 (load)
- example reference/chart.mdx#f407dfa984 (load)
- example reference/column_table.mdx#2dbb3e34ef (load)
- example reference/count.mdx#8d9f211bf0 (load)
- example reference/displayDoenetML.mdx#68d640a243 (load)
- example reference/displayDoenetML.mdx#753ae0d4b0 (load)
- example reference/displayDoenetML.mdx#c47b8f11f9 (load)
- example reference/div.mdx#9f4dc97b83 (load)
- example reference/eigenDecomposition.mdx#0404b53d78 (load)
- example reference/eigenDecomposition.mdx#e1b410f547 (load)
- example reference/example.mdx#4d7d3cb802 (load)
- example reference/example.mdx#74099ddc5a (load)
- example reference/example.mdx#aae1ea480a (load)
- example reference/example.mdx#d2c38e6a64 (load)
- example reference/example.mdx#d63b29d786 (load)
- example reference/example.mdx#dbb2c0122f (load)
- example reference/exercise.mdx#28c9867480 (load)
- example reference/exercise.mdx#3b1642765f (load)
- example reference/exercise.mdx#52536a42ec (load)
- example reference/exercise.mdx#52d2e7a440 (load)
- example reference/exercise.mdx#843b44e2d1 (load)
- example reference/figure.mdx#8a22a46d1b (load)
- example reference/graph.mdx#8e8a2d17e1 (load)
- example reference/image.mdx#52d4d97725 (load)
- example reference/intComma.mdx#9da306c17b (load)
- example reference/integer.mdx#4ba5ea0a23 (load)
- example reference/integer.mdx#a3e07053c6 (load)
- example reference/isNumber.mdx#d281bd81b6 (load)
- example reference/latex.mdx#c2a2ab82fb (load)
- example reference/li.mdx#445a605394 (load)
- example reference/lorem.mdx#5cbe6bf634 (load)
- example reference/lorem.mdx#6010ac3610 (load)
- example reference/lorem.mdx#af6935a81f (load)
- example reference/lorem.mdx#af9a4e16d8 (load)
- example reference/lorem.mdx#c41e3201ce (load)
- example reference/mathInput.mdx#4efac63c51 (load)
- example reference/mathInput.mdx#d830b32878 (load)
- example reference/mathInput.mdx#d84fe8031c (load)
- example reference/mean.mdx#744f4db60c (load)
- example reference/median.mdx#d3b23b18d7 (load)
- example reference/number.mdx#2d980d1afb (load)
- example reference/objectives.mdx#5cf3659392 (load)
- example reference/orbitalDiagram.mdx#69472d0782 (load)
- example reference/orbitalDiagramInput.mdx#02204269f7 (load)
- example reference/orbitalDiagramInput.mdx#28fff6ed71 (load)
- example reference/orbitalDiagramInput.mdx#2a0abdbb07 (load)
- example reference/orbitalDiagramInput.mdx#4a74f6b89e (load)
- example reference/orbitalDiagramInput.mdx#62f4ca59ce (load)
- example reference/orbitalDiagramInput.mdx#a88df7c3f2 (load)
- example reference/orbitalDiagramInput.mdx#b8b35d8825 (load)
- example reference/orbitalDiagramInput.mdx#e332e9708c (load)
- example reference/paginator.mdx#9455344f1c (load)
- example reference/paginator.mdx#b1b145df35 (load)
- example reference/paginator.mdx#cb74f4d834 (load)
- example reference/paginatorControls.mdx#cb74f4d834 (load)
- example reference/parabola.mdx#02f44826e7 (load)
- example reference/parabola.mdx#755d73edc7 (load)
- example reference/parabola.mdx#82cd1471d3 (load)
- example reference/parabola.mdx#972c956dfd (load)
- example reference/parabola.mdx#b7dd1b265c (load)
- example reference/parabola.mdx#e13fc05f23 (load)
- example reference/parabola.mdx#e4e368fd5a (load)
- example reference/parabola.mdx#f2a2cf3f54 (load)
- example reference/paragraphs.mdx#c7c836a8d3 (load)
- example reference/paragraphs.mdx#d5a4caff78 (load)
- example reference/paragraphs.mdx#e8d38478ba (load)
- example reference/problem.mdx#6f8b3ac5c2 (load)
- example reference/problem.mdx#d55c0e010a (load)
- example reference/proof.mdx#18dc9c3313 (load)
- example reference/proof.mdx#9136f577b1 (load)
- example reference/sbsGroup.mdx#fecc01d88a (load)
- example reference/section.mdx#35afb6e02a (load)
- example reference/section.mdx#935f568983 (load)
- example reference/section.mdx#b6818e9ba9 (load)
- example reference/section.mdx#c6942ebf96 (load)
- example reference/section.mdx#ee0b84a213 (load)
- example reference/sideBySide.mdx#11e5773586 (load)
- example reference/sideBySide.mdx#974e951d33 (load)
- example reference/slider.mdx#6507a3c1fd (load)
- example reference/sort.mdx#0feaa19247 (load)
- example reference/stack.mdx#c12f5fb6e8 (load)
- example reference/stickyGroup.mdx#11ec70a085 (load)
- example reference/stickyGroup.mdx#45cfea36f1 (load)
- example reference/stickyGroup.mdx#4ec51ccad1 (load)
- example reference/stickyGroup.mdx#83c2f1c576 (load)
- example reference/stickyGroup.mdx#88733c5d6a (load)
- example reference/stickyGroup.mdx#c73b818f3b (load)
- example reference/subsection.mdx#0450a20b2b (load)
- example reference/subsection.mdx#90a057850a (load)
- example reference/subsection.mdx#936259c09f (load)
- example reference/subsection.mdx#cf2ab16ac5 (load)
- example reference/subsubsection.mdx#0d07de9d26 (load)
- example reference/subsubsection.mdx#862181eee1 (load)
- example reference/subsubsection.mdx#b580708e9a (load)
- example reference/tabular.mdx#9315eb150b (load)
- example reference/tally.mdx#ca714701f7 (load)
- example reference/textInput.mdx#08213df71f (load)
- example reference/triggerSet.mdx#46aa0b040a (load)
- example reference/ul.mdx#df0aaf907c (load)
- example reference/variance.mdx#64a1f98073 (load)
- example reference/video.mdx#14f941a76a (load)
- example reference/video.mdx#daaa8bdf98 (load)

## shows: the cells core differs from the case, marked (26)

- case principles/copies.md: a copy and a copyWithState, made later, of a name in a case of a conditional's extend keep the case they were made from and what is typed in them, through reloads (step 2)
- case principles/copies.md: a copy of an extend that writes variable does not take the variables of the source (load)
- case principles/copies.md: a copyWithState of an extend of a repeat as a list pastes the repeat, not linked to the repeat's values, through a reload (step 1)
- case principles/copies.md: a point copied with state from what a conditional shows keeps the math it was made from as the case changes, through a reload (step 1)
- case principles/copies.md: content written in a copy of a property replaces the value it held (load)
- case principles/copies.md: content written in a copy of a sum, a product, a mean or a max replaces the source's (load)
- case principles/copies.md: the displayDigits of a copy of an extend is the source's, or the one the extend writes, also in a copied paragraph (load)
- case principles/lists.md: a list of one where one value is read is a blank, with a warning, and false as a boolean's content (load)
- case principles/lists.md: a list of points, vectors or m's given to a function gives their values, a point is one argument (load)
- case principles/lists.md: a sequence among a point's coordinates, referenced or written there, is its items as its length changes, none with the infos, through a reload (load)
- case principles/lists.md: asList on a repeat, on an extend of it, through a reference to it and on an extend of its paragraph, is still read (load)
- case principles/lists.md: one drag of a sorted point past its neighbor keeps moving the point it started on (step 1)
- case principles/references.md: an angle from a text of LaTeX without isLatex is missing, as a math from it is, with an info, and with isLatex is its measure (load)
- case principles/references.md: of two captions in a figure, the last is used (load)
- case tags/collect.md: a tag built on componentType is collected (load)
- case tags/convertSetToList.md: the empty set converted adds nothing where it is used, counts 0, no term in a sum, no entry in a list (load)
- case tags/m.md: a block tag in an m, an me or an md's row isn't drawn, with a warning at the tag holding it (load)
- case tags/math.md: E has no numerical value (load)
- case tags/mathInput.md: removeStrings applies to a prefillLatex, which is shown as written (load)
- case tags/mathInput.md: the value has a math's properties (step 2)
- case tags/number.md: a blank in a math written in a number that an input writes to is an info at the number (load)
- case tags/periodicSet.md: with no period it is a blank, and its period a blank (load)
- case tags/pluralize.md: in Spanish, the text is unchanged, with a warning, and pluralForm still works (load)
- case tags/spreadsheet.md: what a reader types is read through the cell as its text, its math and its number (load)
- case tags/tally.md: a category NaN counts no number with no value, which equals nothing, with an info; with type text, the number is the text NaN, which it counts (load)
- case tags/tally.md: a number with no value is NaN, which equals nothing, another NaN included, so it is no category and isn't counted (load)

## a step fails on one core (17)

- case principles/inheritance.md: a graph with fixLocation holds an iteration's point against a drag and a bound input
- case principles/interaction.md: a drag of an entry of a list of points of two and three coordinates keeps its point's dimension
- case principles/interaction.md: a drag of an entry of a list of vectors of two and three components keeps its vector's dimension
- case tags/point.md: a coordinate of a repeat's points reads their other coordinate, and a drag writes it
- case tags/rectangle.md: with preserveSimilarity it scales about the vertex or the point rotateAround names, and only down to minShrink
- case tags/repeat.md: a drag of a literal point changes it in its iteration only
- case tags/repeat.md: a drag of a point whose x is the index moves only its y, which goes to the entry it reads
- case tags/repeat.md: a drag of an iteration's point lands in the list entry its template reads
- case tags/repeat.md: a drag that writes a value read from outside moves every iteration
- case tags/repeat.md: a drag through the coordinates of the value lands in the authored list's entry
- case tags/repeat.md: a drag through the index is refused
- case tags/repeat.md: a drag writes each coordinate back to the value outside it reads, and every iteration follows
- case tags/repeat.md: a drag writes the entry the template reads and its iteration's literal, kept through a reload
- case tags/repeat.md: a dragged literal is its iteration's own, through a shrink, a regrow and a reload
- case tags/repeat.md: a dragged literal is kept while the repeat is shorter, and through a reload
- case tags/repeat.md: an index into a number item is a blank coordinate, which takes no drag
- case tags/repeat.md: an iteration holding one point is a target of a trigger as the point is; the whole repeat is not

## js fails to load (8)

- case principles/diagnostics.md: a rectangle whose corner names nothing is an error, and the rest of the document shows
- case principles/names.md: an attribute on a copy of a module reading the copy's own attribute is a cycle, and the rest renders
- case principles/names.md: six numbers, each reading its own hide, are an error at each, and the rest renders
- case tags/answer.md: a subset of the reals, written or extended, is recorded as its subset
- case tags/feedback.md: a choice's own feedbacks is a list, its codes' texts first, empty while it isn't submitted
- case tags/functionIterates.md: with no function, an error and no iterates
- case tags/matrixInput.md: a negative size is an error at the attribute
- case tags/sequence.md: with all four written, length is ignored, with a warning at it

## shows: the cells core differs from the case, not marked (3)

- case principles/placement.md: a declared number written with no value is true, which it doesn't take, so an error at it and the default holds, and a declared text so written is the text true (load)
- case principles/saving.md: a math, a number or a text with no anchor written, dragged by its anchor, keeps it through a reload, and what reads the anchor reads it as a point (step 5)
- case principles/saving.md: a reload restores a sort a typed value made sort again, and the input bound to its entry (step 5)

## cells fails to load (2)

- case principles/copies.md: a list of numbers or maths given to a copyWithState of a module, and reaching what a choice of numbers inside leaves out, is a warning, and the choice stays, through a reload
- case principles/diagnostics.md: an index that isn't math, after a name that names nothing or that two components have, doesn't stop the document

## Kinds drawn by one core alone, in documents that show the same

| kind | documents |
| --- | ---: |
| drawn by the JavaScript core alone: span | 479 |
| drawn by the cells core alone: span | 460 |
| drawn by the JavaScript core alone: math | 235 |
| drawn by the cells core alone: text | 103 |
| drawn by the cells core alone: point | 98 |
| drawn by the cells core alone: mathInput | 96 |
| drawn by the cells core alone: math | 96 |
| drawn by the cells core alone: number | 69 |
| drawn by the JavaScript core alone: cascade | 62 |
| drawn by the cells core alone: div | 59 |
| drawn by the JavaScript core alone: latex | 43 |
| drawn by the cells core alone: animateFromSequence | 39 |
| drawn by the JavaScript core alone: matrix | 39 |
| drawn by the JavaScript core alone: number | 30 |
| drawn by the cells core alone: indexOf | 23 |
| drawn by the cells core alone: searchSorted | 23 |
| drawn by the JavaScript core alone: atom | 21 |
| drawn by the cells core alone: vector | 20 |
| drawn by the JavaScript core alone: interval | 18 |
| drawn by the JavaScript core alone: cascadeMessage | 18 |
| drawn by the JavaScript core alone: odeSystem | 18 |
| drawn by the JavaScript core alone: label | 15 |
| drawn by the JavaScript core alone: endpoint | 11 |
| drawn by the JavaScript core alone: ion | 9 |
| drawn by the JavaScript core alone: part | 8 |
| drawn by the JavaScript core alone: feedback | 8 |
| drawn by the cells core alone: feedback | 7 |
| drawn by the JavaScript core alone: equilibriumPoint | 7 |
| drawn by the JavaScript core alone: tage | 6 |
| drawn by the cells core alone: line | 5 |
| drawn by the cells core alone: substitute | 5 |
| drawn by the JavaScript core alone: subsetOfReals | 5 |
| drawn by the JavaScript core alone: term | 5 |
| drawn by the cells core alone: alert | 5 |
| drawn by the JavaScript core alone: text | 4 |
| drawn by the cells core alone: angle | 4 |
| drawn by the JavaScript core alone: sbsGroup | 4 |
| drawn by the cells core alone: stack | 4 |
| drawn by the JavaScript core alone: electronConfiguration | 4 |
| drawn by the cells core alone: tag | 4 |
