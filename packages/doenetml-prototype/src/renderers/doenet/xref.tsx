import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";
import type { XrefPropsInText } from "@doenet/doenetml-worker";
import { useElementHtmlId } from "./ref";

export const Xref: BasicComponentWithPassthroughChildren<{
    props: XrefPropsInText;
}> = ({ children, node }) => {
    const referentHtmlId = useElementHtmlId(node.data.props.referent);
    const label = node.data.props.displayText;
    // XXX: when knowls get figured out, make this code generate a knowl in the correct place.
    //const referentContent = node.data.props.referentChildren;
    //let hasReferentContent = referentContent.length > 0;
    //
    //if (hasReferentContent) {
    //    return <details>
    //        <summary>
    //            <a className="xref" href={`#${referentHtmlId}`}>
    //                {children}
    //                {label}
    //            </a>
    //        </summary>
    //        {referentContent.map(c => typeof c === "string" ? c : <Element id={c} />)}
    //    </details>;
    //}

    return (
        <a className="xref" href={`#${referentHtmlId}`}>
            {children}
            {label}
        </a>
    );
};
