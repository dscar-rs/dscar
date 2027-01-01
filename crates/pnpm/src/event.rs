//! What the `Dscar.Pnpm/GlobalPackageList` resource reports while it runs, as
//! data, each worded as the line dsc shows.

use std::fmt;

/// One step of a run worth reporting.
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    /// pnpm is about to install `packages`, each as `name@version`, which
    /// can take minutes.
    Installing { packages: Vec<String> },
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::Installing { packages } => write!(f, "installing {}", packages.join(" ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Event;

    #[test]
    fn words_an_install_with_its_packages() {
        let event = Event::Installing {
            packages: vec![
                "@playwright/cli@0.2.0".to_owned(),
                "typescript@6.0.0".to_owned(),
            ],
        };

        assert_eq!(
            event.to_string(),
            "installing @playwright/cli@0.2.0 typescript@6.0.0"
        );
    }
}
