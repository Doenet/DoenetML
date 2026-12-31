//! `<video>`: its size and width (`video.test.ts`).

use crate::spec;

spec! {
    video;

    case "full by default, else its preset or the nearest to its width" {
        doenet r#"<video name="v"><shortDescription>v</shortDescription></video>
                  <video name="small" size="small"><shortDescription>v</shortDescription></video>
                  <video name="w200" width="200"><shortDescription>v</shortDescription></video>"#;
        expect { "v.width" = "850px", "small.width" = "255px", "w200.width" = "255px" }
    }

    // ADR 0078: the text of its size, settled from its literal attributes.
    case "its size is full by default, else the nearest to its width" {
        doenet r#"<video name="v"><shortDescription>v</shortDescription></video>
                  <video name="w100" width="100px"><shortDescription>v</shortDescription></video>"#;
        expect { "v.size" = "full", "w100.size" = "tiny" }
    }

    // ATTRIBUTES-1.2, 1.3 (#3010).
    case "its size and width follow references" {
        doenet r#"<number name="w">30</number><textInput name="t" prefill="tiny"><label>t</label></textInput>
                  <video name="v" width="$w%"><shortDescription>v</shortDescription></video>
                  <video name="s" size="$t"><shortDescription>v</shortDescription></video>"#;
        expect { "v.width" = "255px", "s.width" = "70px" }
        diagnostics ["cells-setting-default"]
        request { "t.value" = "up" }
        expect { "s.width" = "850px" }
    }

    case "a width that is no size is its default, with a warning" {
        doenet r#"<video name="v" width="wide"><shortDescription>v</shortDescription></video>"#;
        expect { "v.size" = "full", "v.width" = "850px" }
        diagnostics["cells-bad-size"]
    }

    // #3002, CORE-REQUESTS row 66: what its player reports, as the current
    // core's Video.js keeps it.
    case "a video starts initializing, at 0, with nothing watched" {
        doenet r#"<video name="v" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>
                  <text name="d">$v.duration</text>"#;
        expect {
            // Its duration a blank until the player says (C5).
            "d.value" = "＿",
            "v.state" = "initializing",
            "v.time" = 0,
            "v.secondsWatched" = 0,
            "v.fractionWatched" = 0,
        }
    }

    case "segments watched merge, and a fraction within the player's error is 1" {
        doenet r#"<video name="v" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>"#;
        act("v", "recordVideoReady", [100])
        expect { "v.state" = "stopped", "v.duration" = 100, "v.fractionWatched" = 0 }
        act("v", "recordVideoStarted", [0, 100])
        expect { "v.state" = "playing" }
        act("v", "recordVideoWatched", [0.5, 30, 100])
        expect { "v.secondsWatched" = 30, "v.fractionWatched" = 0.3 }
        act("v", "recordVideoWatched", [50, 60, 100])
        expect { "v.secondsWatched" = 40, "v.fractionWatched" = 0.4 }
        // Within a second of the first: merged with it, not counted twice.
        act("v", "recordVideoWatched", [30.5, 50.5, 100])
        expect { "v.secondsWatched" = 60 }
        // Its end within 2 seconds of the duration is the end.
        act("v", "recordVideoWatched", [59, 98.5, 100])
        expect { "v.secondsWatched" = 100, "v.fractionWatched" = 1 }
        act("v", "recordVideoPaused", [98.5, 100])
        expect { "v.state" = "stopped" }
    }

    case "a duration reported as 0 keeps the one known, and a new source clears what was watched" {
        doenet r#"<video name="v" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>
                  <text name="d">$v.duration</text>"#;
        act("v", "recordVideoReady", [200])
        act("v", "recordVideoWatched", [0, 50, 0])
        expect { "v.duration" = 200, "v.secondsWatched" = 50, "v.fractionWatched" = 0.25 }
        act("v", "setTime", [42])
        expect { "v.time" = 42 }
        act("v", "recordVideoSourceChanged")
        expect { "v.time" = 0, "v.secondsWatched" = 0, "v.fractionWatched" = 0, "d.value" = "＿" }
    }
}
