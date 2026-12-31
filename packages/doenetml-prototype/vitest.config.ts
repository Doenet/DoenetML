import { defineConfig } from "vitest/config";

export default defineConfig({
    test: {
        projects: [
            // The renderer prop audit (`test/prop-audit.audit.tsx`): every spec case
            // drawn once, so minutes, not seconds. Only with `PROP_AUDIT` set
            // (`npm run test:prop-audit`), so the default run leaves it out.
            ...(process.env.PROP_AUDIT
                ? [
                      {
                          extends: "./vite.config.ts",
                          test: {
                              name: "prop-audit",
                              include: ["test/*.audit.tsx"],
                              testTimeout: 3_600_000,
                          },
                      },
                  ]
                : []),
            {
                // `vite.config.ts` as the base
                extends: "./vite.config.ts",
                test: {
                    name: "node",
                    include: ["test/*.test.ts", "test/*.test.tsx"],
                    testTimeout: 20000,
                    setupFiles: ["./test/settle-react.setup.ts"],
                },
            },
        ],
    },
});
