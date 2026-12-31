import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

/** Its children between a pair of quotation marks. */
function quote(
    open: string,
    close: string,
): BasicComponentWithPassthroughChildren<{ props: unknown }> {
    return ({ children }) => (
        <React.Fragment>
            {open}
            {children}
            {close}
        </React.Fragment>
    );
}

/** A quotation (`<q>`), in double quotation marks. */
export const Q = quote("\u201c", "\u201d");
/** A quotation in a quotation (`<sq>`), in single quotation marks. */
export const Sq = quote("\u2018", "\u2019");
