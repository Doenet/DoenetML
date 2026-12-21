import React from "react";
import { BasicComponent } from "../types";

/**
 * A `<matching>`, until its interactive renderer lands (#3349): a note in
 * its place. Its premises and responses are not drawn, since drawing a
 * `<match>`'s items together would show which go together.
 */
export const Matching: BasicComponent<{}> = ({ htmlId }) => {
    return (
        <div id={htmlId} className="matching-placeholder" role="note">
            A matching problem, which this viewer cannot show yet.
        </div>
    );
};
