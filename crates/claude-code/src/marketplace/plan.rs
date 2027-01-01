//! The `Dscar.ClaudeCode/Marketplace` resource's decisions that its parent
//! module doesn't already hold.

use crate::marketplace::error::Error;
use crate::marketplace::{Desired, Held, settled};

/// Whether `set` left marketplace `name` as `desired` asks, from what Claude
/// lists after.
///
/// # Errors
///
/// When it didn't: the marketplace is missing after an add, or still listed
/// after a remove.
pub(crate) fn verify(name: &str, desired: &Desired, after: Option<&Held>) -> Result<(), Error> {
    if settled(desired, after) {
        return Ok(());
    }
    let name = name.to_owned();
    Err(match desired {
        Desired::Present { .. } => Error::MissingAfterAdd { name },
        Desired::Absent => Error::LeftAfterRemove { name },
    })
}

#[cfg(test)]
mod tests {
    use super::verify;
    use crate::marketplace::error::Error;
    use crate::marketplace::{Desired, Held};

    fn present() -> Desired {
        Desired::Present {
            repo: "Owner/lsps".to_owned(),
        }
    }

    fn held() -> Held {
        Held {
            repo: Some("Owner/lsps".to_owned()),
        }
    }

    #[test]
    fn accepts_a_marketplace_listed_from_its_repo() {
        assert!(verify("lsps", &present(), Some(&held())).is_ok());
    }

    #[test]
    fn names_a_marketplace_missing_after_adding_it() {
        assert!(matches!(
            verify("lsps", &present(), None),
            Err(Error::MissingAfterAdd { name }) if name == "lsps"
        ));
    }

    #[test]
    fn names_a_marketplace_still_listed_after_removing_it() {
        assert!(matches!(
            verify("lsps", &Desired::Absent, Some(&held())),
            Err(Error::LeftAfterRemove { name }) if name == "lsps"
        ));
    }

    #[test]
    fn accepts_a_removed_marketplace_no_longer_listed() {
        assert!(verify("lsps", &Desired::Absent, None).is_ok());
    }
}
