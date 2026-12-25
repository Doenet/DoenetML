import { defineConfig } from "cypress";

export default defineConfig({
    defaultCommandTimeout: 15000,
    retries: {
        runMode: 2,
        openMode: 0,
    },
    e2e: {
        baseUrl: "http://localhost:3000",
        // The examples on the cells core need the site built with the
        // prototype viewer (`npm run build:prototype` in docs-nextra), so
        // they run only when asked for (`test-cypress-docs-cells`).
        excludeSpecPattern:
            process.env.DOCS_VIEWER === "prototype"
                ? []
                : ["cypress/e2e/examples/**"],
        setupNodeEvents(_on, _config) {},
    },
});
