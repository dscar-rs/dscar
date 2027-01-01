//! The `Dscar.ClaudeCode/Marketplace` resource's shell: it reads the
//! marketplace Claude holds and runs the `claude` commands that bring it to
//! the instance, all through `Effects`.

use crate::marketplace::effects::Effects;
use crate::marketplace::error::Error;
use crate::marketplace::instance::Instance;
use crate::marketplace::{Held, commands, held, plan, recorded, settled};
use crate::store::Recorded;
use dscar_resource::{Resource, Tested};

/// The resource: one plugin marketplace, as `Instance` describes, reaching
/// Claude's plugin store and `claude` through `effects`.
pub struct Marketplace<E> {
    effects: E,
}

impl<E: Effects> Marketplace<E> {
    /// The resource, acting through `effects`.
    pub fn new(effects: E) -> Self {
        Self { effects }
    }

    /// The marketplace Claude holds under `name` now: from its plugin store,
    /// or from `claude plugin marketplace list` where the store can't be
    /// read.
    fn observe(&self, name: &str) -> Result<Option<Held>, Error> {
        match recorded(self.effects.known_marketplaces().as_deref(), name) {
            Recorded::Read(held) => Ok(held),
            Recorded::Unreadable => self.listed(name),
        }
    }

    /// The marketplace `claude plugin marketplace list` reports under
    /// `name`. `set` asks this way after its own change, so its check rests
    /// on what Claude reports rather than on when it writes the store.
    fn listed(&self, name: &str) -> Result<Option<Held>, Error> {
        let args = ["plugin", "marketplace", "list", "--json"].map(str::to_owned);
        held(&self.effects.claude(&args)?, name)
    }
}

impl<E: Effects> Resource for Marketplace<E> {
    type Instance = Instance;
    type Error = Error;

    const TYPE: &'static str = "Dscar.ClaudeCode/Marketplace";
    const DESCRIPTION: &'static str = "One of Claude Code's plugin marketplaces, added at user scope from a GitHub repository through claude plugin marketplace add when Claude doesn't list it, or, where _exist is false, removed through claude plugin marketplace remove when it does. One added from another source is reported, not replaced.";
    const HANDLES_EXIST: bool = true;
    const IMPLEMENTS_PRETEST: bool = true;

    fn get(&self, instance: &Instance) -> Result<Instance, Error> {
        Ok(instance.report(self.observe(&instance.name)?))
    }

    fn test(&self, instance: &Instance) -> Result<Tested<Instance>, Error> {
        let desired = instance.desired()?;
        let held = self.observe(&instance.name)?;
        let current = settled(&desired, held.as_ref());
        Ok(Tested {
            state: instance.report(held),
            in_desired_state: current,
        })
    }

    fn set(&self, instance: &Instance) -> Result<Instance, Error> {
        let desired = instance.desired()?;
        /* dsc skips `test` for a resource that implements its own pretest,
         * so this runs on every apply: decide from the store, and ask
         * `claude` only to check a change it made. */
        let before = self.observe(&instance.name)?;
        let commands = commands(&instance.name, &desired, before.as_ref())?;
        if commands.is_empty() {
            return Ok(instance.report(before));
        }
        for args in commands {
            self.effects.claude(&args)?;
        }
        let after = self.listed(&instance.name)?;
        plan::verify(&instance.name, &desired, after.as_ref())?;
        Ok(instance.report(after))
    }
}

#[cfg(test)]
mod tests {
    use super::Marketplace;
    use crate::claude;
    use crate::marketplace::effects::Effects;
    use crate::marketplace::error::Error;
    use crate::marketplace::instance::Instance;
    use dscar_resource::Resource;
    use serde_json::json;
    use std::cell::RefCell;

    const STORED: &str = r#"{"lsps": {"source": {"source": "github", "repo": "Owner/lsps"}}}"#;
    const LISTED: &str = r#"[{"name": "lsps", "source": "github", "repo": "Owner/lsps"}]"#;
    const LIST: [&str; 4] = ["plugin", "marketplace", "list", "--json"];

    /// Claude as a plugin store and a listing held in memory. Only `list`
    /// prints anything; every other run changes nothing.
    #[derive(Default)]
    struct Fake {
        /// `known_marketplaces.json`, or `None` where it can't be read.
        store: Option<String>,
        /// What `claude plugin marketplace list --json` prints.
        listing: String,
        /// Whether `claude` exits nonzero on a run that changes something;
        /// the listing still prints.
        failing: bool,
        runs: RefCell<Vec<Vec<String>>>,
    }

    impl Fake {
        fn runs(&self) -> Vec<Vec<String>> {
            self.runs.borrow().clone()
        }
    }

    impl Effects for &Fake {
        fn known_marketplaces(&self) -> Option<String> {
            self.store.clone()
        }

        fn claude(&self, args: &[String]) -> Result<String, Error> {
            self.runs.borrow_mut().push(args.to_vec());
            if self.failing && args != LIST {
                return Err(Error::Claude(claude::Error::Failed {
                    args: args.to_vec(),
                    printed: "claude failed".to_owned(),
                }));
            }
            Ok(if args == LIST {
                self.listing.clone()
            } else {
                String::new()
            })
        }
    }

    fn lsps() -> Instance {
        serde_json::from_value(json!({"name": "lsps", "repo": "Owner/lsps"})).expect("an instance")
    }

    fn list() -> Vec<String> {
        LIST.map(str::to_owned).to_vec()
    }

    #[test]
    fn gets_a_marketplace_from_the_store_without_running_claude() {
        let fake = Fake {
            store: Some(STORED.to_owned()),
            ..Fake::default()
        };

        let _ = Marketplace::new(&fake).get(&lsps());

        assert_eq!(fake.runs(), Vec::<Vec<String>>::new());
    }

    #[test]
    fn gets_a_marketplace_from_the_listing_where_the_store_is_unreadable() {
        let fake = Fake {
            listing: LISTED.to_owned(),
            ..Fake::default()
        };

        let _ = Marketplace::new(&fake).get(&lsps());

        assert_eq!(fake.runs(), vec![list()]);
    }

    #[test]
    fn sets_a_marketplace_the_store_holds_as_declared_without_running_claude() {
        let fake = Fake {
            store: Some(STORED.to_owned()),
            ..Fake::default()
        };

        let _ = Marketplace::new(&fake).set(&lsps());

        assert_eq!(fake.runs(), Vec::<Vec<String>>::new());
    }

    #[test]
    fn sets_a_missing_marketplace_by_adding_it_then_listing() {
        let fake = Fake {
            store: Some("{}".to_owned()),
            listing: LISTED.to_owned(),
            ..Fake::default()
        };

        let _ = Marketplace::new(&fake).set(&lsps());

        assert_eq!(
            fake.runs(),
            vec![
                [
                    "plugin",
                    "marketplace",
                    "add",
                    "--scope",
                    "user",
                    "Owner/lsps"
                ]
                .map(str::to_owned)
                .to_vec(),
                list(),
            ]
        );
    }

    #[test]
    fn fails_to_set_when_the_listing_lacks_the_added_marketplace() {
        let fake = Fake {
            store: Some("{}".to_owned()),
            listing: "[]".to_owned(),
            ..Fake::default()
        };

        assert!(matches!(
            Marketplace::new(&fake).set(&lsps()),
            Err(Error::MissingAfterAdd { name }) if name == "lsps"
        ));
    }

    #[test]
    fn fails_to_set_when_claude_fails() {
        let fake = Fake {
            store: Some("{}".to_owned()),
            failing: true,
            ..Fake::default()
        };

        assert!(matches!(
            Marketplace::new(&fake).set(&lsps()),
            Err(Error::Claude(claude::Error::Failed { printed, .. })) if printed == "claude failed"
        ));
    }
}
