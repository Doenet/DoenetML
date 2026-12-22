// The YouTube player code follows the current viewer's `video.tsx`, itself
// based on Ximera's YouTube player
// (https://github.com/XimeraProject/server/blob/master/public/javascripts/youtube.js).
import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponentWithPassthroughChildren } from "../types";
import { DescriptionAsDetails, DescriptionPopover } from "./_description";
import { useAppDispatch } from "../../state/hooks";
import { useT } from "../../i18n";
import { coreActions } from "../../state/redux-slices/core";
import { useYouTubeApi } from "./_use-youtube-api";
import {
    VideoWatchTracker,
    type VideoSample,
    type VideoWatchRecord,
} from "./_video-watch-tracker";
import "./video.css";

type VideoData = {
    props: {
        /** Its width: pixels when `isAbsolute`, else a percent of the line. */
        width: { size: number; isAbsolute: boolean };
        /** `left`, `center` or `right`, when it is a block. */
        horizontalAlign: string;
        /** `block`, or `inline` in the line of text. */
        displayMode: string;
        shortDescription: string;
        hidden: boolean;
        /** A YouTube video's id. */
        youtube: string | null;
        /** A video file's URL. */
        source: string | null;
        aspectRatio: number;
        /** `playing` or `stopped` when the document asks the player to
         * play or stop; else `initializing`. */
        state?: string;
        /** The position, in whole seconds, the document last set or the
         * player last reported. */
        time?: number;
    };
};

function widthCss(width: VideoData["props"]["width"] | undefined) {
    if (!width || !Number.isFinite(width.size)) return undefined;
    return width.isAbsolute ? `${width.size}px` : `${width.size}%`;
}

/** The current viewer's block layout of an image or a video
 * (`getNonInlineMediaLayoutStyles`). */
function blockLayout(horizontalAlign: string, mediaWidth: string | undefined) {
    const justifyContent = ["left", "center", "right"].includes(horizontalAlign)
        ? horizontalAlign
        : "center";
    return {
        outerStyle: {
            display: "flex",
            justifyContent,
            margin: "12px 0",
        } as React.CSSProperties,
        innerStyle: { width: "100%" } as React.CSSProperties,
        mediaContainerStyle: {
            display: "flex",
            justifyContent,
            width: "100%",
        } as React.CSSProperties,
        mediaColumnStyle: {
            display: "flex",
            flexDirection: "column",
            width: mediaWidth,
            maxWidth: "100%",
        } as React.CSSProperties,
    };
}

/** The file type a `<source>` names from its URL's extension. */
function videoType(source: string) {
    return `video/${source.split("/").pop()!.split(".").pop()}`;
}

/**
 * Video: a YouTube video's player, or a video file with its controls, laid
 * out as the current viewer lays one out (a focusable `div.video` around
 * the player, centered, left or right, or inline in the line).
 *
 * A YouTube player reports what the viewer watched, as the current viewer's
 * does: `recordVideoReady`, `recordVideoStarted`, `recordVideoWatched` and
 * `recordVideoSkipped` (worked out by `VideoWatchTracker` from the player's
 * events and its position polled every 200 ms), `recordVideoPaused`,
 * `recordVideoCompleted`, `setTime` each whole second, and
 * `recordVideoSourceChanged` when the video is replaced. It plays or stops
 * when the core's `state` asks, and seeks to the core's `time`.
 */
export const Video: BasicComponentWithPassthroughChildren<VideoData> = ({
    node,
    htmlId,
    children,
}) => {
    const props = node.data.props;
    const dispatch = useAppDispatch();
    const t = useT();
    const id = htmlId ?? `video-${node.data.id}`;

    const callAction = React.useCallback(
        (actionName: string, args?: Record<string, unknown>) => {
            const action: Action = {
                component: node.name,
                componentIdx: node.data.id,
                actionName,
                args: args ?? {},
            };
            dispatch(coreActions.dispatchAction(action));
        },
        [dispatch, node.name, node.data.id],
    );
    // The player's callbacks are made once, with the player: they reach
    // the current props and `callAction` through refs.
    const callActionRef = React.useRef(callAction);
    callActionRef.current = callAction;

    const player = React.useRef<any>(null);
    const tracker = React.useRef(new VideoWatchTracker());
    const lastPlayerState = React.useRef<any>(null);
    const pauseTimeoutId = React.useRef<any>(null);
    const pollIntervalId = React.useRef<any>(null);
    const lastSetTimeAction = React.useRef<number | null>(null);
    const lastCoreState = React.useRef<string | undefined | null>(null);

    // Only load the YouTube IFrame API for a YouTube video: a video file
    // must not make a request to youtube.com.
    const ytReady = useYouTubeApi(Boolean(props.youtube));

    // Tell the core when the video is replaced, so it drops the playback
    // state of the old one. The first render keeps what saved state gave.
    const lastVideoSource = React.useRef<string | null | undefined>(undefined);
    React.useEffect(() => {
        const videoSource = props.youtube ?? props.source ?? null;
        const previous = lastVideoSource.current;
        lastVideoSource.current = videoSource;
        if (previous !== undefined && previous !== videoSource) {
            callActionRef.current("recordVideoSourceChanged");
        }
    }, [props.youtube, props.source]);

    React.useEffect(() => {
        if (!props.youtube || !ytReady || !window.YT) {
            return;
        }

        const currentSample = (): VideoSample => ({
            position: player.current.getCurrentTime(),
            wallTime: performance.now(),
            rate: player.current.getPlaybackRate(),
        });

        const recordWatching = (
            records: VideoWatchRecord[],
            duration: number,
        ) => {
            for (const record of records) {
                if (record.kind === "watched") {
                    callActionRef.current("recordVideoWatched", {
                        beginTime: record.beginTime,
                        endTime: record.endTime,
                        duration,
                        rates: record.rates,
                    });
                } else {
                    callActionRef.current("recordVideoSkipped", {
                        beginTime: record.beginTime,
                        endTime: record.endTime,
                        duration,
                    });
                }
            }
        };

        // The player reports no event for a seek, so its position is polled
        // while it plays, and a jump further than playback explains is one.
        const pollCurrentTime = () => {
            const sample = currentSample();
            recordWatching(
                tracker.current.sample(sample),
                player.current.getDuration(),
            );
            const roundTime = Math.floor(sample.position);
            if (roundTime !== lastSetTimeAction.current) {
                lastSetTimeAction.current = roundTime;
                callActionRef.current("setTime", { time: roundTime });
            }
        };

        const onPlayerReady = () => {
            callActionRef.current("recordVideoReady", {
                duration: player.current.getDuration(),
            });
        };

        const onPlayerStateChange = (event: any) => {
            const PlayerState = window.YT!.PlayerState;
            const duration = player.current.getDuration();

            switch (event.data) {
                case PlayerState.PLAYING:
                    if (pauseTimeoutId.current !== null) {
                        // A pause this quickly followed by playing is a
                        // seek, not the viewer pausing.
                        clearTimeout(pauseTimeoutId.current);
                        pauseTimeoutId.current = null;
                        recordWatching(
                            tracker.current.sample(currentSample()),
                            duration,
                        );
                    }
                    if (lastPlayerState.current !== event.data) {
                        const sample = currentSample();
                        clearInterval(pollIntervalId.current);
                        pollIntervalId.current = window.setInterval(
                            pollCurrentTime,
                            200,
                        );
                        // Starting where it was not paused is a skip.
                        recordWatching(tracker.current.play(sample), duration);
                        callActionRef.current("recordVideoStarted", {
                            beginTime: sample.position,
                            duration,
                            rate: sample.rate,
                        });
                        lastPlayerState.current = event.data;
                    }
                    break;

                case PlayerState.PAUSED: {
                    // A seek reports PAUSED then BUFFERING or PLAYING: wait
                    // 250 ms before taking it as a pause.
                    const pausedSample = currentSample();
                    clearTimeout(pauseTimeoutId.current);
                    pauseTimeoutId.current = setTimeout(() => {
                        pauseTimeoutId.current = null;
                        clearInterval(pollIntervalId.current);
                        recordWatching(
                            tracker.current.stop(pausedSample, "paused"),
                            duration,
                        );
                        callActionRef.current("recordVideoPaused", {
                            endTime: pausedSample.position,
                            duration,
                        });
                        lastPlayerState.current = event.data;
                    }, 250);
                    break;
                }

                case PlayerState.BUFFERING:
                    clearTimeout(pauseTimeoutId.current);
                    pauseTimeoutId.current = null;
                    if (tracker.current.playing) {
                        recordWatching(
                            tracker.current.stop(currentSample(), "buffering"),
                            duration,
                        );
                        lastPlayerState.current = event.data;
                    }
                    break;

                case PlayerState.ENDED: {
                    // Taken as the viewer completing the video, as the
                    // current viewer takes it.
                    clearInterval(pollIntervalId.current);
                    clearTimeout(pauseTimeoutId.current);
                    pauseTimeoutId.current = null;
                    // The watched segment runs to the end, though the
                    // player's position is often a little short of it.
                    const sample = currentSample();
                    recordWatching(
                        tracker.current.stop(
                            sample,
                            "ended",
                            Math.max(sample.position, duration),
                        ),
                        duration,
                    );
                    callActionRef.current("recordVideoCompleted", {
                        duration,
                    });
                    lastPlayerState.current = event.data;
                    break;
                }

                case PlayerState.UNSTARTED:
                    lastPlayerState.current = event.data;
                    break;
            }
        };

        const onPlaybackRateChange = (event: any) => {
            recordWatching(
                tracker.current.rateChanged({
                    position: player.current.getCurrentTime(),
                    wallTime: performance.now(),
                    rate: event.data,
                }),
                player.current.getDuration(),
            );
        };

        player.current = new window.YT.Player(id, {
            playerVars: {
                autoplay: 0,
                controls: 1,
                modestbranding: 1,
                rel: 0,
            },
            events: {
                onReady: onPlayerReady,
                onStateChange: onPlayerStateChange,
                onPlaybackRateChange,
            },
        });
        return () => {
            // Stop the timers before the player goes.
            clearInterval(pollIntervalId.current);
            clearTimeout(pauseTimeoutId.current);
            player.current?.destroy();
            player.current = null;
            lastCoreState.current = null;
            lastPlayerState.current = null;
            lastSetTimeAction.current = null;
            tracker.current = new VideoWatchTracker();
        };
    }, [props.youtube, ytReady, id]);

    // Play, stop or seek as the core asks.
    if (player.current?.getPlayerState) {
        const PlayerState = window.YT!.PlayerState;
        const playerState = player.current.getPlayerState();
        if (props.state !== lastCoreState.current) {
            if (props.state === "playing") {
                if (
                    playerState === PlayerState.UNSTARTED ||
                    playerState === PlayerState.PAUSED ||
                    playerState === PlayerState.CUED ||
                    playerState === PlayerState.ENDED
                ) {
                    player.current.playVideo();
                }
            } else if (props.state === "stopped") {
                if (playerState === PlayerState.PLAYING) {
                    player.current.pauseVideo();
                }
            }
            lastCoreState.current = props.state;
        }

        if (props.time !== Number(lastSetTimeAction.current)) {
            let time = props.time ?? 0;
            const duration = player.current.getDuration();
            // Until its metadata loads the player's duration is 0, which
            // would clamp a saved position away.
            if (duration > 0 && time > duration) {
                time = Math.floor(duration);
                callAction("setTime", { time });
            }
            if (time !== Number(lastSetTimeAction.current)) {
                if (
                    playerState === PlayerState.CUED &&
                    props.state !== "playing"
                ) {
                    // Seeking a cued player starts it: cue the video at
                    // the position instead.
                    player.current.cueVideoById({
                        videoId: props.youtube,
                        startSeconds: time,
                    });
                } else {
                    player.current.seekTo(time, true);
                }
                lastSetTimeAction.current = time;
            }
        }
    }

    if (props.hidden) return null;

    const mediaWidth = widthCss(props.width);
    const videoStyle: React.CSSProperties = {
        maxWidth: "100%",
        width: mediaWidth,
        aspectRatio: String(props.aspectRatio || 16 / 9),
    };
    const shortDescription = props.shortDescription || undefined;

    // Its `<description>`, the one child drawn: under the player in a
    // disclosure, or behind a button when the video is inline.
    const descriptionChild = React.Children.toArray(children).find(
        (child) => typeof child !== "string",
    );
    const inline = props.displayMode === "inline";
    let descriptionId: string | undefined = undefined;
    let description: React.ReactNode = null;
    if (descriptionChild) {
        descriptionId = `${id}-description-content`;
        const content = <div id={descriptionId}>{descriptionChild}</div>;
        description = inline ? (
            <DescriptionPopover>{content}</DescriptionPopover>
        ) : (
            <DescriptionAsDetails>{content}</DescriptionAsDetails>
        );
    }

    let videoTag: React.ReactNode;
    if (props.youtube) {
        videoTag = (
            <iframe
                // A new iframe for a new video: the effect's cleanup
                // destroys the old player, and a new one binds to it.
                key={props.youtube}
                id={id}
                style={videoStyle}
                src={`https://www.youtube.com/embed/${props.youtube}?enablejsapi=1&rel=0`}
                allow="autoplay; fullscreen"
                title={shortDescription}
                aria-details={descriptionId}
            />
        );
    } else if (props.source) {
        videoTag = (
            <video
                className="video"
                id={id}
                controls
                style={videoStyle}
                title={shortDescription}
                aria-details={descriptionId}
            >
                <source src={props.source} type={videoType(props.source)} />
                {t(
                    "video-not-supported",
                    undefined,
                    "Your browser does not support the <video> tag.",
                )}
            </video>
        );
    } else {
        videoTag = <span id={id}></span>;
    }

    if (inline) {
        return (
            <div
                tabIndex={0}
                className="video"
                id={`${id}-container`}
                style={{
                    display: "inline-block",
                    verticalAlign: "middle",
                    margin: "12px 0",
                }}
            >
                <div style={{ display: "inline-flex", alignItems: "start" }}>
                    {videoTag}
                    {description}
                </div>
            </div>
        );
    }
    const { outerStyle, innerStyle, mediaContainerStyle, mediaColumnStyle } =
        blockLayout(props.horizontalAlign, mediaWidth);
    return (
        <div
            tabIndex={0}
            className="video"
            id={`${id}-container`}
            style={outerStyle}
        >
            <div style={innerStyle}>
                <div style={mediaContainerStyle}>{videoTag}</div>
                {description && (
                    <div style={mediaContainerStyle}>
                        <div style={mediaColumnStyle}>{description}</div>
                    </div>
                )}
            </div>
        </div>
    );
};
