/**
 * Regression coverage for the issue #1310 follow-up: when a textInput
 * referenced inside a section title is updated, the rendered section header
 * must show the title exactly once.
 *
 * A section whose `<title>` references a value (e.g. `$ti.immediateValue`) is
 * rendered by the prototype as `<displayName> <title>`, where `displayName`
 * comes from the section's `xrefLabel.label`. A bug in the JavaScript core's
 * update path once left `xrefLabel.label` set to the full title text, so after
 * typing the header duplicated as "My cool section hi My cool section hi".
 *
 * The prototype renders the section header in an `h2` inside `.division`.
 */

const inputSelector = ".doenet-document .text-input input";
// The section header is an h1..h6 depending on division depth, so match any
// heading in the division. A section is sent as a "division" element, so the
// rendered class is .division, not .section.
const headerSelector = ".doenet-document .division :is(h1, h2, h3, h4, h5, h6)";

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage(
            {
                doenetML,
                usePrototype: true,
            },
            "*",
        );
    });
}

const doenetML = `
<section name="fun">
  <title>My cool section $ti.immediateValue</title>
  <p>Some content</p>
  <p>Go ahead and edit the title: <textInput prefill="_sample_" name="ti" /></p>
</section>
`;

function countOccurrences(text, needle) {
    return text.split(needle).length - 1;
}

describe(
    "Prototype section title update Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            // MathJax loads its runtime from a CDN; in offline CI that download
            // fails with an unhandled rejection that is unrelated to this test.
            cy.on("uncaught:exception", (err) => {
                if (err.message.includes("MathJax")) {
                    return false;
                }
            });
        });

        it(`updating a textInput in a section title does not duplicate the title text`, () => {
            loadPrototype(doenetML);

            // The header starts with the input's prefill value, shown once.
            cy.get(inputSelector).should("have.value", "_sample_");
            cy.get(headerSelector)
                .first()
                .invoke("text")
                .should((text) => {
                    expect(text).to.contain("My cool section _sample_");
                    expect(
                        countOccurrences(text, "My cool section"),
                        "occurrences of 'My cool section' in header before edit",
                    ).to.equal(1);
                });

            // Highlight the existing input contents and replace them in a
            // single edit (mirrors selecting "_sample_" and typing "hi").
            cy.get(inputSelector).type("{selectAll}hi");

            // The header must reflect the new value exactly once — not
            // "My cool section hi My cool section hi".
            cy.get(headerSelector)
                .first()
                .invoke("text")
                .should((text) => {
                    expect(text).to.contain("My cool section hi");
                    expect(
                        countOccurrences(text, "My cool section"),
                        "occurrences of 'My cool section' in header after edit",
                    ).to.equal(1);
                });
        });
    },
);
