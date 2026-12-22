/**
 * The host's `prefixForIds`, as `DoenetViewer` takes it: put before the
 * HTML id of every element the document draws (`useDoenetRenderer`'s
 * `prefixForIds + id`), so two documents on a page can share names. The
 * ids an element writes from its own (`_input`, `-label`) and those of the
 * elements a ref, an xref or an answer points to take it too.
 */
import React from "react";

const IdPrefixContext = React.createContext("");

export const IdPrefixProvider = IdPrefixContext.Provider;

export function useIdPrefix(): string {
    return React.useContext(IdPrefixContext);
}
