import React from "react";
import type { DastError } from "@doenet/parser";
import "./error.css";

/** An error as a box, inline so that it can stand in a paragraph in place
 * of what it is about, and the children an error that keeps them shows
 * after its message; one with no message of its own shows only those. */
export function DastErrorComponent({
    errorNode,
    children,
}: {
    errorNode: DastError;
    children?: React.ReactNode;
}) {
    if (!children) {
        return (
            <span className="dast-error" role="alert">
                {errorNode.message}
            </span>
        );
    }
    return (
        <>
            {errorNode.message ? (
                <span className="dast-error" role="alert">
                    {errorNode.message}
                </span>
            ) : null}
            {children}
        </>
    );
}
