use std::fmt::{Display, Formatter};

/// A scraping error.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum ScrapeError {
    /// An invalid selection.
    InvalidSelection {
        /// The invalid selection.
        selection: String,

        /// The reason the selection was invalid.
        message: String,
    },

    /// Expected a single value but got multiple.
    ExpectedOneGotMultiple {
        /// The selection with multiple matches.
        selection: String,
    },

    /// Expected a single value but got none.
    ExpectedOneGotNone {
        /// The selection with no matches.
        selection: String,
    },

    /// Expected a single value or no values but got multiple.
    ExpectedOptionalGotMultiple {
        /// The selection with multiple matches.
        selection: String,
    },

    /// The selected element did not have the expected attribute.
    MissingAttribute {
        /// The selection of the element.
        selection: String,

        /// The name of the missing attribute.
        att: String,
    },

    /// An uncategorized error.
    Other(String),
}

impl Display for ScrapeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSelection { selection, message } => {
                write!(f, "invalid selection '{}': {}", selection, message)
            }
            Self::ExpectedOneGotMultiple { selection } => {
                write!(f, "expected one, got multiple: {}", selection)
            }
            Self::ExpectedOneGotNone { selection } => {
                write!(f, "expected one, got none: {}", selection)
            }
            Self::ExpectedOptionalGotMultiple { selection } => {
                write!(f, "expected one or none, got multiple: {}", selection)
            }
            Self::MissingAttribute { selection, att } => {
                write!(f, "missing attribute '{}': {}", att, selection)
            }
            Self::Other(message) => {
                write!(f, "error scraping page: {}", message)
            }
        }
    }
}

impl std::error::Error for ScrapeError {}
