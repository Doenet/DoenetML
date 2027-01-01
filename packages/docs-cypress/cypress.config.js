import { defineConfig } from "cypress";

export default defineConfig({
    defaultCommandTimeout: 15000,
    retries: {
        runMode: 2,
        openMode: 0,
    },
    e2e: {
        baseUrl: "http://localhost:3000",
        // The examples need the site built with this checkout's bundle (`npm
        // run build:local-bundle` in docs-nextra), so they run only when
        // asked for (`test-cypress-docs-examples`).
        excludeSpecPattern:
            process.env.DOCS_BUNDLE === "local"
                ? []
                : ["cypress/e2e/examples/**"],
        setupNodeEvents(_on, _config) {},
    },
});
