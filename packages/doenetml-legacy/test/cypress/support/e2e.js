import "../../../../test-cypress/cypress/support/e2e";

// These specs were written for a page that drew this package's viewer. That is
// now the new viewer's, and this one has a page beside it.
Cypress.Commands.overwrite("visit", (visit, url, options) =>
    visit(url === "" || url === "/" ? "/legacy.html" : url, options),
);
