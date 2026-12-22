import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import "./edit-markup.css";

/** Insert: its children marked as added (`<ins>`), with the line drawn
 * under inline math too (`edit-markup.css`), as the current viewer draws it. */
export const Insert: BasicComponentWithPassthroughChildren = ({
    children,
    htmlId,
}) => {
    return <ins id={htmlId}>{children}</ins>;
};

/** Delete: its children marked as removed (`<del>`), with the line drawn
 * through inline math too (`edit-markup.css`), as the current viewer draws it. */
export const Delete: BasicComponentWithPassthroughChildren = ({
    children,
    htmlId,
}) => {
    return <del id={htmlId}>{children}</del>;
};
