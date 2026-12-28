//! Corrects price and package of a drink, or adds one that is missing from the catalog.

use dioxus::prelude::*;

use crate::app::use_app;
use crate::browser;
use crate::catalog::{Correction, Coverage, Item, OWN_SUBCATEGORY, format_price, parse_price};
use crate::categories::CATEGORIES;
use crate::route::NEW_DRINK;
use crate::views::coverage_text;

#[component]
pub fn Editor(id: String) -> Element {
    let app = use_app();
    let is_new = id == NEW_DRINK;
    let old = app.catalog.peek().item(&id).cloned();
    if !is_new && old.is_none() {
        return rsx! {};
    }
    let own = is_new || app.is_own(&id);
    let corrected = app.is_corrected(&id);
    let logged = app.log.read().iter().any(|e| e.drink_id == id);

    let start = old.clone();
    let mut name = use_signal(|| start.as_ref().map(|i| i.name.clone()).unwrap_or_default());
    let mut size = use_signal(|| start.as_ref().map(|i| i.size.clone()).unwrap_or_default());
    let mut category = use_signal(|| start.as_ref().map_or(CATEGORIES[2].name.to_string(), |i| i.category.clone()));
    let mut price = use_signal(|| start.as_ref().map(|i| format_price(i.price_cents)).unwrap_or_default());
    let mut coverage = use_signal(|| start.as_ref().map_or(Coverage::Extra, |i| i.coverage));
    let mut alcohol = use_signal(|| start.as_ref().is_none_or(|i| i.alcohol));
    let mut error = use_signal(|| None::<&str>);

    let save_id = id.clone();
    let save = move |then_log: bool| {
        let Some(price_cents) = parse_price(&price.read()) else {
            error.set(Some("Bitte einen Preis wie 4,10 eingeben."));
            return;
        };
        if !own {
            app.save_correction(Correction { id: save_id.clone(), price_cents, coverage: coverage() });
        } else if name.read().trim().is_empty() {
            error.set(Some("Bitte einen Namen eingeben."));
            return;
        } else {
            app.save_own(
                Item {
                    id: if is_new { format!("eigen-{}", browser::now_ms()) } else { save_id.clone() },
                    category: category(),
                    subcategory: OWN_SUBCATEGORY.into(),
                    name: name.read().trim().into(),
                    size: size.read().trim().into(),
                    details: String::new(),
                    alcohol: alcohol(),
                    price_cents,
                    price_status: "corrected".into(),
                    coverage: coverage(),
                    coverage_status: "corrected".into(),
                    note: "Auf dem Handy angelegt".into(),
                },
                then_log,
            );
        }
        browser::back(1);
    };
    let mut save_and_log = save.clone();
    let mut save_only = save;
    let title = old.as_ref().map_or("Neues Getränk".to_string(), Item::title);
    let note = old.as_ref().filter(|_| !own).map(|i| i.note.clone()).filter(|n| !n.is_empty());

    rsx! {
        section { class: "sheet", aria_label: "{title}",
            header { class: "top", h1 { "{title}" } }
            div { class: "body form",
                if own {
                    label { "Name"
                        input { id: "name", autocomplete: "off", value: "{name}", oninput: move |e| name.set(e.value()) }
                    }
                    label { "Größe (falls es mehrere gibt)"
                        input { id: "size", autocomplete: "off", placeholder: "0,3 l", value: "{size}", oninput: move |e| size.set(e.value()) }
                    }
                    label { "Kategorie"
                        select { id: "category", onchange: move |e| category.set(e.value()),
                            for c in &CATEGORIES {
                                option { key: "{c.name}", value: c.name, selected: c.name == *category.read(), "{c.label}" }
                            }
                        }
                    }
                }
                label { "Preis in Euro"
                    input { id: "price", inputmode: "decimal", autocomplete: "off", placeholder: "4,10", value: "{price}", oninput: move |e| price.set(e.value()) }
                }
                fieldset {
                    legend { "Im Getränkepaket" }
                    div { class: "choice",
                        for c in Coverage::ALL {
                            button {
                                key: "{c.label()}",
                                r#type: "button",
                                "aria-pressed": "{coverage() == c}",
                                onclick: move |_| coverage.set(c),
                                {coverage_text(c)}
                            }
                        }
                    }
                }
                if own {
                    p { class: "hint", "Getränke aus der Karte einer einzelnen Bar oder eines Restaurants sind in keinem Paket enthalten." }
                    label { class: "check",
                        input { id: "alcohol", r#type: "checkbox", checked: alcohol(), onchange: move |e| alcohol.set(e.checked()) }
                        "Mit Alkohol"
                    }
                }
                if let Some(note) = note {
                    p { class: "hint", "{note}" }
                }
                if let Some(error) = error() {
                    p { class: "error", role: "alert", "{error}" }
                }
                if is_new {
                    button { class: "share", onclick: move |_| save_and_log(true), "Anlegen und eintragen" }
                    button { class: "second", onclick: move |_| save_only(false), "Nur anlegen" }
                } else {
                    button { class: "share", onclick: move |_| save_only(false), "Speichern" }
                }
                if corrected {
                    button {
                        class: "second",
                        onclick: { let id = id.clone(); move |_| { app.reset_correction(id.clone()); browser::back(1); } },
                        "Auf Ausgangswert zurücksetzen"
                    }
                }
                if own && !is_new {
                    if logged {
                        p { class: "hint", "Löschen geht erst, wenn es nicht mehr im Protokoll steht." }
                    } else {
                        button {
                            class: "second",
                            onclick: { let id = id.clone(); move |_| { app.delete_own(id.clone()); browser::back(1); } },
                            "Getränk löschen"
                        }
                    }
                }
            }
            nav { class: "bar", button { onclick: move |_| browser::back(1), "Abbrechen" } }
        }
    }
}
