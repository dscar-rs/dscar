//! What the `Dscar.Mise/GlobalTools` resource reports while it runs, as data,
//! each worded as the line dsc shows.

use std::fmt;

/// One step of a run worth reporting.
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    /// mise is about to install `tools`, each as `tool@version`, which can
    /// take minutes.
    Installing { tools: Vec<String> },
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::Installing { tools } => write!(f, "installing {}", tools.join(" ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Event;

    #[test]
    fn words_an_install_with_its_tools() {
        let event = Event::Installing {
            tools: vec!["jq@1.8.2".to_owned(), "ripgrep@16.0.0".to_owned()],
        };

        assert_eq!(event.to_string(), "installing jq@1.8.2 ripgrep@16.0.0");
    }
}
