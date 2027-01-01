import addAccessibilityTasks from "wick-a11y/accessibility-tasks";
import { plugin as cypressGrepPlugin } from "@cypress/grep/plugin";

/**
 * Cypress's `e2e` settings for the specs that drive this package's built pages,
 * its own and those of `packages/doenetml-legacy`. `preprocessor` bundles a
 * spec (`cypress-vite`'s, from the package whose specs they are).
 */
export function e2eConfig(preprocessor) {
    return {
        // vital for iframes like YouTube
        chromeWebSecurity: false,

        setupNodeEvents(on, config) {
            on("before:browser:launch", (browser = {}, launchOptions) => {
                // Only apply these flags to Chrome-family browsers (Chrome, Chromium, Electron)
                if (
                    browser.family === "chromium" ||
                    browser.name === "electron"
                ) {
                    // Allow autoplay without user interaction
                    launchOptions.args.push(
                        "--autoplay-policy=no-user-gesture-required",
                    );

                    // Mute audio to avoid any hardware/driver issues in CI
                    launchOptions.args.push("--mute-audio");

                    // Fake UI for media usually helps with permissions
                    launchOptions.args.push("--use-fake-ui-for-media-stream");
                }

                return launchOptions;
            });
            on("file:preprocessor", preprocessor);

            addAccessibilityTasks(on);

            cypressGrepPlugin(config);
            return config;
        },

        baseUrl: "http://localhost:4173",
    };
}
