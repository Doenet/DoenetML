import MatchingItem from "./MatchingItem";

/**
 * An item of a `<matching>` problem that premises are matched to. A response
 * that is the correct match of no premise is a distractor.
 */
export default class Response extends MatchingItem {
    static componentType = "response";

    static componentDocs = {
        summary:
            "An item of a `<matching>` problem that `<premise>`s are matched to; one that matches no premise is a distractor",
        docsSlug: "matching",
    };
}
