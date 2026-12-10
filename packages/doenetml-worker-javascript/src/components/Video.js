import BlockComponent from "./abstract/BlockComponent";
import {
    orderedPercentWidthMidpoints,
    orderedWidthMidpoints,
    widthsBySize,
    sizePossibilities,
} from "@doenet/utils";
import { returnListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import { codedDiagnostic } from "../utils/diagnostics";

// `fractionWatched` is 1 once the unwatched part of the video is at most
// this many seconds and at most this fraction of the video's duration.
const FULLY_WATCHED_MAX_SECONDS_UNWATCHED = 2;
const FULLY_WATCHED_MAX_FRACTION_UNWATCHED = 0.01;

export default class Video extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVideoStarted: this.recordVideoStarted.bind(this),
            recordVideoWatched: this.recordVideoWatched.bind(this),
            recordVideoPaused: this.recordVideoPaused.bind(this),
            recordVideoSkipped: this.recordVideoSkipped.bind(this),
            recordVideoCompleted: this.recordVideoCompleted.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
            recordVideoReady: this.recordVideoReady.bind(this),
            recordVideoSourceChanged: this.recordVideoSourceChanged.bind(this),
            playVideo: this.playVideo.bind(this),
            pauseVideo: this.pauseVideo.bind(this),
            setTime: this.setTime.bind(this),
        });
    }
    static componentType = "video";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "Embeds a video player",
    };
    static renderChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.width = {
            createComponentOfType: "componentSize",
            description: "Explicit width of the video player (overrides size).",
        };
        attributes.size = {
            createComponentOfType: "text",
            createStateVariable: "specifiedSize",
            defaultValue: "full",
            toLowerCase: true,
            validValues: [
                { value: "tiny", description: "About 1/12 the full width." },
                { value: "small", description: "About 30% of the full width." },
                { value: "medium", description: "About half the full width." },
                { value: "large", description: "About 70% of the full width." },
                { value: "full", description: "The full available width." },
            ],
            description: "Named size preset for the video player.",
        };
        attributes.aspectRatio = {
            createComponentOfType: "number",
            description: "Aspect ratio (width / height) for the video player.",
        };

        attributes.displayMode = {
            description: "How to size the video player.",
            createComponentOfType: "text",
            createStateVariable: "displayMode",
            toLowerCase: true,
            validValues: [
                {
                    value: "block",
                    description: "Display as a block element on its own line.",
                },
                {
                    value: "inline",
                    description: "Render inline with surrounding text.",
                },
            ],
            defaultValue: "block",
            forRenderer: true,
            public: true,
        };

        attributes.horizontalAlign = {
            description:
                "Horizontal alignment of the video within its container.",
            createComponentOfType: "text",
            createStateVariable: "horizontalAlign",
            toLowerCase: true,
            validValues: [
                {
                    value: "center",
                    description: "Center the video horizontally.",
                },
                {
                    value: "left",
                    description: "Align the video to the left edge.",
                },
                {
                    value: "right",
                    description: "Align the video to the right edge.",
                },
            ],
            defaultValue: "center",
            forRenderer: true,
            public: true,
        };

        attributes.youtube = {
            description: "YouTube video ID to embed.",
            createComponentOfType: "text",
            createStateVariable: "youtube",
            defaultValue: null,
            public: true,
            forRenderer: true,
        };
        attributes.source = {
            description: "URL of the video source.",
            createComponentOfType: "text",
            createStateVariable: "source",
            defaultValue: null,
            public: true,
            forRenderer: true,
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
            {
                group: "descriptions",
                componentTypes: ["description"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnListItemChildStateVariableDefinitions({
                listItemInlineAlignment: "flex-start",
            }),
        );

        stateVariableDefinitions.shortDescription = {
            description: "A short accessibility description of the video.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                shortDescriptionChild: {
                    dependencyType: "child",
                    childGroups: ["shortDescriptions"],
                    variableNames: ["text"],
                },
            }),
            definition({ dependencyValues }) {
                let shortDescription = "";
                const diagnostics = [];
                if (dependencyValues.shortDescriptionChild.length > 0) {
                    const shortDescriptionChild =
                        dependencyValues.shortDescriptionChild[
                            dependencyValues.shortDescriptionChild.length - 1
                        ];

                    shortDescription =
                        shortDescriptionChild.stateValues.text.trim();
                }
                if (shortDescription === "") {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "accessibility",
                            level: 1,
                            code: "doenet-a0002",
                        }),
                    );
                }

                return {
                    setValue: { shortDescription },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.childIndicesToRender = {
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
            }),
            definition({ dependencyValues }) {
                const descriptionIdx =
                    dependencyValues.allChildren.findLastIndex(
                        (child) => child.componentType === "description",
                    );

                const childIndicesToRender =
                    descriptionIdx === -1 ? [] : [descriptionIdx];

                return { setValue: { childIndicesToRender } };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        stateVariableDefinitions.size = {
            description: "The size of the video player.",
            public: true,
            defaultValue: "full",
            hasEssential: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                specifiedSize: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedSize",
                },
                widthAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "width",
                    variableNames: ["componentSize"],
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                const defaultSize = "full";

                if (!usedDefault.specifiedSize) {
                    return {
                        setValue: { size: dependencyValues.specifiedSize },
                    };
                } else if (dependencyValues.widthAttr) {
                    let componentSize =
                        dependencyValues.widthAttr.stateValues.componentSize;
                    if (componentSize === null) {
                        return {
                            setValue: { size: defaultSize },
                        };
                    }
                    let { isAbsolute, size: widthSize } = componentSize;
                    let size;

                    if (isAbsolute) {
                        for (let [
                            ind,
                            pixels,
                        ] of orderedWidthMidpoints.entries()) {
                            if (widthSize <= pixels) {
                                size = sizePossibilities[ind];
                                break;
                            }
                        }
                        if (!size) {
                            size = defaultSize;
                        }
                    } else {
                        for (let [
                            ind,
                            percent,
                        ] of orderedPercentWidthMidpoints.entries()) {
                            if (widthSize <= percent) {
                                size = sizePossibilities[ind];
                                break;
                            }
                        }
                        if (!size) {
                            size = defaultSize;
                        }
                    }
                    return {
                        setValue: { size },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: { size: true },
                    };
                }
            },
        };

        stateVariableDefinitions.width = {
            description: "The display width of the video player.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "componentSize",
            },
            returnDependencies: () => ({
                size: {
                    dependencyType: "stateVariable",
                    variableName: "size",
                },
            }),
            definition({ dependencyValues }) {
                let width = {
                    isAbsolute: true,
                    size: widthsBySize[dependencyValues.size],
                };

                return {
                    setValue: { width },
                };
            },
        };

        stateVariableDefinitions.aspectRatio = {
            description:
                "The aspect ratio (width / height) of the video player.",
            public: true,
            forRenderer: true,
            // a number, as it is shared as a `<number>` (`$v.aspectRatio`)
            defaultValue: 16 / 9,
            hasEssential: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                aspectRatioAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "aspectRatio",
                    variableNames: ["value"],
                },
                width: {
                    dependencyType: "stateVariable",
                    variableName: "width",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.aspectRatioAttr !== null) {
                    let aspectRatio =
                        dependencyValues.aspectRatioAttr.stateValues.value;
                    if (!Number.isFinite(aspectRatio)) {
                        aspectRatio = 1;
                    }
                    return {
                        setValue: { aspectRatio },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: { aspectRatio: true },
                    };
                }
            },
        };

        stateVariableDefinitions.state = {
            description:
                "The video's current playback state (e.g. playing, paused).",
            hasEssential: true,
            defaultValue: "initializing",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            ignoreFixed: true,
            returnDependencies: () => ({}),
            definition() {
                return { useEssentialOrDefaultValue: { state: true } };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                let desiredState =
                    desiredStateVariableValues.state.toLowerCase();
                let validValues = ["stopped", "playing"];
                if (!validValues.includes(desiredState)) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "state",
                            value: desiredState,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.time = {
            description: "The current playback time in seconds.",
            hasEssential: true,
            defaultValue: 0,
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            ignoreFixed: true,
            returnDependencies: () => ({}),
            definition() {
                return { useEssentialOrDefaultValue: { time: true } };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                let desiredTime = desiredStateVariableValues.time;
                if (!(desiredTime >= 0)) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "time",
                            value: desiredTime,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.duration = {
            description: "The total duration of the video in seconds.",
            hasEssential: true,
            defaultValue: null,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            ignoreFixed: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { duration: true },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "duration",
                        value: desiredStateVariableValues.duration,
                    },
                ],
            }),
        };

        stateVariableDefinitions.segmentsWatched = {
            hasEssential: true,
            defaultValue: null,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { segmentsWatched: true },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "segmentsWatched",
                        value: desiredStateVariableValues.segmentsWatched,
                    },
                ],
            }),
        };

        stateVariableDefinitions.secondsWatched = {
            description: "Total seconds the viewer has watched.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                segmentsWatched: {
                    dependencyType: "stateVariable",
                    variableName: "segmentsWatched",
                },
            }),
            definition({ dependencyValues }) {
                let secondsWatched = 0;
                if (dependencyValues.segmentsWatched) {
                    secondsWatched = dependencyValues.segmentsWatched.reduce(
                        (a, c) => a + c[1] - c[0],
                        0,
                    );
                }
                return { setValue: { secondsWatched } };
            },
        };

        stateVariableDefinitions.fractionWatched = {
            description:
                "Fraction of the video the viewer has watched (0 to 1).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                secondsWatched: {
                    dependencyType: "stateVariable",
                    variableName: "secondsWatched",
                },
                duration: {
                    dependencyType: "stateVariable",
                    variableName: "duration",
                },
            }),
            definition({ dependencyValues }) {
                const { secondsWatched, duration } = dependencyValues;

                // Until the player reports a duration, nothing can be a
                // fraction of it.
                if (!(duration > 0)) {
                    return { setValue: { fractionWatched: 0 } };
                }

                // The watched segments come from the times the player reports
                // when playback starts, pauses, seeks or ends, and those are
                // never exact: a viewer who watched every second can still be
                // left a fraction of a second short. Count the video as fully
                // watched if what is left unwatched is within that margin, so
                // credit based on `fractionWatched` reaches 1.
                const tolerance = Math.min(
                    FULLY_WATCHED_MAX_SECONDS_UNWATCHED,
                    duration * FULLY_WATCHED_MAX_FRACTION_UNWATCHED,
                );
                if (duration - secondsWatched <= tolerance) {
                    return { setValue: { fractionWatched: 1 } };
                }

                return {
                    setValue: {
                        fractionWatched: Math.max(
                            0,
                            Math.min(1, secondsWatched / duration),
                        ),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    /**
     * The instruction that records `duration`, reported by the player with a
     * playback event, as the video's duration when the video has no positive
     * one yet: the player can report 0 (or nothing) when it becomes ready,
     * before the video's metadata loads, and a duration of 0 would otherwise
     * keep `fractionWatched` at 0 for the rest of the visit (#2539). A
     * positive duration already recorded is kept: it came from the player
     * when it was ready, or from an earlier event, and `fractionWatched`
     * absorbs a small difference from the one reported while playing.
     */
    async durationUpdateInstructions(duration) {
        if (!(duration > 0) || (await this.stateValues.duration) > 0) {
            return [];
        }
        return [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "duration",
                value: duration,
            },
        ];
    }

    async recordVideoStarted({
        beginTime,
        duration,
        rate,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        this.coreFunctions.requestRecordEvent({
            verb: "played",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
                duration: duration,
            },
            context: {
                startingPoint: beginTime,
                rate: rate,
            },
        });
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "state",
                    value: "playing",
                },
                ...(await this.durationUpdateInstructions(duration)),
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }

    async recordVideoWatched({
        beginTime,
        endTime,
        duration,
        rates,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        this.coreFunctions.requestRecordEvent({
            verb: "watched",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
                duration: duration,
            },
            context: {
                startingPoint: beginTime,
                endingPoint: endTime,
                rates,
            },
        });

        let previousSegments = await this.stateValues.segmentsWatched;
        let segmentsWatched;

        // Get credit for the beginning and the end even though the player
        // typically doesn't report exactly 0 or the full duration. Both checks
        // apply to the same segment when the video is watched in one go.
        if (beginTime < 1) {
            beginTime = 0;
        }
        if (duration > 0 && endTime > duration - 2) {
            endTime = duration;
        }

        if (!previousSegments) {
            segmentsWatched = [[beginTime, endTime]];
        } else {
            segmentsWatched = [];
            let addedNew = false;

            // if merge new segment with previous segments if it almost overlaps
            // Note: include 1 second buffer since there is variation in the timestamps youtube reports
            // when pause and then continue
            for (let [ind, seg] of previousSegments.entries()) {
                if (endTime < seg[0] - 1) {
                    segmentsWatched.push([beginTime, endTime]);
                    segmentsWatched.push(...previousSegments.slice(ind));
                    addedNew = true;
                    break;
                } else if (beginTime > seg[1] + 1) {
                    segmentsWatched.push(seg);
                    continue;
                }
                // have overlap with segment
                beginTime = Math.min(seg[0], beginTime);
                endTime = Math.max(seg[1], endTime);
            }

            if (!addedNew) {
                segmentsWatched.push([beginTime, endTime]);
            }
        }

        // canSkipUpdatingRenderer is the video-specific part: segmentsWatched
        // (and the secondsWatched/fractionWatched derived from it) are not
        // rendered, so there is no optimistic edit to reconcile. Without it,
        // this component would be forced into the renderer-update set and
        // needlessly re-rendered on every watched segment as the video plays.
        // skipRendererUpdate is just the usual action idiom: defer the single
        // renderer fan-out to the trailing triggerChainedActions, which
        // performs it (or leaves it deferred if this action was itself
        // chained).
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "segmentsWatched",
                    value: segmentsWatched,
                },
                ...(await this.durationUpdateInstructions(duration)),
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
            canSkipUpdatingRenderer: true,
        });

        return await this.coreFunctions.triggerChainedActions({
            componentIdx: this.componentIdx,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async recordVideoPaused({
        endTime,
        duration,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        this.coreFunctions.requestRecordEvent({
            verb: "paused",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
                duration: duration,
            },
            context: {
                endingPoint: endTime,
            },
        });
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "state",
                    value: "stopped",
                },
                ...(await this.durationUpdateInstructions(duration)),
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }

    recordVideoSkipped({ beginTime, endTime, duration }) {
        this.coreFunctions.requestRecordEvent({
            verb: "skipped",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
                duration: duration,
            },
            context: {
                startingPoint: beginTime,
                endingPoint: endTime,
            },
        });
    }

    async recordVideoCompleted({
        duration,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        this.coreFunctions.requestRecordEvent({
            verb: "completed",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
                duration: duration,
            },
        });
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "state",
                    value: "stopped",
                },
                ...(await this.durationUpdateInstructions(duration)),
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }

    recordVisibilityChange({ isVisible }) {
        this.coreFunctions.requestRecordEvent({
            verb: "visibilityChanged",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
            },
            result: { isVisible },
        });
    }

    /**
     * The player is ready, reporting the video's `duration`. A duration that
     * is not positive (the player reports 0 before the video's metadata
     * loads) does not replace a positive one already known, such as one
     * saved from an earlier visit (#2539): a duration of 0 would make
     * `fractionWatched` 0 until the player reports a positive one. A
     * different positive duration replaces it. `recordVideoSourceChanged`
     * clears the duration, so a new video's ready report is never taken for
     * the old one's.
     */
    async recordVideoReady({
        duration,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        const keepDuration =
            !(duration > 0) && (await this.stateValues.duration) > 0;
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "state",
                    value: "stopped",
                },
                ...(keepDuration
                    ? []
                    : [
                          {
                              updateType: "updateValue",
                              componentIdx: this.componentIdx,
                              stateVariable: "duration",
                              value: duration,
                          },
                      ]),
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
            doNotSave: true, // video actions don't count as changing doc state
        });
    }

    /**
     * The video being shown has been replaced by a different one.
     *
     * `time` and `segmentsWatched` describe playback of one particular video,
     * so neither survives the change: a position of 0:05 in the old video says
     * nothing about the new one, and seconds watched of the old one over the
     * new one's duration is a meaningless `fractionWatched`. Carrying `time`
     * across was also actively harmful — the renderer reads a `time` that
     * differs from the position it last reported as a seek request, and so
     * seeked a freshly created player into the middle of a video the viewer
     * had never played.
     *
     * `duration` is cleared too: it is the old video's. Until the new player
     * reports, `fractionWatched` is 0 (as it is with no segments watched),
     * and `recordVideoReady` keeps a positive duration when it reports 0, so
     * the old one must not be there to keep.
     *
     * `state` is left alone too: a video that was playing when the source
     * changed should keep playing into the new source, which is what the
     * renderer's teardown relies on.
     *
     * No `doNotSave` here. `recordVideoReady` is the only sibling that sets
     * it (its `duration` is a property of the file, not of the session), and
     * this reset must not follow it: `setTime` saves
     * the position it records, so the reset has to be saved as well or the old
     * video's position is restored on the next load and the renderer seeks the
     * new video to it -- exactly the bug this action exists to prevent.
     */
    async recordVideoSourceChanged({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "time",
                    value: 0,
                },
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "segmentsWatched",
                    value: null,
                },
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "duration",
                    value: null,
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }

    async playVideo({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "state",
                    value: "playing",
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }

    async pauseVideo({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "state",
                    value: "stopped",
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }

    async setTime({
        time,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "time",
                    value: time,
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
        });
    }
}
