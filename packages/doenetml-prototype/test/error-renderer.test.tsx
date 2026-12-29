// @vitest-environment jsdom
/**
 * The error renderer shows a warning (a change the cells core refused, the
 * document as it was, #3042) in its own style, announced as a status; an
 * error as `DoenetViewer`'s box.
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

    it("shows an error as DoenetViewer's box, with the line it was found on", () => {
        const html = renderToString(
            <DastErrorComponent
                errorNode={
                    {
                        type: "error",
                        message: "bad",
                        position: {
                            start: { line: 2, column: 1 },
                            end: { line: 2, column: 5 },
                        },
                    } as any
                }
            >
                <span>kept</span>
            </DastErrorComponent>,
        );
        expect(html).toMatch(
            /^<div><div data-doenet-error="" style="[^"]*"><b>Error<\/b>: bad<br\/><em>Found on line 2.<\/em><\/div><span>kept<\/span><\/div>$/,
        );
        expect(html).not.toContain("role=");
    });

    it("names the lines an error spans", () => {
        const html = renderToString(
            <DastErrorComponent
                errorNode={
                    {
                        type: "error",
                        message: "bad",
                        position: {
                            start: { line: 2, column: 1 },
                            end: { line: 4, column: 5 },
                        },
                    } as any
                }
            />,
        );
        expect(html).toContain("<em>Found on lines 2–4.</em>");
    });

    it("keeps an error with no message of its own in its div, with its id, as DoenetViewer does", () => {
        const html = renderToString(
            <DastErrorComponent
                htmlId="text1"
                errorNode={{ type: "error", message: "" } as any}
            >
                <span>kept</span>
            </DastErrorComponent>,
        );
        expect(html).toBe('<div id="text1"><span>kept</span></div>');
    });
});
