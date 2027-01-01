//! Why a `Dscar.ClaudeCode/Marketplace` operation failed, as data, with each
//! message wording only its own part and leaving its cause to its source.

use crate::claude;

/// Why an operation failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Running `claude` failed.
    #[error(transparent)]
    Claude(#[from] claude::Error),
    /// `claude plugin marketplace list` printed something other than its
    /// JSON listing.
    #[error("couldn't read Claude's marketplaces")]
    ListingUnparsable { source: serde_json::Error },
    /// An instance keeps a marketplace added without naming its repo.
    #[error("a marketplace to keep added needs its repo")]
    NoRepo,
    /// Marketplace `name` is added from `from`, a GitHub repo or `None` for
    /// another kind of source, where the instance declares `repo`.
    #[error(
        "the {name} marketplace is added from {}, not {repo}; remove it to add it from \
         {repo}, and reinstall its plugins",
        from.as_deref().unwrap_or("a source other than GitHub")
    )]
    FromElsewhere {
        name: String,
        from: Option<String>,
        repo: String,
    },
    /// Claude doesn't list marketplace `name` after `set` added it.
    #[error(
        "Claude doesn't list the {name} marketplace after adding it; check that its \
         manifest names it so"
    )]
    MissingAfterAdd { name: String },
    /// Claude still lists marketplace `name` after `set` removed it.
    #[error(
        "Claude still lists the {name} marketplace after removing it from user settings; \
         another scope may declare it"
    )]
    LeftAfterRemove { name: String },
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn words_a_marketplace_from_another_kind_of_source() {
        let error = Error::FromElsewhere {
            name: "lsps".to_owned(),
            from: None,
            repo: "Owner/lsps".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "the lsps marketplace is added from a source other than GitHub, not Owner/lsps; \
             remove it to add it from Owner/lsps, and reinstall its plugins"
        );
    }

    #[test]
    fn words_a_marketplace_from_another_repo() {
        let error = Error::FromElsewhere {
            name: "lsps".to_owned(),
            from: Some("Fork/lsps".to_owned()),
            repo: "Owner/lsps".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "the lsps marketplace is added from Fork/lsps, not Owner/lsps; \
             remove it to add it from Owner/lsps, and reinstall its plugins"
        );
    }

    #[test]
    fn words_unparsable_marketplaces() {
        let source = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        let error = Error::ListingUnparsable { source };
        assert_eq!(error.to_string(), "couldn't read Claude's marketplaces");
    }

    #[test]
    fn words_a_marketplace_missing_after_adding_it() {
        let error = Error::MissingAfterAdd {
            name: "lsps".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "Claude doesn't list the lsps marketplace after adding it; check that its \
             manifest names it so"
        );
    }

    #[test]
    fn words_a_marketplace_left_after_removing_it() {
        let error = Error::LeftAfterRemove {
            name: "lsps".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "Claude still lists the lsps marketplace after removing it from user settings; \
             another scope may declare it"
        );
    }
}
