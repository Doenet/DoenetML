/**
 * `tagSpecific/ref.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352). The original's five
 * aside-navigation cases are skipped there, so they aren't ported.
 */
import { cesc } from "@doenet/utils";
import { knownFailure } from "./prototype";

describe("Prototype ref Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    knownFailure(
        "#2934",
        "clicking a ref scrolls to its target but doesn't set the URL's hash",
        "ref to sections",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <section name="section1">
      <title>Section 1</title>
      <p>Paragraph one</p>
      <p>Paragraph two</p>
      <p>Paragraph three</p>
      <p>Paragraph four</p>
      <p>Paragraph five</p>
      <p>Paragraph six</p>
      <p>Paragraph seven</p>
      <p>Paragraph eight</p>
      <p>Goto:
      <ref name="toTwo" to="$section2" />,
      <ref name="toThree" to="$section3">Section 3</ref>
      <ref name="toFour" to="$section4">Section 4</ref>
      <ref name="toThreeii" to="$section3.p2">Second paragraph of Section 3</ref>
      </p>

    </section>

    <section name="section2">
      <p>Paragraph a</p>
      <p name="p2">Paragraph b</p>
      <p>Paragraph c</p>
      <p>Paragraph d</p>
      <p name="p5">Paragraph e</p>
      <p>Paragraph f</p>
      <p>Paragraph g</p>
      <p>Paragraph h</p>
      <p>Goto:
      <ref name="toOne" to="$section1">Section 1</ref>,
      <ref name="toThree" to="$section3" />
      <ref name="toFour" to="$section4">Section 4</ref>
      </p>
    </section>

    <section name="section3">
      <title>Section 3</title>
      <p>Paragraph i</p>
      <p name="p2">Paragraph ii</p>
      <p>Paragraph iii</p>
      <p>Paragraph iv</p>
      <p name="p5">Paragraph v</p>
      <p>Paragraph vi</p>
      <p>Paragraph vii</p>
      <p>Paragraph viii</p>
      <p>Goto:
      <ref name="toOne" to="$section1">Section 1</ref>
      <ref name="toTwo" to="$section2">Section 2</ref>,
      <ref name="toFour" to="$section4" />
      </p>
    </section>

    <section name="section4">
      <title>Section 4</title>
      <p>Paragraph A</p>
      <p>Paragraph B</p>
      <p>Paragraph C</p>
      <p>Paragraph D</p>
      <p>Paragraph E</p>
      <p>Paragraph F</p>
      <p>Paragraph G</p>
      <p>Paragraph H</p>
      <p>Goto:
      <ref to="$section1">Section 1</ref>,
      <ref name="toOne" to="$section1">Section 1</ref>,
      <ref name="toTwo" to="$section2">Section 2</ref>,
      <ref name="toThree" to="$section3">Section 3</ref>
      <ref name="toTwoe" to="$section2.p5">Fifth paragraph of Section 2</ref>
      </p>
    </section>

    <section name="section5">
    <title>Section 5</title>
    <p>Paragraph I</p>
    <p>Paragraph II</p>
    <p>Paragraph III</p>
    <p>Paragraph IV</p>
    <p>Paragraph V</p>
    <p>Paragraph VI</p>
    <p>Paragraph VII</p>
    <p>Paragraph VII</p>
    <p>Goto:
    <ref to="$section1">Section 1</ref>,
    <ref name="toOne" to="$section1">Section 1</ref>,
    <ref name="toTwo" to="$section2">Section 2</ref>,
    <ref name="toThree" to="$section3">Section 3</ref>
    <ref name="toTwoe" to="$section2.p5">Fifth paragraph of Section 2</ref>
    </p>
  </section>

    `,
                    },
                    "*",
                );
            });

            // to wait for page to load
            cy.get("#section1_title").should("include.text", "Section 1");

            cy.get(cesc("#section1.toFour")).click();
            cy.url().should("include", "#section4");

            cy.get(cesc("#section4.toOne")).click();
            cy.url().should("include", "#section1");

            cy.get("#toThreeii").click();
            cy.url().should("include", "#section3.p2");

            cy.get(cesc("#section4.toTwoe")).click();
            cy.url().should("include", "#section2.p5");
        },
    );

    it("simple url", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
  <p name="p1">A ref to <ref name="ref1" to="http://doenet.org">Doenet</ref>.</p>
  `,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", "A ref to Doenet.");

        cy.get("#ref1")
            .should("have.text", "Doenet")
            .invoke("attr", "href")
            .then((href) => expect(href).eq("http://doenet.org"));
    });

    it("url with XML entity", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
  <p name="p1">A ref to <ref name="ref1" to="http://doenet.org/#a&amp;b">Doenet</ref>.</p>
  `,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", "A ref to Doenet.");

        cy.get("#ref1")
            .should("have.text", "Doenet")
            .invoke("attr", "href")
            .then((href) => expect(href).eq("http://doenet.org/#a&b"));
    });

    it("ref to doenet doc", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
  <p name="p1">A ref to <ref name="ref1" to="doenet:abcdefg">a Doenet doc</ref>.</p>
  `,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", "A ref to a Doenet doc.");

        cy.get("#ref1")
            .should("have.text", "a Doenet doc")
            .invoke("attr", "href")
            .then((href) =>
                expect(href).eq("https://doenet.org/activityViewer/abcdefg"),
            );
    });

    it("create button", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
  <p><ref to="http://doenet.org" name="toDoenet" createButton>Go to Doenet</ref>.</p>
  `,
                },
                "*",
            );
        });

        cy.get("#toDoenet" + " button").should("contain", "Go to Doenet");
    });
});
