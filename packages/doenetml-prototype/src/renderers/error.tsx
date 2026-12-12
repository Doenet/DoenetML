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
    // A warning (a change the core refused, the document unchanged) is
    // shown as one, and announced politely.
    const warning = errorNode.error_type === "warning";
    const className = warning ? "dast-error dast-warning" : "dast-error";
    const role = warning ? "status" : "alert";
    if (!children) {
        return (
            <span className={className} role={role}>
                {errorNode.message}
            </span>
        );
    }
    return (
        <>
            {errorNode.message ? (
                <span className={className} role={role}>
                    {errorNode.message}
                </span>
            ) : null}
            {children}
        </>
    );
}
