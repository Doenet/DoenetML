/**
 * Assertions on typeset math, shared by the prototype's math input specs.
 * Not a spec itself: Cypress runs only `*.cy.js` files.
 */
import {
    mathTextContainsExpected,
    mathTextDoesNotContainExpected,
    mathTextDoesNotMatchExpected,
    mathTextMatchesExpected,
} from "../../../src/util/mathDisplay";

/** `selector`'s text, as `check` reads it against `expected`. */
function shouldMatch(selector, expected, check, what) {
    cy.get(selector).should(($el) => {
        const actual = $el.text();
        expect(
            check(actual, expected),
            `Expected ${selector} ${what} math '${expected}', got '${actual}'`,
        ).to.equal(true);
    });
}

export function shouldHaveMathText(selector, expected) {
    shouldMatch(selector, expected, mathTextMatchesExpected, "to match");
}

export function shouldContainMathText(selector, expected) {
    shouldMatch(selector, expected, mathTextContainsExpected, "to contain");
}

export function shouldNotHaveMathText(selector, expected) {
    shouldMatch(
        selector,
        expected,
        mathTextDoesNotMatchExpected,
        "not to match",
    );
}

export function shouldNotContainMathText(selector, expected) {
    shouldMatch(
        selector,
        expected,
        mathTextDoesNotContainExpected,
        "not to contain",
    );
}
