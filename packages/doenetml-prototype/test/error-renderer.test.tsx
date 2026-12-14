// @vitest-environment jsdom
/**
 * The error renderer shows a warning (a change the cells core refused, the
 * document as it was, #3042) in its own style, announced as a status; an
 * error stays an alert.
 */
import React from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DastErrorComponent } from "../src/renderers/error";

describe("the error renderer", () => {
    it("shows a warning as a status, in the warning style", () => {
        const html = renderToString(
            <DastErrorComponent
                errorNode={
                    {
                        type: "error",
                        message: "too large",
                        error_type: "warning",
                    } as any
                }
            />,
        );
        expect(html).toContain('class="dast-error dast-warning"');
        expect(html).toContain('role="status"');
    });

    it("shows an error as an alert", () => {
        const html = renderToString(
            <DastErrorComponent
                errorNode={{ type: "error", message: "bad" } as any}
            >
                <span>kept</span>
            </DastErrorComponent>,
        );
        expect(html).toContain('class="dast-error"');
        expect(html).toContain('role="alert"');
        expect(html).not.toContain("dast-warning");
    });
});
