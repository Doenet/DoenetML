import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";
import { useContentT } from "../../i18n";

export const Problem: BasicComponentWithPassthroughChildren<{
    titleElmId?: number;
}> = ({ children, node, visibilityRef }) => {
    // The document's word (`section-name` in the `content` catalogs).
    const t = useContentT();
    const titleElmId = node.data.titleElmId;

    const title =
        titleElmId != null ? (
            <Element id={titleElmId} />
        ) : (
            t("section-name.problem", undefined, "Problem")
        );

    return (
        <div className="problem" ref={visibilityRef}>
            <h3>{title}</h3>
            {children}
        </div>
    );
};
