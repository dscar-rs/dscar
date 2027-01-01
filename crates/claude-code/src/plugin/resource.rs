//! The `Dscar.ClaudeCode/Plugin` resource's shell: it reads whether Claude
//! has the plugin installed and runs the `claude` commands that bring it to
//! the instance, all through `Effects`.

use crate::plugin::effects::Effects;
use crate::plugin::error::Error;
use crate::plugin::instance::Instance;
use crate::plugin::{commands, installed, plan, recorded};
use crate::store::Recorded;
use dscar_resource::{Resource, Tested};

/// The resource: one plugin, as `Instance` describes, reaching Claude's
/// plugin store and `claude` through `effects`.
pub struct Plugin<E> {
    effects: E,
}

impl<E: Effects> Plugin<E> {
    /// The resource, acting through `effects`.
    pub fn new(effects: E) -> Self {
        Self { effects }
    }

    /// Whether Claude has `plugin` installed at user scope now: from its
    /// plugin store, or from `claude plugin list` where the store can't be
    /// read.
    fn observe(&self, plugin: &str) -> Result<bool, Error> {
        match recorded(self.effects.installed_plugins().as_deref(), plugin) {
            Recorded::Read(installed) => Ok(installed),
            Recorded::Unreadable => self.listed(plugin),
        }
    }

    /// Whether `claude plugin list` reports `plugin` installed at user
    /// scope. `set` asks this way after its own change, so its check rests
    /// on what Claude reports rather than on when it writes the store.
    fn listed(&self, plugin: &str) -> Result<bool, Error> {
        let args = ["plugin", "list", "--json"].map(str::to_owned);
        installed(&self.effects.claude(&args)?, plugin)
    }
}

impl<E: Effects> Resource for Plugin<E> {
    type Instance = Instance;
    type Error = Error;

    const TYPE: &'static str = "Dscar.ClaudeCode/Plugin";
    const DESCRIPTION: &'static str = "One of Claude Code's plugins, installed at user scope through claude plugin install when it isn't, or, where _exist is false, uninstalled through claude plugin uninstall when it is. Whether it's enabled is left to Claude's settings.";
    const HANDLES_EXIST: bool = true;
    const IMPLEMENTS_PRETEST: bool = true;

    fn get(&self, instance: &Instance) -> Result<Instance, Error> {
        Ok(instance.report(self.observe(&instance.plugin)?))
    }

    fn test(&self, instance: &Instance) -> Result<Tested<Instance>, Error> {
        let held = self.observe(&instance.plugin)?;
        Ok(Tested {
            state: instance.report(held),
            in_desired_state: held == instance.exist.0,
        })
    }

    fn set(&self, instance: &Instance) -> Result<Instance, Error> {
        /* dsc skips `test` for a resource that implements its own pretest,
         * so this runs on every apply: decide from the store, and ask
         * `claude` only to check a change it made. */
        let before = self.observe(&instance.plugin)?;
        let commands = commands(&instance.plugin, instance.exist.0, before);
        if commands.is_empty() {
            return Ok(instance.report(before));
        }
        for args in commands {
            self.effects.claude(&args)?;
        }
        let after = self.listed(&instance.plugin)?;
        plan::verify(&instance.plugin, instance.exist.0, after)?;
        Ok(instance.report(after))
    }
}

#[cfg(test)]
mod tests {
    use super::Plugin;
    use crate::claude;
    use crate::plugin::effects::Effects;
    use crate::plugin::error::Error;
    use crate::plugin::instance::Instance;
    use dscar_resource::Resource;
    use serde_json::json;
    use std::cell::RefCell;

    const STORED: &str = r#"{"version": 2, "plugins": {"vtsls@lsps": [{"scope": "user"}]}}"#;
    const LISTED: &str = r#"[{"id": "vtsls@lsps", "scope": "user"}]"#;
    const LIST: [&str; 3] = ["plugin", "list", "--json"];

    /// Claude as a plugin store and a listing held in memory. Only `list`
    /// prints anything; every other run changes nothing.
    #[derive(Default)]
    struct Fake {
        /// `installed_plugins.json`, or `None` where it can't be read.
        store: Option<String>,
        /// What `claude plugin list --json` prints.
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
        fn installed_plugins(&self) -> Option<String> {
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

    fn vtsls() -> Instance {
        serde_json::from_value(json!({"plugin": "vtsls@lsps"})).expect("an instance")
    }

    fn list() -> Vec<String> {
        LIST.map(str::to_owned).to_vec()
    }

    #[test]
    fn gets_a_plugin_from_the_store_without_running_claude() {
        let fake = Fake {
            store: Some(STORED.to_owned()),
            ..Fake::default()
        };

        let _ = Plugin::new(&fake).get(&vtsls());

        assert_eq!(fake.runs(), Vec::<Vec<String>>::new());
    }

    #[test]
    fn gets_a_plugin_from_the_listing_where_the_store_is_unreadable() {
        let fake = Fake {
            listing: LISTED.to_owned(),
            ..Fake::default()
        };

        let _ = Plugin::new(&fake).get(&vtsls());

        assert_eq!(fake.runs(), vec![list()]);
    }

    #[test]
    fn sets_a_plugin_the_store_holds_as_declared_without_running_claude() {
        let fake = Fake {
            store: Some(STORED.to_owned()),
            ..Fake::default()
        };

        let _ = Plugin::new(&fake).set(&vtsls());

        assert_eq!(fake.runs(), Vec::<Vec<String>>::new());
    }

    #[test]
    fn sets_a_missing_plugin_by_installing_it_then_listing() {
        let fake = Fake {
            store: Some(r#"{"version": 2, "plugins": {}}"#.to_owned()),
            listing: LISTED.to_owned(),
            ..Fake::default()
        };

        let _ = Plugin::new(&fake).set(&vtsls());

        assert_eq!(
            fake.runs(),
            vec![
                ["plugin", "install", "--scope", "user", "vtsls@lsps"]
                    .map(str::to_owned)
                    .to_vec(),
                list(),
            ]
        );
    }

    #[test]
    fn fails_to_set_when_the_listing_lacks_the_installed_plugin() {
        let fake = Fake {
            store: Some(r#"{"version": 2, "plugins": {}}"#.to_owned()),
            listing: "[]".to_owned(),
            ..Fake::default()
        };

        assert!(matches!(
            Plugin::new(&fake).set(&vtsls()),
            Err(Error::MissingAfterInstall { plugin }) if plugin == "vtsls@lsps"
        ));
    }

    #[test]
    fn fails_to_set_when_claude_fails() {
        let fake = Fake {
            store: Some(r#"{"version": 2, "plugins": {}}"#.to_owned()),
            failing: true,
            ..Fake::default()
        };

        assert!(matches!(
            Plugin::new(&fake).set(&vtsls()),
            Err(Error::Claude(claude::Error::Failed { printed, .. })) if printed == "claude failed"
        ));
    }
}
