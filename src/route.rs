//! Pages live in the URL hash, so the phone's back button works and a reload stays where it was.

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Page {
    #[default]
    Home,
    /// Index into `CATEGORIES`.
    Category(usize),
    /// Category and index of its section.
    Section(usize, usize),
    Search,
    Log,
    Costs,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Route {
    pub page: Page,
    /// Item id open in the editor on top of the page, or `NEW_DRINK`.
    pub editor: Option<String>,
}

pub const NEW_DRINK: &str = "neu";

impl Route {
    pub fn parse(hash: &str) -> Self {
        let hash = hash.trim_start_matches('#');
        let (page, editor) = match hash.split_once('!') {
            Some((page, id)) if !id.is_empty() => (page, Some(id.to_string())),
            Some((page, _)) => (page, None),
            None => (hash, None),
        };
        let parts: Vec<&str> = page.split('-').collect();
        let page = match parts[..] {
            ["suche"] => Page::Search,
            ["protokoll"] => Page::Log,
            ["kosten"] => Page::Costs,
            ["k", c] => c.parse().map(Page::Category).unwrap_or_default(),
            ["k", c, s] => match (c.parse(), s.parse()) {
                (Ok(c), Ok(s)) => Page::Section(c, s),
                _ => Page::Home,
            },
            _ => Page::Home,
        };
        Self { page, editor }
    }

    pub fn hash(&self) -> String {
        let page = match self.page {
            Page::Home => String::new(),
            Page::Category(c) => format!("k-{c}"),
            Page::Section(c, s) => format!("k-{c}-{s}"),
            Page::Search => "suche".into(),
            Page::Log => "protokoll".into(),
            Page::Costs => "kosten".into(),
        };
        match &self.editor {
            Some(id) => format!("{page}!{id}"),
            None => page,
        }
    }
}

impl From<Page> for Route {
    fn from(page: Page) -> Self {
        Self { page, editor: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_round_trip() {
        for page in [Page::Home, Page::Category(3), Page::Section(4, 12), Page::Search, Page::Log, Page::Costs] {
            for editor in [None, Some("coca-cola-02-l".to_string())] {
                let route = Route { page: page.clone(), editor };
                assert_eq!(Route::parse(&format!("#{}", route.hash())), route);
            }
        }
        assert_eq!(Route::parse("#k-x"), Route::default());
        assert_eq!(Route::parse("#whatever"), Route::default());
    }
}
