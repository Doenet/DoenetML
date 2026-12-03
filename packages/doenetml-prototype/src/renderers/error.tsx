import React from "react";
import type { DastError } from "@doenet/parser";

/** An error, and the children an error that keeps them shows after its
 * message; one with no message of its own shows only those. */
export function DastErrorComponent({
    errorNode,
    children,
}: {
    errorNode: DastError;
    children?: React.ReactNode;
}) {
    if (!children) {
        return <div className="dast-error">{errorNode.message}</div>;
    }
    return (
        <>
            {errorNode.message ? (
                <div className="dast-error">{errorNode.message}</div>
            ) : null}
            {children}
        </>
    );
}
