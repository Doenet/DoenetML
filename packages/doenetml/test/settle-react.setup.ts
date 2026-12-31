/**
 * Runs the React work still queued when a test file ends, before Vitest
 * takes the file's jsdom away.
 *
 * An update made outside `act` (an answer from the worker, say) has its
 * effects run by React's scheduler, in a `setImmediate`. Unmounting the root
 * doesn't cancel that callback, which reads `window`: when it fires after the
 * environment is gone, it throws `window is not defined`, and the run fails
 * though every test passed.
 */
import { afterAll } from "vitest";

// Taken before a test can put fake timers in its place.
const realSetImmediate = globalThis.setImmediate;

// Hooks run last registered first, so this one, registered before the test
// file's own, runs after them.
afterAll(async () => {
    if (typeof window === "undefined") return;
    // More than once: the work that runs can queue more.
    for (let i = 0; i < 3; i++) {
        await new Promise<void>((resolve) => realSetImmediate(resolve));
    }
});
