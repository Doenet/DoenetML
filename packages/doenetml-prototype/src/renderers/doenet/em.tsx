import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

export const Em: BasicComponentWithPassthroughChildren = ({
    children,
    htmlId,
}) => {
    return <em id={htmlId}>{children}</em>;
};
