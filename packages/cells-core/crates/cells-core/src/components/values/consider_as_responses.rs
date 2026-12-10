//! `<considerAsResponses>`: its definition. Its answer plans it.

use crate::components::define::*;

component! {
    /// `<considerAsResponses>$P $Q</considerAsResponses>` inside an
    /// `<answer>`: each value it names is one of the answer's responses,
    /// recorded at submit (ADR 0098), as an input's is. It holds nothing
    /// of its own; outlining reads its references.
    tags: ["considerAsResponses"],
    flags: [owned],
    renders: Never,
    roles: [ConsiderAsResponses],
    props {
        // How many values it names: a constant its answer plans.
        numResponses: by_planner,
    }
    owner: Answer,
}
