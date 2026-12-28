//! Look of the menu tiles. The colours follow the drinks so a tile is found without reading.

pub struct Category {
    /// Value of the category column in data/drinks.csv.
    pub name: &'static str,
    pub label: &'static str,
    pub color: &'static str,
    /// The colour is light and needs dark text.
    pub light: bool,
    pub icon: &'static str,
}

pub const CATEGORIES: [Category; 9] = [
    Category { name: "Bier", label: "Bier", color: "#f2b31b", light: true, icon: BEER },
    Category { name: "Wein & Sekt", label: "Wein & Sekt", color: "#7a1230", light: false, icon: WINE },
    Category { name: "Cocktails", label: "Cocktails", color: "#cf3d2a", light: false, icon: COCKTAIL },
    Category {
        name: "Longdrinks & Sprizz",
        label: "Longdrinks & Sprizz",
        color: "#f58220",
        light: true,
        icon: LONGDRINK,
    },
    Category { name: "Spirituosen", label: "Schnaps & Shots", color: "#8a4b16", light: false, icon: SHOT },
    Category { name: "Mocktails & Shakes", label: "Mocktails & Shakes", color: "#c22c66", light: false, icon: SHAKE },
    Category {
        name: "Softdrinks & Wasser",
        label: "Softdrinks & Wasser",
        color: "#1470ad",
        light: false,
        icon: SOFTDRINK,
    },
    Category { name: "Kaffee & Tee", label: "Kaffee & Tee", color: "#63402b", light: false, icon: CUP },
    Category { name: "Starbucks", label: "Starbucks", color: "#0b6b47", light: false, icon: TO_GO },
];

// Contents of a 48x48 SVG.
const BEER: &str = r#"<path d="M9 12h22v28a3 3 0 0 1-3 3H12a3 3 0 0 1-3-3z" opacity=".55"/><path d="M8 14a6 6 0 0 1 5-9 7 7 0 0 1 12 0 6 6 0 0 1 6 9z"/><path d="M31 18h5a5 5 0 0 1 5 5v8a5 5 0 0 1-5 5h-5v-4h4a2 2 0 0 0 2-2v-6a2 2 0 0 0-2-2h-4z"/>"#;
const WINE: &str = r#"<path d="M14 4h20l1 11a11 11 0 0 1-22 0z" opacity=".45"/><path d="M13.5 13h21a11 11 0 0 1-21 5z"/><path d="M22.5 25h3v15h-3zM15 40h18v3H15z"/>"#;
const COCKTAIL: &str = r#"<path d="M5 9h38L24 28z" opacity=".45"/><path d="M11 15h26L24 28z"/><path d="M22.5 27h3v13h-3zM15 40h18v3H15z"/><circle cx="33" cy="8" r="5"/>"#;
const LONGDRINK: &str = r#"<path d="M13 9h22l-3 34H16z" opacity=".45"/><path d="M14 19h20l-2 24H16z" opacity=".7"/><path d="M26 2l3 1-6 32-3-1z"/><circle cx="35" cy="10" r="7"/>"#;
const SHOT: &str = r#"<path d="M12 12h24l-4 29H16z" opacity=".45"/><path d="M13.5 23h21L32 41H16z"/>"#;
const SHAKE: &str = r#"<path d="M12 14h24l-3 29H15z" opacity=".5"/><path d="M10 14a14 11 0 0 1 28 0z"/><path d="M27 1l3 1-3 12h-3z"/><circle cx="17" cy="6" r="4"/>"#;
const SOFTDRINK: &str = r#"<path d="M12 11h24l-3 32H15z" opacity=".45"/><path d="M13 18h22l-2 25H15z" opacity=".6"/><path d="M18 22l7-2 2 7-7 2zM24 31l6 1-1 6-6-1z"/><path d="M28 1l9 1v3l-7-1-3 13h-3z"/>"#;
const CUP: &str = r#"<path d="M7 17h28v13a11 11 0 0 1-11 11h-6A11 11 0 0 1 7 30z"/><path d="M35 20h3a6 6 0 0 1 0 12h-4v-4h4a2 2 0 0 0 0-4h-3z"/><path d="M15 4q5 4 0 9M24 4q5 4 0 9" fill="none" stroke="currentColor" stroke-width="3" opacity=".6"/>"#;
const TO_GO: &str = r#"<path d="M12 14h24l-3 29H15z" opacity=".55"/><path d="M10 9h28v5H10zM14 5h20v4H14z"/><path d="M13 21h22l-1 11H14z"/>"#;
pub const SEARCH: &str =
    r#"<path d="M20 5a15 15 0 1 0 9 27l10 10 4-4-10-10A15 15 0 0 0 20 5zm0 5a10 10 0 1 1 0 20 10 10 0 0 1 0-20z"/>"#;
pub const CHART: &str = r#"<path d="M6 6h5v31h31v5H6z"/><path d="M15 29l8-9 7 5 9-14 4 3-12 18-7-5-6 6z"/>"#;
pub const PLUS: &str = r#"<path d="M21 8h6v13h13v6H27v13h-6V27H8v-6h13z"/>"#;
pub const STAR: &str =
    r#"<path d="M24 5l5.8 12.2 13.2 1.7-9.7 9.2 2.5 13.200L24 34.8 12.2 41.300l2.5-13.200L5 18.900l13.2-1.700z"/>"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{DRINKS_CSV, parse_drinks};

    #[test]
    fn every_drink_has_a_tile() {
        for item in parse_drinks(DRINKS_CSV).unwrap() {
            assert!(CATEGORIES.iter().any(|c| c.name == item.category), "{}", item.category);
        }
    }
}
