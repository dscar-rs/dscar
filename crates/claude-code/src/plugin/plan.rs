//! The `Dscar.ClaudeCode/Plugin` resource's decisions that its parent module
//! doesn't already hold.

use crate::plugin::error::Error;

/// Whether `set` left `plugin` installed when it should `exist`, or
/// uninstalled when it shouldn't, from whether Claude lists it `installed`
/// after.
///
/// # Errors
///
/// When it didn't.
pub(crate) fn verify(plugin: &str, exist: bool, installed: bool) -> Result<(), Error> {
    if installed == exist {
        return Ok(());
    }
    let plugin = plugin.to_owned();
    Err(if exist {
        Error::MissingAfterInstall { plugin }
    } else {
        Error::LeftAfterUninstall { plugin }
    })
}

#[cfg(test)]
mod tests {
    use super::verify;
    use crate::plugin::error::Error;

    #[test]
    fn accepts_a_plugin_listed_after_installing_it() {
        assert!(verify("vtsls@lsps", true, true).is_ok());
    }

    #[test]
    fn names_a_plugin_missing_after_installing_it() {
        assert!(matches!(
            verify("vtsls@lsps", true, false),
            Err(Error::MissingAfterInstall { plugin }) if plugin == "vtsls@lsps"
        ));
    }

    #[test]
    fn names_a_plugin_still_listed_after_uninstalling_it() {
        assert!(matches!(
            verify("vtsls@lsps", false, true),
            Err(Error::LeftAfterUninstall { plugin }) if plugin == "vtsls@lsps"
        ));
    }

    #[test]
    fn accepts_an_uninstalled_plugin_no_longer_listed() {
        assert!(verify("vtsls@lsps", false, false).is_ok());
    }
}
