//! One instance of the `Dscar.ClaudeCode/Marketplace` resource, as dsc passes
//! it and as it's reported back.

use crate::marketplace::error::Error;
use crate::marketplace::{Desired, Held};
use dscar_resource::Exist;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One instance of the resource, as dsc passes it and as it's reported back.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(
    title = "Marketplace",
    extend(
        "if" = {"properties": {"_exist": {"const": false}}, "required": ["_exist"]},
        "else" = {"required": ["repo"]},
    )
)]
pub struct Instance {
    /// The name the marketplace's own manifest gives it, which Claude lists
    /// it under.
    #[schemars(length(min = 1))]
    pub(crate) name: String,
    /// The GitHub repository it is added from, as owner/repo, required
    /// unless _exist is false. Reported as Claude holds it now, and current
    /// when it differs from the one Claude holds only in case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^[^/\s]+/[^/\s]+$"))]
    pub(crate) repo: Option<String>,
    /// Whether the marketplace is kept added. Reported false while it isn't.
    #[serde(rename = "_exist", default, skip_serializing_if = "Exist::is_true")]
    pub(crate) exist: Exist,
}

impl Instance {
    /// What the instance asks for.
    ///
    /// # Errors
    ///
    /// When it keeps the marketplace added without naming its repo.
    pub(crate) fn desired(&self) -> Result<Desired, Error> {
        match (&self.repo, self.exist.0) {
            (Some(repo), true) => Ok(Desired::Present { repo: repo.clone() }),
            (None, true) => Err(Error::NoRepo),
            (_, false) => Ok(Desired::Absent),
        }
    }

    /// This instance as Claude holds it now.
    pub(crate) fn report(&self, held: Option<Held>) -> Self {
        Self {
            name: self.name.clone(),
            exist: Exist(held.is_some()),
            repo: held.and_then(|held| held.repo),
        }
    }
}
