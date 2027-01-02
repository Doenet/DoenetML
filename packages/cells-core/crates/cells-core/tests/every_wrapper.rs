//! What an element looks for among its children it finds through every wrapper
//! (PLACEMENT-1.1), or the document says that it doesn't: for each parent and
//! part below, the document with the part in a wrapper shows what it shows
//! with the part written there, or has a diagnostic that one has not. A part
//! left out with no message loses an award, a card or a label an author wrote.
//!
//! A tag that reads a new part of its own needs a row here.

use cells_core::components::ComponentType;
use cells_core::testing::{par_map, test_utils::load};
use cells_core::view::{DisplayFlags, View};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// A parent and its part, a document with the parent, `%` where the part goes,
/// and the part.
const PARTS: &[(&str, &str, &str)] = &[
    (
        "choiceInput/choice",
        r#"<answer name="a"><choiceInput name="x"><choice>q</choice>%</choiceInput></answer><p>$a.creditAchieved $x.numChoices $x</p>"#,
        r#"<choice credit="1">o</choice>"#,
    ),
    (
        "choiceInput/label",
        r#"<choiceInput name="x"><choice>q</choice>%</choiceInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "choiceInput/shortDescription",
        r#"<choiceInput name="x"><choice>q</choice>%</choiceInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "choiceInput/description",
        r#"<choiceInput name="x"><choice>q</choice>%</choiceInput>"#,
        r#"<description>LL</description>"#,
    ),
    (
        "choiceInput shuffle/choice",
        r#"<choiceInput name="x"><shuffle><choice>q</choice>%</shuffle></choiceInput><p>$x.numChoices</p>"#,
        r#"<choice>o</choice>"#,
    ),
    (
        "choiceInput sort/choice",
        r#"<choiceInput name="x"><sort><choice>q</choice>%</sort></choiceInput><p>$x.numChoices</p>"#,
        r#"<choice>o</choice>"#,
    ),
    (
        "choice/math",
        r#"<choiceInput name="x"><choice>q %</choice></choiceInput><p>$x</p>"#,
        r#"<math>t</math>"#,
    ),
    (
        "answer/choice",
        r#"<answer name="a"><choice name="q">q</choice>%</answer><p>$a.creditAchieved</p>"#,
        r#"<choice credit="1">o</choice>"#,
    ),
    (
        "answer/award",
        r#"<answer name="a"><mathInput name="m"/>%</answer><p>$a.creditAchieved</p>"#,
        r#"<award><when>$m=1</when></award>"#,
    ),
    (
        "answer/award content",
        r#"<answer name="a">%</answer><p>$a.creditAchieved</p>"#,
        r#"<award>1</award>"#,
    ),
    (
        "answer/2nd award",
        r#"<answer name="a"><mathInput name="m"/><award>2</award>%</answer><p>$a.creditAchieved</p>"#,
        r#"<award credit="0.5">1</award>"#,
    ),
    (
        "answer/math",
        r#"<answer name="a">%</answer><p>$a.creditAchieved</p>"#,
        r#"<math>1</math>"#,
    ),
    (
        "answer/text",
        r#"<answer name="a">%</answer><p>$a.creditAchieved</p>"#,
        r#"<text>u</text>"#,
    ),
    (
        "answer/mathInput",
        r#"<answer name="a">%<award>1</award></answer><p>$a.creditAchieved</p>"#,
        r#"<mathInput name="m"/>"#,
    ),
    (
        "answer/label",
        r#"<answer name="a">1%</answer>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "answer/shortDescription",
        r#"<answer name="a"><award>1</award>%</answer>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "answer/considerAsResponses",
        r#"<math name="k">7</math><answer name="a">%<award><when>$k=7</when></award></answer><p>$a.submittedResponses</p>"#,
        r#"<considerAsResponses>$k</considerAsResponses>"#,
    ),
    (
        "considerAsResponses/ref",
        r#"<math name="k">7</math><math name="j">8</math><answer name="a"><considerAsResponses>$j %</considerAsResponses><award><when>$k=7 and $j=8</when></award></answer><p>$a.submittedResponses</p>"#,
        r#"<math>$k</math>"#,
    ),
    (
        "award/when",
        r#"<answer name="a"><mathInput name="m"/><award>%</award></answer><p>$a.creditAchieved</p>"#,
        r#"<when>$m=1</when>"#,
    ),
    (
        "award/math",
        r#"<answer name="a"><mathInput name="m"/><award>%</award></answer><p>$a.creditAchieved</p>"#,
        r#"<math>1</math>"#,
    ),
    (
        "award/text",
        r#"<answer name="a"><textInput name="m"/><award>%</award></answer><p>$a.creditAchieved</p>"#,
        r#"<text>u</text>"#,
    ),
    (
        "when/math",
        r#"<answer name="a"><mathInput name="m"/><award><when>$m=%</when></award></answer><p>$a.creditAchieved</p>"#,
        r#"<math>1</math>"#,
    ),
    (
        "when/boolean",
        r#"<answer name="a"><mathInput name="m"/><award><when>$m=1 and %</when></award></answer><p>$a.creditAchieved</p>"#,
        r#"<boolean>true</boolean>"#,
    ),
    (
        "boolean/math",
        r#"<boolean name="x">1=%</boolean>"#,
        r#"<math>1</math>"#,
    ),
    (
        "boolean/boolean",
        r#"<boolean name="x">not %</boolean>"#,
        r#"<boolean>false</boolean>"#,
    ),
    (
        "mathInput/label",
        r#"<mathInput name="x">%</mathInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "mathInput/shortDescription",
        r#"<mathInput name="x">%</mathInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "textInput/label",
        r#"<textInput name="x">%</textInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "textInput/shortDescription",
        r#"<textInput name="x">%</textInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "booleanInput/label",
        r#"<booleanInput name="x">%</booleanInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "booleanInput/shortDescription",
        r#"<booleanInput name="x">%</booleanInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "matrixInput/label",
        r#"<matrixInput name="x">%</matrixInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "matrixInput/shortDescription",
        r#"<matrixInput name="x">%</matrixInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "fractionInput/label",
        r#"<fractionInput name="x">%</fractionInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "fractionInput/shortDescription",
        r#"<fractionInput name="x">%</fractionInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "slider/label",
        r#"<slider name="x">%</slider><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "slider/shortDescription",
        r#"<slider name="x">%</slider>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "orbitalDiagramInput/label",
        r#"<orbitalDiagramInput name="x">%</orbitalDiagramInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "orbitalDiagramInput/shortDescription",
        r#"<orbitalDiagramInput name="x">%</orbitalDiagramInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "subsetOfRealsInput/label",
        r#"<subsetOfRealsInput name="x">%</subsetOfRealsInput><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "subsetOfRealsInput/shortDescription",
        r#"<subsetOfRealsInput name="x">%</subsetOfRealsInput>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "mathInput/description",
        r#"<mathInput name="x">%</mathInput>"#,
        r#"<description>LL</description>"#,
    ),
    (
        "slider/number",
        r#"<slider name="x" type="text">a %</slider>"#,
        r#"<text>b</text>"#,
    ),
    (
        "slider/number2",
        r#"<slider name="x"><number>1</number>%</slider>"#,
        r#"<number>2</number>"#,
    ),
    (
        "mathInput/math",
        r#"<mathInput name="x">%</mathInput><p>$x</p>"#,
        r#"<math>t</math>"#,
    ),
    (
        "matching/match",
        r#"<matching name="x" shuffleOrder="false"><match><premise>a</premise><response>b</response></match>%</matching>"#,
        r#"<match><premise>c</premise><response>d</response></match>"#,
    ),
    (
        "matching/premise",
        r#"<matching name="x" shuffleOrder="false"><match><premise>a</premise><response>b</response></match>%</matching>"#,
        r#"<premise>c</premise>"#,
    ),
    (
        "matching/response",
        r#"<matching name="x" shuffleOrder="false"><match><premise>a</premise><response>b</response></match>%</matching>"#,
        r#"<response>c</response>"#,
    ),
    (
        "match/premise",
        r#"<matching name="x" shuffleOrder="false"><match><premise>a</premise><response>b</response></match><match>%<response>d</response></match></matching>"#,
        r#"<premise>c</premise>"#,
    ),
    (
        "match/response",
        r#"<matching name="x" shuffleOrder="false"><match><premise>a</premise><response>b</response></match><match><premise>c</premise>%</match></matching>"#,
        r#"<response>d</response>"#,
    ),
    (
        "matching/label",
        r#"<matching name="x" shuffleOrder="false">%<match><premise>a</premise><response>b</response></match></matching>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "matching/shortDescription",
        r#"<matching name="x" shuffleOrder="false">%<match><premise>a</premise><response>b</response></match></matching>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "cardSort/card",
        r#"<cardSort name="x" shuffleOrder="false"><pile><card>a</card><card>b</card></pile>%</cardSort>"#,
        r#"<card>c</card>"#,
    ),
    (
        "cardSort/pile",
        r#"<cardSort name="x" shuffleOrder="false"><card>c</card>%</cardSort>"#,
        r#"<pile><card>a</card><card>b</card></pile>"#,
    ),
    (
        "pile/card",
        r#"<cardSort name="x" shuffleOrder="false"><pile><card>a</card>%</pile><card>c</card></cardSort>"#,
        r#"<card>b</card>"#,
    ),
    (
        "cardSort/label",
        r#"<cardSort name="x" shuffleOrder="false">%<pile><card>a</card><card>b</card></pile></cardSort>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "parsons/block",
        r#"<parsons name="x" shuffle="false"><block>a</block>%</parsons>"#,
        r#"<block>b</block>"#,
    ),
    (
        "anyOrder/block",
        r#"<parsons name="x" shuffle="false"><block>z</block><anyOrder><block>a</block>%</anyOrder></parsons>"#,
        r#"<block>b</block>"#,
    ),
    (
        "parsons/anyOrder",
        r#"<parsons name="x" shuffle="false"><block>z</block>%</parsons>"#,
        r#"<anyOrder><block>a</block><block>b</block></anyOrder>"#,
    ),
    (
        "parsons/label",
        r#"<parsons name="x" shuffle="false">%<block>z</block><block>y</block></parsons>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "pretzel/problem",
        r#"<pretzel name="x"><problem><statement>s</statement><givenAnswer>1</givenAnswer></problem>%</pretzel>"#,
        r#"<problem><statement>t</statement><givenAnswer>2</givenAnswer></problem>"#,
    ),
    (
        "pretzel problem/givenAnswer",
        r#"<pretzel name="x"><problem><statement>s</statement><givenAnswer>1</givenAnswer></problem><problem><statement>t</statement>%</problem></pretzel>"#,
        r#"<givenAnswer>2</givenAnswer>"#,
    ),
    (
        "pretzel problem/statement",
        r#"<pretzel name="x"><problem><statement>s</statement><givenAnswer>1</givenAnswer></problem><problem>%<givenAnswer>2</givenAnswer></problem></pretzel>"#,
        r#"<statement>t</statement>"#,
    ),
    (
        "section/title",
        r#"<section name="x">%<p>b</p></section><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "problem/title",
        r#"<problem name="x">%<p>b</p></problem><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "exercise/title",
        r#"<exercise name="x">%<p>b</p></exercise><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "aside/title",
        r#"<aside name="x">%<p>b</p></aside><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "proof/title",
        r#"<proof name="x">%<p>b</p></proof><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "objectives/title",
        r#"<objectives name="x">%<p>b</p></objectives><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "paragraphs/title",
        r#"<paragraphs name="x">%<p>b</p></paragraphs><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "theorem/title",
        r#"<theorem name="x">%<p>b</p></theorem><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "page/title",
        r#"<page name="x">%<p>b</p></page><p>$x.title</p>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "problem/introduction",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<introduction>i</introduction>"#,
    ),
    (
        "problem/conclusion",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<conclusion>i</conclusion>"#,
    ),
    (
        "problem/hint",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<hint>i</hint>"#,
    ),
    (
        "problem/solution",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<solution>i</solution>"#,
    ),
    (
        "problem/statement",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<statement>i</statement>"#,
    ),
    (
        "problem/p",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<p>i</p>"#,
    ),
    (
        "problem/problem",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<problem><p>i</p></problem>"#,
    ),
    (
        "problem/answer",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<answer>1</answer>"#,
    ),
    (
        "problem/feedback",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<feedback>i</feedback>"#,
    ),
    (
        "problem/section",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<section><p>i</p></section>"#,
    ),
    (
        "problem/aside",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<aside>i</aside>"#,
    ),
    (
        "problem/ol",
        r#"<problem name="x"><p>b</p>%</problem><p>$x.creditAchieved</p>"#,
        r#"<ol><li>i</li></ol>"#,
    ),
    (
        "section/problem list",
        r#"<section name="x" asList><problem><p>u</p></problem>%</section>"#,
        r#"<problem><p>i</p></problem>"#,
    ),
    (
        "problems/problem",
        r#"<problems name="x"><problem><p>u</p></problem>%</problems>"#,
        r#"<problem><p>i</p></problem>"#,
    ),
    (
        "exercises/exercise",
        r#"<exercises name="x"><exercise><p>u</p></exercise>%</exercises>"#,
        r#"<exercise><p>i</p></exercise>"#,
    ),
    (
        "hint/title",
        r#"<hint name="x">%<p>b</p></hint>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "solution/title",
        r#"<solution name="x">%<p>b</p></solution>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "section/cascade",
        r#"<cascade name="x"><section><answer name="a">1</answer></section>%</cascade>"#,
        r#"<section><p>i</p></section>"#,
    ),
    (
        "cascade/message",
        r#"<cascade name="x">%<section><answer name="a">1</answer></section><section><p>i</p></section></cascade>"#,
        r#"<cascadeMessage>MM</cascadeMessage>"#,
    ),
    (
        "problem/answer credit",
        r#"<problem name="x" sectionWideCheckWork><answer name="b">2</answer>%</problem><p>$x.creditAchieved</p>"#,
        r#"<answer name="a">1</answer>"#,
    ),
    (
        "paginator/page",
        r#"<paginator name="x"><page><p>a</p></page>%</paginator><p>$x.numPages</p>"#,
        r#"<page><p>b</p></page>"#,
    ),
    (
        "objectives/ol",
        r#"<objectives name="x"><introduction>k</introduction>%</objectives>"#,
        r#"<ol><li>i</li></ol>"#,
    ),
    ("ol/li", r#"<ol name="x"><li>a</li>%</ol>"#, r#"<li>b</li>"#),
    ("ul/li", r#"<ul name="x"><li>a</li>%</ul>"#, r#"<li>b</li>"#),
    (
        "ol/label",
        r#"<ol name="x">%<li>a</li></ol>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "tabular/row",
        r#"<tabular name="x"><row><cell>a</cell></row>%</tabular>"#,
        r#"<row><cell>b</cell></row>"#,
    ),
    (
        "row/cell",
        r#"<tabular name="x"><row><cell>a</cell>%</row></tabular>"#,
        r#"<cell>b</cell>"#,
    ),
    (
        "table/title",
        r#"<table name="x">%<tabular><row><cell>a</cell></row></tabular></table>"#,
        r#"<title>TT</title>"#,
    ),
    (
        "table/tabular",
        r#"<table name="x"><title>t</title>%</table>"#,
        r#"<tabular><row><cell>a</cell></row></tabular>"#,
    ),
    (
        "figure/caption",
        r#"<figure name="x">%<graph/></figure>"#,
        r#"<caption>CC</caption>"#,
    ),
    (
        "figure/graph",
        r#"<figure name="x"><caption>CC</caption>%</figure>"#,
        r#"<graph><point>(1,2)</point></graph>"#,
    ),
    (
        "figure/image",
        r#"<figure name="x"><caption>CC</caption>%</figure>"#,
        r#"<image source="doenet:cid=1" decorative/>"#,
    ),
    (
        "spreadsheet/row",
        r#"<spreadsheet name="x" minNumRows="2" minNumColumns="2"><row><cell>a</cell></row>%</spreadsheet>"#,
        r#"<row><cell>b</cell></row>"#,
    ),
    (
        "spreadsheet row/cell",
        r#"<spreadsheet name="x" minNumRows="2" minNumColumns="2"><row><cell>a</cell>%</row></spreadsheet>"#,
        r#"<cell>b</cell>"#,
    ),
    (
        "spreadsheet/column",
        r#"<spreadsheet name="x" minNumRows="2" minNumColumns="2"><column><cell>a</cell></column>%</spreadsheet>"#,
        r#"<column><cell>b</cell></column>"#,
    ),
    (
        "spreadsheet/cell",
        r#"<spreadsheet name="x" minNumRows="2" minNumColumns="2">%</spreadsheet>"#,
        r#"<cell rowNum="2" colNum="1">b</cell>"#,
    ),
    (
        "spreadsheet/cellBlock",
        r#"<spreadsheet name="x" minNumRows="2" minNumColumns="2">%</spreadsheet>"#,
        r#"<cellBlock rowNum="2" colNum="1"><row><cell>b</cell></row></cellBlock>"#,
    ),
    (
        "sideBySide/panel",
        r#"<sideBySide name="x"><p>a</p>%</sideBySide><p>$x.widths</p>"#,
        r#"<p>b</p>"#,
    ),
    (
        "sideBySide/stack",
        r#"<sideBySide name="x"><p>a</p>%</sideBySide><p>$x.widths</p>"#,
        r#"<stack><p>b</p><p>c</p></stack>"#,
    ),
    (
        "sbsGroup/sideBySide",
        r#"<sbsGroup name="x" gap="5"><sideBySide><p>a</p><p>a</p></sideBySide>%</sbsGroup>"#,
        r#"<sideBySide><p>b</p><p>c</p></sideBySide>"#,
    ),
    (
        "stack/p",
        r#"<sideBySide name="x"><stack><p>a</p>%</stack><p>z</p></sideBySide>"#,
        r#"<p>b</p>"#,
    ),
    (
        "math/math",
        r#"<math name="x">a+%</math>"#,
        r#"<math>b</math>"#,
    ),
    (
        "number/number",
        r#"<number name="x">1+%</number>"#,
        r#"<number>2</number>"#,
    ),
    (
        "text/text",
        r#"<text name="x">a %</text>"#,
        r#"<text>b</text>"#,
    ),
    (
        "sum/number",
        r#"<p><sum name="x"><number>4</number>%</sum></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "max/number",
        r#"<p><max name="x"><number>4</number>%</max></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "mean/number",
        r#"<p><mean name="x"><number>4</number>%</mean></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "count/number",
        r#"<p><count name="x"><number>4</number>%</count></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "product/number",
        r#"<p><product name="x"><number>4</number>%</product></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "gcd/number",
        r#"<p><gcd name="x"><number>4</number>%</gcd></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "sort/number",
        r#"<p><sort name="x"><number>4</number>%</sort></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "shuffle/number",
        r#"<p><shuffle name="x"><number>4</number>%</shuffle></p>"#,
        r#"<number>4</number>"#,
    ),
    (
        "cumulativeSum/number",
        r#"<p><cumulativeSum name="x"><number>4</number>%</cumulativeSum></p>"#,
        r#"<number>6</number>"#,
    ),
    (
        "list/math",
        r#"<p><list name="x"><math>a</math>%</list></p><p>$x[2]</p>"#,
        r#"<math>b</math>"#,
    ),
    (
        "numberList/number",
        r#"<p><numberList name="x"><number>1</number>%</numberList></p><p>$x[2]</p>"#,
        r#"<number>2</number>"#,
    ),
    (
        "mathList/math",
        r#"<p><mathList name="x"><math>1</math>%</mathList></p><p>$x[2]</p>"#,
        r#"<math>2</math>"#,
    ),
    (
        "textList/text",
        r#"<p><textList name="x"><text>1</text>%</textList></p><p>$x[2]</p>"#,
        r#"<text>2</text>"#,
    ),
    (
        "matrix/row",
        r#"<matrix name="x"><row>1 2</row>%</matrix>"#,
        r#"<row>3 4</row>"#,
    ),
    (
        "matrix row/math",
        r#"<matrix name="x"><row><math>1</math>%</row></matrix>"#,
        r#"<math>2</math>"#,
    ),
    (
        "matrix/column",
        r#"<matrix name="x"><column>1 2</column>%</matrix>"#,
        r#"<column>3 4</column>"#,
    ),
    (
        "md/mrow",
        r#"<md name="x"><mrow>a</mrow>%</md>"#,
        r#"<mrow>b</mrow>"#,
    ),
    ("m/math", r#"<m name="x">a+%</m>"#, r#"<math>b</math>"#),
    (
        "piecewiseFunction/function",
        r#"<piecewiseFunction name="x"><function domain="(0,1)">x</function>%</piecewiseFunction><p>$$x(2)</p>"#,
        r#"<function domain="(1,3)">x^2</function>"#,
    ),
    (
        "function/label",
        r#"<graph><function name="x">x%</function></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "function/math",
        r#"<function name="x">%</function><p>$$x(3)</p>"#,
        r#"<math>x^2</math>"#,
    ),
    (
        "derivative/function",
        r#"<derivative name="x">%</derivative>"#,
        r#"<function>x^2</function>"#,
    ),
    (
        "odeSystem/rhs",
        r#"<odeSystem name="x" initialConditions="1" number="1">%</odeSystem>"#,
        r#"<rightHandSide>x</rightHandSide>"#,
    ),
    (
        "evaluate",
        r#"<evaluate name="x" function="$f" input="3"/><function name="f">%</function>"#,
        r#"<math>x^2</math>"#,
    ),
    (
        "graph/point",
        r#"<graph name="x">%</graph>"#,
        r#"<point>(1,2)</point>"#,
    ),
    (
        "graph/line",
        r#"<graph name="x">%</graph>"#,
        r#"<line through="(1,2) (3,4)"/>"#,
    ),
    (
        "graph/xLabel",
        r#"<graph name="x">%</graph>"#,
        r#"<xLabel>XX</xLabel>"#,
    ),
    (
        "graph/yLabel",
        r#"<graph name="x">%</graph>"#,
        r#"<yLabel>YY</yLabel>"#,
    ),
    (
        "graph/shortDescription",
        r#"<graph name="x">%</graph>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "graph/description",
        r#"<graph name="x">%</graph>"#,
        r#"<description>LL</description>"#,
    ),
    (
        "graph/legend",
        r#"<graph name="x">%</graph>"#,
        r#"<legend><label>u</label></legend>"#,
    ),
    (
        "graph/annotations",
        r#"<graph name="x">%</graph>"#,
        r#"<annotations><annotation ref="$x" text="t"/></annotations>"#,
    ),
    (
        "graph/text",
        r#"<graph name="x">%</graph>"#,
        r#"<text>u</text>"#,
    ),
    (
        "graph/mathInput",
        r#"<graph name="x">%</graph>"#,
        r#"<mathInput/>"#,
    ),
    (
        "point/label",
        r#"<graph><point name="x">(1,2)%</point></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "circle/label",
        r#"<graph><circle name="x">%</circle></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "text/label",
        r#"<graph><text name="x">hi%</text></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "math/label",
        r#"<graph><math name="x">t%</math></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "line/label",
        r#"<graph><line name="x" through="(1,2) (3,4)">%</line></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "polygon/label",
        r#"<graph><polygon name="x" vertices="(1,2) (3,4) (5,7)">%</polygon></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "polyline/label",
        r#"<graph><polyline name="x" vertices="(1,2) (3,4) (5,7)">%</polyline></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "vector/label",
        r#"<graph><vector name="x" head="(1,2)">%</vector></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "lineSegment/label",
        r#"<graph><lineSegment name="x" endpoints="(1,2) (3,4)">%</lineSegment></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "ray/label",
        r#"<graph><ray name="x" through="(1,2)" endpoint="(0,0)">%</ray></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "curve/label",
        r#"<graph><curve name="x" through="(1,2) (3,4) (5,7)">%</curve></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "angle/label",
        r#"<graph><angle name="x" through="(1,2) (3,4) (5,7)">%</angle></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "triangle/label",
        r#"<graph><triangle name="x" >%</triangle></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "rectangle/label",
        r#"<graph><rectangle name="x" >%</rectangle></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "regularPolygon/label",
        r#"<graph><regularPolygon name="x" >%</regularPolygon></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "parabola/label",
        r#"<graph><parabola name="x" >%</parabola></graph><p>$x.label</p>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "legend/label",
        r#"<graph name="x"><line through="(1,2) (3,4)"/><line through="(1,2) (3,9)"/><legend><label>u</label>%</legend></graph>"#,
        r#"<label>w</label>"#,
    ),
    (
        "point/constrainToGrid",
        r#"<graph><point name="x">(1.2,2.3)%</point></graph><p>$x</p>"#,
        r#"<constrainToGrid/>"#,
    ),
    (
        "point/constrainTo",
        r#"<graph><line name="l">y=0</line><point name="x">(1.2,2.3)%</point></graph><p>$x</p>"#,
        r#"<constrainTo>$l</constrainTo>"#,
    ),
    (
        "constrainTo/line",
        r#"<graph><point name="x">(1.2,2.3)<constrainTo>%</constrainTo></point></graph><p>$x</p>"#,
        r#"<line>y=0</line>"#,
    ),
    (
        "attractTo/line",
        r#"<graph><point name="x">(1.2,0.1)<attractTo>%</attractTo></point></graph><p>$x</p>"#,
        r#"<line>y=0</line>"#,
    ),
    (
        "curve/bezierControls",
        r#"<graph><curve name="x" through="(1,2) (3,4)">%</curve></graph><p>$x.controlVectors</p>"#,
        r#"<bezierControls><vector>(1,5)</vector></bezierControls>"#,
    ),
    (
        "bezierControls/controlVectors",
        r#"<graph><curve name="x" through="(1,2) (3,4)"><bezierControls>%</bezierControls></curve></graph><p>$x.controlVectors</p>"#,
        r#"<controlVectors>(1,5)</controlVectors>"#,
    ),
    (
        "curve/function",
        r#"<graph><curve name="x">%</curve></graph>"#,
        r#"<function>x^2</function>"#,
    ),
    (
        "intersection/line",
        r#"<graph><line name="l">y=0</line><intersection name="x">$l %</intersection></graph>"#,
        r#"<line>y=x-1</line>"#,
    ),
    (
        "slopeField/function",
        r#"<graph><slopeField name="x">%</slopeField></graph>"#,
        r#"<function variables="x y">x</function>"#,
    ),
    (
        "regionBetweenCurves/function",
        r#"<graph><regionBetweenCurves name="x" boundaryValues="0 1"><function>x</function>%</regionBetweenCurves></graph>"#,
        r#"<function>x^2</function>"#,
    ),
    (
        "annotations/annotation",
        r#"<graph name="x"><point name="A">(1,2)</point><annotations>%</annotations></graph>"#,
        r#"<annotation ref="$A" text="t"/>"#,
    ),
    (
        "chart/series",
        r#"<chart name="x" type="bar"><label>h</label><series>1 2</series>%</chart>"#,
        r#"<series>3 4</series>"#,
    ),
    (
        "chart/label",
        r#"<chart name="x" type="bar">1 2%</chart>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "chart/number",
        r#"<chart name="x" type="bar">1 %</chart>"#,
        r#"<number>2</number>"#,
    ),
    (
        "series/number",
        r#"<chart name="x" type="bar"><series><number>1</number>%</series></chart>"#,
        r#"<number>2</number>"#,
    ),
    (
        "series/label",
        r#"<chart name="x" type="bar"><series>1 2%</series></chart>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "chart/xLabel",
        r#"<chart name="x" type="bar">1 2%</chart>"#,
        r#"<xLabel>LL</xLabel>"#,
    ),
    (
        "summaryStatistics/list",
        r#"<summaryStatistics name="x"><number>1</number>%</summaryStatistics><p>$x.mean</p>"#,
        r#"<number>5</number>"#,
    ),
    (
        "image/shortDescription",
        r#"<image name="x" source="doenet:cid=1">%</image>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "image/description",
        r#"<image name="x" source="doenet:cid=1"><shortDescription>LL</shortDescription>%</image>"#,
        r#"<description>LL</description>"#,
    ),
    (
        "video/shortDescription",
        r#"<video name="x" youtube="abc">%</video>"#,
        r#"<shortDescription>LL</shortDescription>"#,
    ),
    (
        "select/option",
        r#"<select name="x" numToSelect="2"><option><p>a</p></option>%</select>"#,
        r#"<option><p>a</p></option>"#,
    ),
    (
        "conditionalContent/case",
        r#"<conditionalContent name="x">%<else>n</else></conditionalContent>"#,
        r#"<case condition="true">y</case>"#,
    ),
    (
        "conditionalContent/else",
        r#"<conditionalContent name="x"><case condition="false">y</case>%</conditionalContent>"#,
        r#"<else>n</else>"#,
    ),
    (
        "triggerSet/updateValue",
        r#"<number name="n">1</number><triggerSet name="t"><label>g</label>%</triggerSet><p>$n</p>"#,
        r#"<updateValue target="$n" newValue="5"/>"#,
    ),
    (
        "triggerSet/label",
        r#"<number name="n">1</number><triggerSet name="t">%<updateValue target="$n" newValue="5"/></triggerSet>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "updateValue/label",
        r#"<number name="n">1</number><updateValue name="t" target="$n" newValue="5">%</updateValue>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "callAction/label",
        r#"<answer name="a">1</answer><callAction name="t" target="$a" actionName="submitAnswer">%</callAction>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "callAction/child",
        r#"<section name="a"><p>q</p></section><callAction name="t" target="$a" actionName="addChildren"><p>u</p>%</callAction>"#,
        r#"<p>v</p>"#,
    ),
    (
        "repeat/body",
        r#"<repeat name="x" for="1 2">a%</repeat>"#,
        r#"<text>b</text>"#,
    ),
    (
        "styleDefinitions/def",
        r#"<setup>%</setup><graph><point name="x" styleNumber="7">(1,2)</point></graph><p>$x.styleDescription</p>"#,
        r#"<styleDefinition styleNumber="7" markerColor="green"/>"#,
    ),
    (
        "feedback",
        r#"<answer name="a"><award>1</award></answer>%"#,
        r#"<feedback condition="$a.creditAchieved=1">FF</feedback>"#,
    ),
    (
        "feedbackDefinitions",
        r#"%<answer name="a"><award feedbackCodes="qq">1</award></answer><p>$a.feedbacks</p>"#,
        r#"<feedbackDefinition code="qq" text="custom"/>"#,
    ),
    (
        "ion/",
        r#"<ionicCompound name="x">%<ion symbol="Cl" charge="-1"/></ionicCompound>"#,
        r#"<ion symbol="Na" charge="1"/>"#,
    ),
    (
        "ionicCompound/atom",
        r#"<ionicCompound name="x"><atom symbol="Na"/>%</ionicCompound>"#,
        r#"<atom symbol="Cl"/>"#,
    ),
    ("footnote", r#"<p>a%</p>"#, r#"<footnote>FN</footnote>"#),
    (
        "li/label",
        r#"<ol name="x"><li>%a</li></ol>"#,
        r#"<label>LL</label>"#,
    ),
    (
        "extractMath",
        r#"<extractMathOperator name="x">%</extractMathOperator>"#,
        r#"<math>a+b</math>"#,
    ),
    (
        "substitute",
        r#"<substitute name="x" match="a" replacement="c">%</substitute>"#,
        r#"<math>a+b</math>"#,
    ),
    (
        "collect",
        r#"<collect from="$g" componentType="math"/><group name="g"><math>a</math>%</group>"#,
        r#"<math>b</math>"#,
    ),
    (
        "solveEquations/math",
        r#"<solveEquations name="x" variables="q">%</solveEquations>"#,
        r#"<math>q=3</math>"#,
    ),
    (
        "subsetOfReals/math",
        r#"<subsetOfReals name="x">%</subsetOfReals>"#,
        r#"<math>(1,2)</math>"#,
    ),
    (
        "tally/text",
        r#"<tally name="x"><text>a</text>%</tally>"#,
        r#"<text>b</text>"#,
    ),
    ("pegboard", r#"<graph name="x">%</graph>"#, r#"<pegboard/>"#),
    (
        "stickyGroup/label",
        r#"<graph><stickyGroup name="x"><point>(1,2)</point>%</stickyGroup></graph>"#,
        "<label>LL</label>",
    ),
    (
        "derivative/label",
        r#"<graph><derivative name="x"><function>x^2</function>%</derivative></graph>"#,
        "<label>LL</label>",
    ),
    (
        "clampFunction/label",
        r#"<graph><clampFunction name="x"><function>x^2</function>%</clampFunction></graph>"#,
        "<label>LL</label>",
    ),
    (
        "wrapFunctionPeriodic/label",
        r#"<graph><wrapFunctionPeriodic name="x"><function>x^2</function>%</wrapFunctionPeriodic></graph>"#,
        "<label>LL</label>",
    ),
    (
        "bestFitLine/label",
        r#"<graph><bestFitLine name="x"><point>(1,2)</point><point>(3,5)</point>%</bestFitLine></graph>"#,
        "<label>LL</label>",
    ),
    (
        "equilibriumPoint/label",
        r#"<graph><equilibriumPoint name="x">(1,2)%</equilibriumPoint></graph>"#,
        "<label>LL</label>",
    ),
    (
        "equilibriumLine/label",
        r#"<graph><equilibriumLine name="x" through="(1,2) (3,4)">%</equilibriumLine></graph>"#,
        "<label>LL</label>",
    ),
    (
        "equilibriumCurve/label",
        r#"<graph><equilibriumCurve name="x" through="(1,2) (3,4) (5,7)">%</equilibriumCurve></graph>"#,
        "<label>LL</label>",
    ),
    (
        "endpoint/label",
        r#"<graph><endpoint name="x">(1,2)%</endpoint></graph>"#,
        "<label>LL</label>",
    ),
    (
        "piecewiseFunction/label",
        r#"<graph><piecewiseFunction name="x"><function domain="(0,1)">x</function>%</piecewiseFunction></graph>"#,
        "<label>LL</label>",
    ),
    (
        "regionHalfPlane/label",
        r#"<graph><regionHalfPlane name="x">y &gt; x%</regionHalfPlane></graph>"#,
        "<label>LL</label>",
    ),
    (
        "regionBetweenCurves/label",
        r#"<graph><regionBetweenCurves name="x"><function>x^2</function><function>x</function>%</regionBetweenCurves></graph>"#,
        "<label>LL</label>",
    ),
    (
        "regionBetweenCurveXAxis/label",
        r#"<graph><regionBetweenCurveXAxis name="x" function="x^2">%</regionBetweenCurveXAxis></graph>"#,
        "<label>LL</label>",
    ),
    (
        "cobwebPolyline/label",
        r#"<graph><cobwebPolyline name="x" function="x^2" numPoints="3">%</cobwebPolyline></graph>"#,
        "<label>LL</label>",
    ),
];

/// The ways a part reaches its parent: what is written before the document,
/// and in the part's place (`%` the part).
const WAYS: &[(&str, &str, &str)] = &[
    ("group", "", "<group>%</group>"),
    ("module", "", "<module>%</module>"),
    ("repeat", "", r#"<repeat for="1">%</repeat>"#),
    (
        "case",
        "",
        r#"<conditionalContent condition="true">%</conditionalContent>"#,
    ),
    (
        "live case",
        r#"<booleanInput name="bbb" prefill="true"/>"#,
        r#"<conditionalContent condition="$bbb">%</conditionalContent>"#,
    ),
    ("option", "", "<select><option>%</option></select>"),
    (
        "pick",
        "",
        "<select><option>%</option><option>%</option></select>",
    ),
    (
        "live repeat",
        r#"<number name="kkk">1</number>"#,
        r#"<repeatForSequence length="$kkk">%</repeatForSequence>"#,
    ),
    (
        "reference",
        r#"<setup><group name="ggg">%</group></setup>"#,
        "$ggg",
    ),
    (
        "copied group",
        r#"<setup><group name="ggg">%</group></setup>"#,
        r#"<group copy="$ggg"/>"#,
    ),
    (
        "copied module",
        r#"<setup><module name="ggg">%</module></setup>"#,
        r#"<module copy="$ggg"/>"#,
    ),
];

/// What is known to show otherwise with no message, by part and ways, as the
/// current core does unless it says so; no way is every one.
const KNOWN: &[(&str, &[&str])] = &[
    // The input is the answer's only through a group, and one of its own is
    // made beside it.
    (
        "answer/mathInput",
        &["repeat", "live repeat", "copied module"],
    ),
    // The parser makes each problem of a pretzel where it is written there.
    ("pretzel/problem", &[]),
    // What is not written there is made once the solution is opened.
    ("solution/title", &[]),
    // The annotation is drawn, though said to name nothing. Not so there.
    ("annotations/annotation", &["reference"]),
    ("graph/annotations", &["reference"]),
    // The feedback shows with no heading. Not so there.
    (
        "problem/feedback",
        &["reference", "copied group", "copied module"],
    ),
    // The button is drawn in the input. Not so there.
    ("problem/answer credit", &["reference"]),
    // A load alone does not settle a style in a case: a session does.
    ("styleDefinitions/def", &["case", "live case"]),
];

/// The document as it is drawn, without what numbers its elements, and the
/// codes of its diagnostics.
fn shown(source: &str) -> Result<(Value, Vec<&'static str>), String> {
    let doc = load(source).map_err(|e| e.to_string())?;
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    let tree = View::new(&doc, DisplayFlags::default(), HashMap::new()).tree(&doc);
    let tree = serde_json::to_value(tree).unwrap();
    let elements = tree["elements"].as_object().unwrap();
    Ok((nested(&elements["0"], elements), codes))
}

/// The properties that hold elements' numbers.
const HELD: [&str; 5] = ["children", "title", "captionChild", "blocks", "places"];

/// `v` with each child's element in place of its number, and without what
/// numbers one or names it.
fn nested(v: &Value, elements: &Map<String, Value>) -> Value {
    let within = |v: &Value| nested(v, elements);
    match v {
        // A label read by name is a text or a label, with its words its value
        // or its content, as it is made.
        Value::Object(of)
            if of
                .get("type")
                .is_some_and(|ty| ty == "label" || ty == "text") =>
        {
            match of.get("properties").map_or(&Value::Null, |p| &p["value"]) {
                Value::String(text) if !text.is_empty() => text.clone().into(),
                _ => (of
                    .get("children")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten())
                .filter_map(Value::as_str)
                .collect::<String>()
                .into(),
            }
        }
        Value::Object(of) => (of.iter())
            .filter(|(k, _)| {
                !(matches!(k.as_str(), "node" | "id" | "position" | "madeByReference")
                    || ["Id", "Ids", "Idx"].iter().any(|end| k.ends_with(end)))
            })
            .map(|(k, v)| {
                let held = HELD.contains(&k.as_str());
                (
                    k.clone(),
                    if held {
                        held_in(v, elements)
                    } else {
                        within(v)
                    },
                )
            })
            .collect(),
        Value::Array(of) => of.iter().map(within).collect(),
        _ => v.clone(),
    }
}

/// `v` with the elements it numbers.
fn held_in(v: &Value, elements: &Map<String, Value>) -> Value {
    match v {
        Value::Number(n) => {
            (elements.get(&n.to_string())).map_or(Value::Null, |e| nested(e, elements))
        }
        Value::Array(of) => of.iter().map(|v| held_in(v, elements)).collect(),
        Value::Object(of) => (of.iter())
            .map(|(k, v)| (k.clone(), held_in(v, elements)))
            .collect(),
        _ => v.clone(),
    }
}

#[test]
fn a_part_in_a_wrapper_is_found_or_told_of() {
    let rows: Vec<(&str, &str, &str, usize)> = (PARTS.iter())
        .flat_map(|&(name, doc, part)| (0..WAYS.len()).map(move |w| (name, doc, part, w)))
        .collect();
    let found = par_map(&rows, |&(name, doc, part, w)| {
        let (way, before, wrapped) = WAYS[w];
        let source = |before: &str, held: &str| format!("{before}{}", doc.replace('%', held));
        // What is written before it is no part of what is compared.
        let plain = source(&before.replace('%', ""), part);
        let (plain, told) = shown(&plain).unwrap_or_else(|e| panic!("{name}: {e}"));
        let wrapped = source(&before.replace('%', part), &wrapped.replace('%', part));
        let (view, codes) = shown(&wrapped).unwrap_or_else(|e| panic!("{wrapped}: {e}"));
        let silent = view != plain && codes.iter().all(|code| told.contains(code));
        silent.then_some((name, way))
    });
    let found: Vec<(&str, &str)> = found.into_iter().flatten().collect();
    let known = |(name, way): &(&str, &str)| {
        (KNOWN.iter()).any(|(n, ways)| n == name && (ways.is_empty() || ways.contains(way)))
    };
    let new: Vec<_> = found.iter().filter(|f| !known(f)).collect();
    assert!(new.is_empty(), "left out with no message: {new:#?}");
    let fixed: Vec<_> = (KNOWN.iter())
        .flat_map(|(n, ways)| match ways.is_empty() {
            true => WAYS.iter().map(|w| (*n, w.0)).collect::<Vec<_>>(),
            false => ways.iter().map(|w| (*n, *w)).collect(),
        })
        .filter(|k| !found.contains(k))
        .collect();
    assert!(fixed.is_empty(), "no longer left out: {fixed:#?}");
}

/// Every tag with a label of its own is among them. A section's is its number.
#[test]
fn each_tag_with_a_label_has_a_row() {
    let missing: Vec<&str> = (ComponentType::ALL.iter())
        .filter(|ty| ty.prop_index("label").is_some())
        .map(|ty| ty.tag())
        .filter(|tag| !matches!(*tag, "section" | "aside"))
        .filter(|tag| {
            let name = format!("{tag}/label");
            !PARTS.iter().any(|(n, ..)| *n == name)
        })
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}
