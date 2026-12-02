//! Diagnostics: what the build reports about a document beyond the cells it
//! makes. An error names an element that could not be built and stands in
//! the document as an `_error` component; a warning, an info or an
//! accessibility finding names an element that was.
//!
//! A diagnostic is a function of the document text alone and names its
//! DAST node, not a source position.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::Error;
use crate::dast::NodeId;

/// A diagnostic's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// An element that could not be built; it stands as an `_error` component.
    Error,
    /// An element that was built but likely does not do what its author meant.
    Warning,
    /// A note on behavior an author may not expect, which is not a mistake.
    Info,
    /// An accessibility issue in an element that was built; see
    /// [`Diagnostic::level`].
    Accessibility,
}

/// A finding about the source, of a [`Kind`] (an error, a warning, a note or
/// an accessibility issue), at the node it is about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Diagnostic {
    /// Whether the element failed to build, or what sort of finding this is.
    pub kind: Kind,
    /// Accessibility only: 1 is a WCAG AA violation, 2 advisory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// The stable name of the situation: a `doenet-` code of the i18n
    /// registry where it has one, else a `cells-` code of this core's own.
    pub code: &'static str,
    /// The finding as an English sentence.
    pub message: String,
    /// The DAST node the diagnostic is about; none for a finding about the
    /// document as a whole (a cycle).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<NodeId>,
    /// The values that fill the coded message's blanks, for a caller that
    /// renders the code in another language.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<&'static str, String>,
}

impl Diagnostic {
    /// The element at `node` could not be built because of `error`.
    pub fn error(node: Option<NodeId>, error: &Error) -> Diagnostic {
        Diagnostic {
            kind: Kind::Error,
            level: None,
            code: error.code(),
            message: error.to_string(),
            node,
            args: BTreeMap::new(),
        }
    }

    /// A warning with code `code` about the element at `node`.
    pub fn warning(code: &'static str, node: Option<NodeId>, message: String) -> Diagnostic {
        Diagnostic {
            kind: Kind::Warning,
            level: None,
            code,
            message,
            node,
            args: BTreeMap::new(),
        }
    }

    /// An info with code `code` about the element at `node`.
    pub fn info(code: &'static str, node: Option<NodeId>, message: String) -> Diagnostic {
        Diagnostic {
            kind: Kind::Info,
            level: None,
            code,
            message,
            node,
            args: BTreeMap::new(),
        }
    }

    /// An accessibility finding of `level` (1 AA, 2 advisory) about the element
    /// at `node`, with the `args` its coded message fills in.
    pub fn accessibility(
        level: u8,
        code: &'static str,
        node: NodeId,
        message: String,
        args: BTreeMap<&'static str, String>,
    ) -> Diagnostic {
        Diagnostic {
            kind: Kind::Accessibility,
            level: Some(level),
            code,
            message,
            node: Some(node),
            args,
        }
    }
}

/// The order a list is reported in: by node, so the list follows the
/// document, with findings about the whole document last.
pub(crate) fn sort(list: &mut [Diagnostic]) {
    list.sort_by(|a, b| {
        let key = |d: &Diagnostic| {
            (
                d.node.unwrap_or(NodeId::NONE),
                d.kind,
                d.code,
                d.message.clone(),
            )
        };
        key(a).cmp(&key(b))
    });
}

impl Error {
    /// The code of the diagnostic an error becomes: a `doenet-` code where
    /// the registry names the same situation, a `cells-` code otherwise.
    pub fn code(&self) -> &'static str {
        use Error::*;
        match self {
            Json(_) => "cells-invalid-json",
            WireFormat(_) => "cells-invalid-wire-format",
            // component-type-invalid
            UnsupportedTag(_) | RetiredListTag { .. } => "doenet-e0002",
            UnsupportedAttribute { .. } => "cells-unsupported-attribute",
            DuplicateName(_) => "cells-duplicate-name",
            // reference-multiple-referents
            AmbiguousName(_) => "doenet-w0105",
            // reference-no-referent
            UnknownName(_) => "doenet-w0104",
            UnknownProp { .. } => "cells-unknown-prop",
            PathTooDeep(_) => "cells-path-too-deep",
            NoDefaultProp(_) => "cells-no-default-prop",
            UncopyableType(_) => "cells-uncopyable-type",
            ExtendTypeMismatch { .. } | ExtendNotA { .. } => "cells-extend-type-mismatch",
            // The principles' e0062, not in this branch's registry yet.
            InputFromValue { .. } => "cells-input-from-value",
            BoxedReferent(_) => "cells-boxed-referent",
            ArityMismatch { .. } => "cells-arity-mismatch",
            BadValue { .. } => "cells-bad-attribute-value",
            BadLiteralParam(_) => "cells-bad-literal-param",
            // composite-circular-dependency
            Cycle(_) => "doenet-e0005",
            DynamicIndex(_) => "cells-dynamic-index",
            BadIndex(_) => "cells-bad-index",
            NotIndexable(_) => "cells-not-indexable",
            NoEntry { .. } => "cells-no-entry",
            AmbiguousIteration(..) => "cells-ambiguous-iteration",
            BadCollectType(_) => "cells-bad-collect-type",
            BadCollect => "cells-bad-collect",
            BadMath { .. } => "cells-bad-math",
            Unsupported(_) => "cells-unsupported",
            ListKindsMix { .. } => "doenet-e0076",
            TypeCycle(_) => "cells-type-cycle",
            NoResponse(_) => "doenet-e0101",
            SeveralResponses(_) => "doenet-e0102",
            TypeChainSeveral { .. } => "cells-type-several",
            MathListInList(_) => "doenet-e0098",
            ListTypeUnknown(_) => "doenet-e0099",
            OtherRelease { .. } => "cells-other-release",
            Banned(_) => "cells-banned",
            NotInInterface { .. } => "cells-not-in-interface",
            ChoiceNotConstant { .. } => "cells-choice-not-constant",
            ChoiceDomain { .. } => "cells-choice-domain",
            CopyWithStateRedraws { .. } => "doenet-e0068",
            CopyWithStateAddsOptions { .. } => "doenet-e0069",
            Unchecked(_) => "cells-unchecked",
            Internal(_) | AwaitsClones { .. } => "cells-internal",
        }
    }
}
