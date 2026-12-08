//! Hash routes: `#/`, `#/s/<id>`, `#/s/<id>/labs`, `#/s/<id>/puzzles`,
//! `#/s/<id>/practice`. Hash routing survives reloads on any static server
//! and inside the desktop shell's custom protocol.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Lesson,
    Labs,
    Puzzles,
    Practice,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Lesson, Tab::Labs, Tab::Puzzles, Tab::Practice];

    pub fn suffix(self) -> &'static str {
        match self {
            Tab::Lesson => "",
            Tab::Labs => "/labs",
            Tab::Puzzles => "/puzzles",
            Tab::Practice => "/practice",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Tab::Lesson => "Lesson",
            Tab::Labs => "Labs",
            Tab::Puzzles => "Puzzles",
            Tab::Practice => "Practice",
        }
    }
    pub fn testid(self) -> &'static str {
        match self {
            Tab::Lesson => "tab-lesson",
            Tab::Labs => "tab-labs",
            Tab::Puzzles => "tab-puzzles",
            Tab::Practice => "tab-practice",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Home,
    Section(String, Tab),
    NotFound(String),
}

impl Route {
    pub fn parse(hash: &str) -> Route {
        let path = hash.trim_start_matches('#').trim_matches('/');
        if path.is_empty() {
            return Route::Home;
        }
        let parts: Vec<&str> = path.split('/').collect();
        match parts.as_slice() {
            ["s", id] => Route::Section(id.to_string(), Tab::Lesson),
            ["s", id, "labs"] => Route::Section(id.to_string(), Tab::Labs),
            ["s", id, "puzzles"] => Route::Section(id.to_string(), Tab::Puzzles),
            ["s", id, "practice"] => Route::Section(id.to_string(), Tab::Practice),
            _ => Route::NotFound(hash.to_string()),
        }
    }
}

pub fn href(section: &str, tab: Tab) -> String {
    format!("#/s/{section}{}", tab.suffix())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_routes() {
        assert_eq!(Route::parse(""), Route::Home);
        assert_eq!(Route::parse("#/"), Route::Home);
        assert_eq!(
            Route::parse("#/s/1.3"),
            Route::Section("1.3".into(), Tab::Lesson)
        );
        assert_eq!(
            Route::parse("#/s/1.3/labs"),
            Route::Section("1.3".into(), Tab::Labs)
        );
        assert_eq!(
            Route::parse("#/s/1.3/practice/"),
            Route::Section("1.3".into(), Tab::Practice)
        );
        assert!(matches!(Route::parse("#/nope"), Route::NotFound(_)));
        for t in Tab::ALL {
            assert_eq!(
                Route::parse(&href("2.1", t)),
                Route::Section("2.1".into(), t)
            );
        }
    }
}
