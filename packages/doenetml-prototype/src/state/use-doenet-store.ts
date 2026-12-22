import React from "react";
import { createDoenetStore } from "./store";
import type { DoenetStore } from "./store";
import { terminateWorker } from "./instance";

/**
 * The store of a component that shows one document: `given`, if its owner
 * passes one, else a store of its own, made once per mount, whose worker
 * is ended when the component unmounts, once it has handed its host the
 * state it had not reported yet (`terminateWorker`).
 */
export function useDoenetStore(given?: DoenetStore): DoenetStore {
    // Made whether or not it is used: a store starts no worker until a
    // load, so one `given` makes it unused, and cheap.
    const [own] = React.useState(() => createDoenetStore());
    React.useEffect(
        () => () => {
            terminateWorker(own.instance).catch((e) =>
                console.warn("Could not end the document's worker", e),
            );
        },
        [own],
    );
    return given ?? own;
}
