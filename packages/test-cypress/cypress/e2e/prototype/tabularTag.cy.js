/**
 * `tagSpecific/tabular.cy.js`, ported to the prototype viewer on the cells core (#2934).
 * The padding is measured on the page, as in the original.
 */
/*
 * A tabular cell's side padding shrinks with the width of the columns it
 * covers — 15% of the cell's width, at most 10px and at least 1px — so that a
 * table with many narrow columns keeps its content between the rules. See
 * `utils/tabularCellPadding.ts` in `@doenet/doenetml`.
 */

/** A cell's width, its computed side padding, and where its text sits in it. */
function measureCell(td) {
    const cellRect = td.getBoundingClientRect();
    const range = td.ownerDocument.createRange();
    range.selectNodeContents(td);
    const textRect = range.getBoundingClientRect();
    const style = getComputedStyle(td);
    return {
        width: cellRect.width,
        paddingStart: parseFloat(style.paddingLeft),
        paddingEnd: parseFloat(style.paddingRight),
        gapStart: textRect.left - cellRect.left,
        gapEnd: cellRect.right - textRect.right,
    };
}

function ballotsTabular() {
    const rows = [
        "DACBADABCADACADCABACBDACDABCCADCBADBC",
        "BDBCDBDDBDBDBDBBDCDBDBDBBDCBBDBBDDBCB",
    ];
    const cols =
        `<column width="5%" endBorder="minor" />` +
        `<column endBorder="minor" />`.repeat(37);
    const body = rows
        .map(
            (row, i) =>
                `<row><cell hAlign="start">${i + 1}st</cell>${[...row]
                    .map((letter) => `<cell>${letter}</cell>`)
                    .join("")}</row>`,
        )
        .join("\n");
    return `<tabular name="ballots" hAlign="center">${cols}\n${body}</tabular>`;
}

describe("Prototype Tabular Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.viewport(1000, 800);
        cy.visit("/");
    });

    it("narrow columns shrink the padding and keep centered content between the rules", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
${ballotsTabular()}
<tabular name="ordinary">
  <row><cell>Ordinary</cell><cell>table</cell></row>
  <row><cell colSpan="2">spanning</cell></row>
</tabular>
`,
                },
                "*",
            );
        });

        cy.get("#ballots td").should("have.length", 76);

        // A letter cell: its padding follows its width, and the letter sits
        // centered inside the cell rather than spilling past its end rule.
        cy.get("#ballots tr")
            .first()
            .find("td")
            .eq(1)
            .should(($td) => {
                const cell = measureCell($td[0]);
                expect(cell.width).lessThan(40);
                expect(cell.paddingStart).closeTo(0.15 * cell.width, 0.5);
                expect(cell.paddingEnd).closeTo(cell.paddingStart, 0.01);
                expect(cell.gapStart).greaterThan(0);
                expect(cell.gapEnd).greaterThan(0);
                expect(cell.gapStart).closeTo(cell.gapEnd, 1);
            });

        // The `5%` label column is wider, and its start-aligned text still
        // fits.
        cy.get("#ballots tr")
            .first()
            .find("td")
            .first()
            .should(($td) => {
                const cell = measureCell($td[0]);
                expect(cell.paddingStart).closeTo(0.15 * cell.width, 0.5);
                expect(cell.gapEnd).greaterThan(0);
            });

        // Columns of an ordinary width keep the full padding, spanning cells
        // included.
        cy.get("#ordinary td").each(($td) => {
            const cell = measureCell($td[0]);
            expect(cell.paddingStart).eq(10);
            expect(cell.paddingEnd).eq(10);
        });
    });

    it("the padding of narrow columns follows the table's width as it changes", () => {
        cy.window().then(async (win) => {
            win.postMessage({ doenetML: ballotsTabular() }, "*");
        });

        cy.get("#ballots td").should("have.length", 76);

        cy.get("#ballots tr")
            .first()
            .find("td")
            .eq(1)
            .then(($td) => {
                const wide = measureCell($td[0]);

                cy.viewport(600, 800);

                cy.get("#ballots tr")
                    .first()
                    .find("td")
                    .eq(1)
                    .should(($narrowTd) => {
                        const narrow = measureCell($narrowTd[0]);
                        expect(narrow.width).lessThan(wide.width - 5);
                        expect(narrow.paddingStart).closeTo(
                            0.15 * narrow.width,
                            0.5,
                        );
                        expect(narrow.paddingStart).lessThan(wide.paddingStart);
                    });
            });
    });

    it("a cell spanning narrow columns gets the padding of their combined width", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
<tabular name="t" width="200px">
  <column width="20px" /><column width="20px" /><column width="20px" /><column />
  <row><cell>a</cell><cell colSpan="3">spans three</cell></row>
</tabular>
`,
                },
                "*",
            );
        });

        cy.get("#t td").should("have.length", 2);

        cy.get("#t td")
            .first()
            .should(($td) => {
                expect(measureCell($td[0]).paddingStart).closeTo(3, 0.5);
            });

        // 20px + 20px + 140px = 180px, and 15% of that is over the 10px cap.
        cy.get("#t td")
            .eq(1)
            .should(($td) => {
                expect(measureCell($td[0]).paddingStart).eq(10);
            });
    });

    it("a tabular without `<column>` children sizes the padding of its narrow columns", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
<tabular name="t" width="300px">
  <row>${"<cell>x</cell>".repeat(20)}</row>
</tabular>
`,
                },
                "*",
            );
        });

        // Twenty columns share 300px, 15px each.
        cy.get("#t td").should("have.length", 20);
        cy.get("#t td").each(($td) => {
            const cell = measureCell($td[0]);
            expect(cell.width).closeTo(15, 1);
            expect(cell.paddingStart).closeTo(0.15 * 15, 0.5);
        });
    });

    it("the padding follows the column widths the browser settles on when the `<column>` widths do not add up to the table", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
<tabular name="over" width="300px">${`<column width="15%" />`.repeat(10)}
  <row>${"<cell>x</cell>".repeat(10)}</row>
</tabular>
<tabular name="under" width="600px">${`<column width="20px" />`.repeat(10)}
  <row>${"<cell>x</cell>".repeat(10)}</row>
</tabular>
`,
                },
                "*",
            );
        });

        // Widths adding up to 150% shrink to fit the table, 30px each, and
        // absolute widths adding up to less than the table grow to fill it,
        // 60px each.
        for (const [name, width] of [
            ["over", 30],
            ["under", 60],
        ]) {
            cy.get(`#${name} td`).should("have.length", 10);
            cy.get(`#${name} td`).each(($td) => {
                const cell = measureCell($td[0]);
                expect(cell.width).closeTo(width, 1);
                expect(cell.paddingStart).closeTo(0.15 * width, 0.5);
            });
        }
    });

    /** The room a page has beside what it is wide. */
    function expectNoSidewaysScroll(doc) {
        const viewer = doc.querySelector(".doenet-viewer");
        for (const element of [viewer, doc.documentElement]) {
            expect(element.scrollWidth).at.most(element.clientWidth);
        }
    }

    function expectNoOverlap(table) {
        for (const cell of table.querySelectorAll("td,th")) {
            expect(cell.scrollWidth, cell.textContent).at.most(
                cell.clientWidth + 1,
            );
        }
    }

    it("on a narrow page a table shrinks or scrolls in place, its texts apart and its popups whole (#5907)", () => {
        const names = ["Barbara", "Dominique", "Gilberto", "Josephine"];
        const input = (name) =>
            `<mathInput name="${name}" showPreview><shortDescription>Points for a 1st-place vote</shortDescription></mathInput>`;
        cy.viewport(379, 800);
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
<tabular name="shrinks" width="600px">
  <row header><cell>Voters</cell><cell>96</cell><cell>81</cell><cell>Points</cell></row>
  <row><cell>1st choice</cell><cell>F</cell><cell>W</cell><cell>${input("m1")}</cell></row>
</tabular>
<tabular name="scrolls" width="600px">
  <row header>${[...names, ...names].map((n) => `<cell>${n}</cell>`).join("")}<cell>Points</cell></row>
  <row>${"<cell>1</cell>".repeat(8)}<cell>${input("m2")}</cell></row>
</tabular>
<tabular name="outer">
  <row><cell>in a table</cell><cell><tabular name="inner"><row>${names.map((n) => `<cell>${n}</cell>`).join("")}</row></tabular></cell></row>
</tabular>
<spreadsheet name="sheet" width="500px" minNumColumns="7" minNumRows="6"/>
`,
                },
                "*",
            );
        });

        cy.get("#sheet .ht_master .wtHolder").should(($holder) => {
            const doc = $holder[0].ownerDocument;
            expectNoSidewaysScroll(doc);
            expect($holder[0].scrollWidth).greaterThan($holder[0].clientWidth);
            for (const id of ["shrinks", "scrolls", "outer", "inner"]) {
                expectNoOverlap(doc.getElementById(id));
            }
        });
        cy.get("#shrinks").should(($table) => {
            expect($table[0].offsetWidth).eq(
                $table[0].parentElement.clientWidth,
            );
        });
        cy.get("#shrinks").parent().should("not.have.attr", "tabindex");
        cy.get("#scrolls")
            .parent()
            .should("have.attr", "tabindex", "0")
            .should(($block) => {
                expect($block[0].scrollWidth).greaterThan(
                    $block[0].clientWidth,
                );
            });

        // The input at the table's far end stays in view as it is typed in,
        // and its preview isn't cut off.
        cy.get("#m2 .mq-editable-field, #m2.mq-editable-field")
            .first()
            .scrollIntoView();
        cy.get("#m2 textarea").type("x^2/3", { force: true });
        cy.get('[data-test="MathInput Preview"]:visible').should(($popup) => {
            const doc = $popup[0].ownerDocument;
            const box = $popup[0].getBoundingClientRect();
            for (const x of [box.left + 5, box.right - 5]) {
                for (const y of [box.top + 5, box.bottom - 5]) {
                    const at = doc.elementFromPoint(x, y);
                    expect(at && $popup[0].contains(at), `${x}, ${y}`).eq(true);
                }
            }
            expectNoSidewaysScroll(doc);
        });

        // With room for it, each has the width its author gave.
        cy.viewport(1000, 800);
        cy.get("#shrinks").should(($table) => {
            expect($table[0].offsetWidth).eq(600);
            const widths = [...$table[0].rows[0].cells].map(
                (cell) => cell.offsetWidth,
            );
            expect(widths).eqls([150, 150, 150, 150]);
        });
        cy.get("#sheet .ht_master .wtHolder").should(($holder) => {
            expect($holder[0].offsetWidth).eq(500);
        });
    });
});
