//! One instance of the `Dscar.ClaudeCode/Plugin` resource, as dsc passes it
//! and as it's reported back.

use dscar_resource::Exist;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One instance of the resource, as dsc passes it and as it's reported back.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(title = "Plugin")]
pub struct Instance {
    /// The plugin, as name@marketplace.
    #[schemars(regex(pattern = r"^[^@\s]+@[^@\s]+$"))]
    pub(crate) plugin: String,
    /// Whether the plugin is kept installed. Reported false while it isn't.
    #[serde(rename = "_exist", default, skip_serializing_if = "Exist::is_true")]
    pub(crate) exist: Exist,
}

impl Instance {
    /// This instance as Claude holds it now.
    pub(crate) fn report(&self, installed: bool) -> Self {
        Self {
            plugin: self.plugin.clone(),
            exist: Exist(installed),
        }
    }
}
