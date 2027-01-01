import { defineConfig } from "cypress";
import vitePreprocessor from "cypress-vite";
import { e2eConfig } from "./cypress.e2e.js";

export default defineConfig({
    numTestsKeptInMemory: 5,
    defaultCommandTimeout: 30000,
    retries: {
        runMode: 2,
        openMode: 0,
    },
    e2e: e2eConfig(vitePreprocessor()),
});
