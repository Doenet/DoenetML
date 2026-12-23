import type { SourcePosition } from "../Viewer/sourcePosition";

/**
 * Whether an event carries the click-to-navigate modifier.
 *
 * Navigating between the source editor and the rendered viewer (in either
 * direction) is an explicit gesture — Cmd+click on macOS, Ctrl+click on
 * Windows/Linux, the same convention as an editor's go-to-definition — so
 * that plain clicks interact with the document without moving either pane.
 * Cmd/Ctrl+Enter is the keyboard equivalent on a focused graph element.
 * Touch devices have no modifier key, so the gesture is unavailable there.
 *
 * Either modifier is accepted on every platform rather than picking one
 * from the user agent, so there is no platform sniffing to get wrong. That
 * does not make the off-platform combination a working *second* way to
 * click-navigate, and it isn't documented as one: on macOS Ctrl+click is a
 * secondary click, which browsers report as `contextmenu` (and generally
 * not as a plain `click`), and on Windows/Linux Meta is the Super/Windows
 * key, which the desktop environment usually claims first. The permissive
 * test simply accepts whichever of the two actually reaches us. Enter is
 * unaffected by any of that, so Cmd+Enter and Ctrl+Enter both work
 * everywhere.
 *
 * The parameter is structural so it accepts every event shape in play:
 * native `MouseEvent`s, React synthetic events, and the native events
 * JSXGraph forwards to its own handlers.
 */
export function hasNavigationModifier(event: {
    metaKey?: boolean;
    ctrlKey?: boolean;
}): boolean {
    return Boolean(event.metaKey || event.ctrlKey);
}

/** Whether `inner`'s source range lies entirely within `outer`'s. */
export function containsRange(
    outer: SourcePosition,
    inner: SourcePosition,
): boolean {
    return (
        inner.start.offset >= outer.start.offset &&
        inner.end.offset <= outer.end.offset
    );
}

/**
 * A DOM id's source range in `positions`, also recognizing the
 * `${id}-container` wrapper convention (e.g. GraphFrame, choiceInput) so
 * clicks in a component's margins resolve to the component.
 */
export function mappedPositionForDomId(
    positions: ReadonlyMap<string, SourcePosition>,
    domId: string,
): SourcePosition | undefined {
    if (!domId) {
        return undefined;
    }
    const direct = positions.get(domId);
    if (direct || !domId.endsWith("-container")) {
        return direct;
    }
    return positions.get(domId.slice(0, -"-container".length));
}

/**
 * The source range a navigation click on `target` reports: the innermost
 * mapped element's, walking up to (not including) `container`, with one
 * correction. Walking on up the ancestor chain, a mapped ancestor whose
 * source range does NOT contain the chosen range means the chosen element
 * wasn't authored where it renders — it was brought in by whatever
 * authored that ancestor (a copy like `$section1`) — so the ancestor's
 * range is reported instead.
 */
export function clickedSourcePosition(
    target: Element | null,
    container: Element | null,
    positionOf: (domId: string) => SourcePosition | undefined,
): SourcePosition | undefined {
    let chosen: SourcePosition | undefined;
    let el: Element | null = target;
    while (el && el !== container) {
        const position = positionOf(el.id);
        if (position) {
            if (!chosen || !containsRange(position, chosen)) {
                chosen = position;
            }
        }
        el = el.parentElement;
    }
    return chosen;
}

/**
 * The element to bring into view for source offset `offset`, from the
 * rendered elements' source ranges (`positions`, by DOM id): elements whose
 * source has no rendering of its own (whitespace, or text inside a
 * composite like <group> that produces no renderer instruction) thus
 * resolve to a nearby sibling — the same way whether the container is a
 * component like <section> or the document itself — rather than centering
 * a possibly-huge container. Null when nothing rendered is near.
 *
 * `positions` can hold stale entries — ids of components no longer
 * rendered — so a candidate only counts if `renderedElement` finds its
 * element. It is called lazily, only when a candidate would become the new
 * best, so most entries never incur a DOM lookup.
 */
export function sourceScrollTarget(
    positions: ReadonlyMap<string, SourcePosition>,
    offset: number,
    renderedElement: (id: string) => Element | null,
): Element | null {
    // Pass 1: the container — the element with the smallest source range
    // containing the offset, or implicitly the whole document when none
    // does.
    let containerEl: Element | null = null;
    let containerStart = -Infinity;
    let containerEnd = Infinity;
    let containerSize = Infinity;
    for (const [id, position] of positions) {
        const { offset: start } = position.start;
        const { offset: end } = position.end;
        if (start <= offset && offset <= end && end - start < containerSize) {
            const el = renderedElement(id);
            if (el) {
                containerEl = el;
                containerStart = start;
                containerEnd = end;
                containerSize = end - start;
            }
        }
    }

    // Pass 2: gap candidates — elements within the container's range (none
    // of them can contain the offset, or pass 1 would have made them the
    // container). Prefer the nearest one starting after the offset:
    // unmapped source between siblings renders between them, so the
    // following sibling is the right neighborhood.
    let followingEl: Element | null = null;
    let followingStart = Infinity;
    let precedingEl: Element | null = null;
    let precedingEnd = -Infinity;
    for (const [id, position] of positions) {
        const { offset: start } = position.start;
        const { offset: end } = position.end;
        if (start < containerStart || end > containerEnd) {
            continue;
        }
        if (start > offset && start < followingStart) {
            const el = renderedElement(id);
            if (el) {
                followingEl = el;
                followingStart = start;
            }
        } else if (end < offset && end > precedingEnd) {
            const el = renderedElement(id);
            if (el) {
                precedingEl = el;
                precedingEnd = end;
            }
        }
    }

    return followingEl ?? precedingEl ?? containerEl;
}

/**
 * Center `target`, found by `sourceScrollTarget`, in its scrollable
 * ancestor (else the window), unless it is nearly centered already.
 */
export function scrollSourceTargetIntoView(
    target: Element,
    viewerContainer: Element | null,
): void {
    // Graphical components (e.g. a vector inside a graph) render only an
    // empty anchor span — the visible drawing lives on the shared canvas —
    // so centering the anchor itself can leave the graph cut off. Walk up to
    // the nearest ancestor with real extent.
    let el: Element = target;
    while (
        el !== viewerContainer &&
        el.parentElement &&
        el.getBoundingClientRect().height === 0
    ) {
        el = el.parentElement;
    }

    // Find the viewport of the nearest scrollable ancestor (falling back to
    // the window) so we can tell how far centering would move the element.
    let viewportTop = 0;
    let viewportHeight = window.innerHeight;
    for (let a = el.parentElement; a; a = a.parentElement) {
        const style = window.getComputedStyle(a);
        if (
            /(auto|scroll|overlay)/.test(style.overflowY) &&
            a.scrollHeight > a.clientHeight
        ) {
            viewportTop = a.getBoundingClientRect().top;
            viewportHeight = a.clientHeight;
            break;
        }
    }

    // Skip the scroll when centering would move the element less than ~5%
    // of the viewport height: tiny corrective nudges (e.g. re-centering the
    // enclosing <p> after one of its children) are more distracting than
    // useful.
    const rect = el.getBoundingClientRect();
    const currentCenter = rect.top + rect.height / 2;
    const targetCenter = viewportTop + viewportHeight / 2;
    if (Math.abs(currentCenter - targetCenter) < 0.05 * viewportHeight) {
        return;
    }

    el.scrollIntoView({ block: "center" });
}
