//! Colour theme: System (currently light: the OS preference is not followed yet), Light or Dark.
//!
//! The choice is stored in localStorage under `dm-theme` and applied as a
//! `data-theme="light|dark"` attribute on `<html>` (no attribute for System,
//! so the `prefers-color-scheme` media query in `style.css` decides). Storage
//! may be missing or not persist (private mode, desktop shell): everything
//! then degrades to "System" without an error.

/// The localStorage key.
pub const STORAGE_KEY: &str = "dm-theme";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    /// The cycle used by the toggle: System -> Light -> Dark -> System.
    pub fn next(self) -> Theme {
        match self {
            Theme::System => Theme::Light,
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::System,
        }
    }

    /// Parses a stored value; anything unknown is `System`.
    pub fn parse(s: &str) -> Theme {
        match s {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => Theme::System,
        }
    }

    /// The stored form (`parse(as_str(t)) == t`).
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    /// Text shown on the toggle.
    pub fn label(self) -> &'static str {
        match self {
            Theme::System => "System",
            Theme::Light => "Light",
            Theme::Dark => "Dark",
        }
    }

    /// The `data-theme` attribute value (`None` for System: no attribute).
    pub fn attr(self) -> Option<&'static str> {
        match self {
            Theme::System => None,
            Theme::Light => Some("light"),
            Theme::Dark => Some("dark"),
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// The stored theme (`System` when nothing is stored or storage is missing).
pub fn load() -> Theme {
    storage()
        .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
        .map(|v| Theme::parse(&v))
        .unwrap_or_default()
}

/// Remembers the choice (silently does nothing without storage).
pub fn save(theme: Theme) {
    if let Some(s) = storage() {
        let _ = s.set_item(STORAGE_KEY, theme.as_str());
    }
}

/// Sets or removes `data-theme` on `<html>`.
pub fn apply(theme: Theme) {
    let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    else {
        return;
    };
    match theme.attr() {
        Some(v) => {
            let _ = root.set_attribute("data-theme", v);
        }
        None => {
            let _ = root.remove_attribute("data-theme");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_cycles_through_all_three() {
        assert_eq!(Theme::System.next(), Theme::Light);
        assert_eq!(Theme::Light.next(), Theme::Dark);
        assert_eq!(Theme::Dark.next(), Theme::System);
        for t in [Theme::System, Theme::Light, Theme::Dark] {
            assert_eq!(t.next().next().next(), t);
            assert_ne!(t.next(), t);
        }
    }

    #[test]
    fn parse_round_trips_and_unknown_is_system() {
        for t in [Theme::System, Theme::Light, Theme::Dark] {
            assert_eq!(Theme::parse(t.as_str()), t);
        }
        for junk in [
            "",
            " ",
            "Light",
            "DARK",
            "blue",
            "light ",
            "null",
            "undefined",
            "💡",
        ] {
            assert_eq!(Theme::parse(junk), Theme::System, "{junk:?}");
        }
        assert_eq!(Theme::default(), Theme::System);
    }

    #[test]
    fn attribute_only_for_light_and_dark() {
        assert_eq!(Theme::System.attr(), None);
        assert_eq!(Theme::Light.attr(), Some("light"));
        assert_eq!(Theme::Dark.attr(), Some("dark"));
        // The attribute value is exactly the stored form.
        for t in [Theme::Light, Theme::Dark] {
            assert_eq!(t.attr(), Some(t.as_str()));
        }
    }

    #[test]
    fn labels_are_distinct_words() {
        let labels = [Theme::System, Theme::Light, Theme::Dark].map(Theme::label);
        assert_eq!(labels, ["System", "Light", "Dark"]);
    }
}
