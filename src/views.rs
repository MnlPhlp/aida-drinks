use dioxus::prelude::*;

use crate::app::{Boot, Offline, use_app, use_app_provider};
use crate::browser;
use crate::catalog::{Coverage, Entry, Group, Item};
use crate::categories::{CATEGORIES, CHART, PLUS, SEARCH, STAR};
use crate::cost_page::CostPage;
use crate::editor::Editor;
use crate::route::{NEW_DRINK, Page};

/// Bigger categories get the level in between, smaller ones show all drinks at once.
const MAX_DIRECT: usize = 24;

#[component]
pub fn Root() -> Element {
    let app = use_app_provider();
    let route = app.route.read().clone();
    let boot = app.boot.read().clone();
    match boot {
        Boot::Loading => {
            return rsx! {
                Header { title: "Bordgetränke" }
                // Another window on an older version can block the storage upgrade.
                p { class: "empty late", "Lädt noch. Falls es dabei bleibt, schließe andere Fenster mit dieser App." }
            };
        }
        Boot::Failed(error) => {
            return rsx! {
                Header { title: "Bordgetränke" }
                p { class: "empty",
                    "Der Speicher des Browsers ist nicht verfügbar, deshalb kann nichts eingetragen werden. "
                    "Im privaten Modus ist das normal. ({error})"
                }
            };
        }
        Boot::Ready => {}
    }
    rsx! {
        match route.page {
            Page::Home => rsx! { Home {} },
            Page::Category(c) if c < CATEGORIES.len() => rsx! { CategoryPage { index: c } },
            Page::Section(c, s) if c < CATEGORIES.len() => rsx! { SectionPage { index: c, section: s } },
            Page::Search => rsx! { SearchPage {} },
            Page::Log => rsx! { LogPage {} },
            Page::Costs => rsx! { CostPage {} },
            _ => rsx! { Home {} },
        }
        if let Some(id) = route.editor {
            // No toast here, it would cover the save button.
            Editor { id }
        } else {
            ToastBar {}
        }
    }
}

#[component]
pub fn Icon(content: &'static str) -> Element {
    rsx! {
        svg {
            view_box: "0 0 48 48",
            fill: "currentColor",
            "aria-hidden": "true",
            dangerous_inner_html: content,
        }
    }
}

#[component]
pub fn Header(title: String, #[props(default)] category: Option<usize>) -> Element {
    let app = use_app();
    let look = category.map(|c| &CATEGORIES[c]);
    let class = if look.is_some_and(|c| c.light) { "top light" } else { "top" };
    let background = look.map(|c| c.color);
    let count = app.today_count();
    rsx! {
        header { class, background_color: background,
            h1 { "{title}" }
            if app.boot.read().clone() == Boot::Ready {
                button { class: "today", onclick: move |_| app.open(Page::Log), "Heute {count}" }
            }
        }
    }
}

#[component]
fn Home() -> Element {
    let app = use_app();
    let favorites = app.favorite_groups();
    rsx! {
        Header { title: "Was gibt’s?" }
        div { class: "body",
            h2 { "Favoriten" }
            if favorites.is_empty() {
                p { class: "empty", "Tippe bei einem Getränk auf den Stern, dann steht es hier." }
            }
            div { class: "favs",
                for group in favorites {
                    FavoriteTile { key: "{group.key()}", group: group.clone() }
                }
            }
            h2 { "Karte" }
            div { class: "tiles",
                for (index, category) in CATEGORIES.iter().enumerate() {
                    button {
                        key: "{index}",
                        class: if category.light { "tile light" } else { "tile" },
                        background_color: category.color,
                        onclick: move |_| app.open(Page::Category(index)),
                        Icon { content: category.icon }
                        b { "{category.label}" }
                    }
                }
                button { class: "tile tool", onclick: move |_| app.open(Page::Search),
                    Icon { content: SEARCH }
                    b { "Suche" }
                }
                button { class: "tile tool", onclick: move |_| app.open(Page::Costs),
                    Icon { content: CHART }
                    b { "Kosten" }
                }
                button { class: "tile plain", onclick: move |_| app.open_editor(NEW_DRINK),
                    Icon { content: PLUS }
                    b { "Fehlt was?" }
                }
            }
        }
    }
}

#[component]
fn Count(group: Group) -> Element {
    let count = use_app().today_count_of(&group);
    rsx! {
        if count > 0 {
            span { class: "count", "{count}×" }
        }
    }
}

#[component]
fn FavoriteTile(group: Group) -> Element {
    let app = use_app();
    let first = group.first().clone();
    if group.items.len() == 1 {
        let hint = if first.size.is_empty() { &first.subcategory } else { &first.size };
        return rsx! {
            div { class: "fav",
                button { onclick: { let item = first.clone(); move |_| app.log_drink(&item) },
                    "{first.name}"
                    Count { group: group.clone() }
                    small { "{hint}" }
                }
            }
        };
    }
    rsx! {
        div { class: "fav",
            p { "{first.name}" Count { group: group.clone() } }
            div {
                for item in group.items {
                    button { key: "{item.id}", onclick: { let item = item.clone(); move |_| app.log_drink(&item) }, "{item.size}" }
                }
            }
        }
    }
}

#[component]
fn DrinkRow(group: Group) -> Element {
    let app = use_app();
    let editing = *app.editing.read();
    let first = group.first().clone();
    let favorite = app.is_favorite(&group);
    let tap = move |item: &Item| {
        if editing { app.open_editor(&item.id) } else { app.log_drink(item) }
    };
    let star = rsx! {
        button {
            class: "star",
            "aria-pressed": "{favorite}",
            aria_label: "{first.name} als Favorit",
            onclick: { let group = group.clone(); move |_| app.toggle_favorite(&group) },
            Icon { content: STAR }
        }
    };
    if group.items.len() == 1 {
        return rsx! {
            div { class: "row",
                button { class: "log", onclick: { let item = first.clone(); move |_| tap(&item) },
                    span { class: "main",
                        span { class: "name",
                            "{first.name} "
                            i { "{first.size}" }
                            Count { group: group.clone() }
                        }
                        if !first.details.is_empty() {
                            span { class: "details", "{first.details}" }
                        }
                    }
                    span { class: "price",
                        "{first.price_label()}"
                        em { "{first.coverage.label()}" }
                    }
                }
                {star}
            }
        };
    }
    rsx! {
        div { class: "row multi",
            div { class: "main",
                span { class: "name", "{first.name}" Count { group: group.clone() } }
                if !first.details.is_empty() {
                    span { class: "details", "{first.details}" }
                }
            }
            {star}
            div { class: "sizes",
                for item in group.items {
                    button { key: "{item.id}", onclick: { let item = item.clone(); move |_| tap(&item) },
                        "{item.size}"
                        em { "{item.price_label()} · {item.coverage.label()}" }
                    }
                }
            }
        }
    }
}

#[component]
fn EditHint() -> Element {
    let app = use_app();
    rsx! {
        if *app.editing.read() {
            p { class: "hint edit", "Tippe auf ein Getränk, um Preis oder Paket zu ändern." }
        }
    }
}

/// Bottom bar within reach of the thumb.
#[component]
pub fn BackBar(#[props(default)] home: bool, #[props(default)] edit: bool) -> Element {
    let mut app = use_app();
    let editing = *app.editing.read();
    rsx! {
        nav { class: "bar",
            button { onclick: move |_| browser::back(1), "Zurück" }
            if home {
                button { onclick: move |_| browser::back(2), "Start" }
            }
            if edit {
                button {
                    class: if editing { "on" },
                    "aria-pressed": "{editing}",
                    onclick: move |_| app.editing.toggle(),
                    if editing { "Fertig" } else { "Preise ändern" }
                }
            }
        }
    }
}

#[component]
fn CategoryPage(index: usize) -> Element {
    let app = use_app();
    let category = &CATEGORIES[index];
    let sections = app.catalog.read().sections(category.name);
    let total: usize = sections.iter().map(|(_, groups)| groups.len()).sum();
    let direct = total <= MAX_DIRECT;
    rsx! {
        Header { title: category.label, category: index }
        EditHint {}
        div { class: "body",
            if direct {
                for (name, groups) in sections {
                    h2 { key: "{name}", "{name}" }
                    for group in groups {
                        DrinkRow { key: "{group.key()}", group: group.clone() }
                    }
                }
            } else {
                div { class: "subs",
                    for (section, (name, groups)) in sections.into_iter().enumerate() {
                        button {
                            key: "{name}",
                            class: if category.light { "light" },
                            background_color: category.color,
                            onclick: move |_| app.open(Page::Section(index, section)),
                            b { "{name}" }
                            if groups.len() == 1 { "1 Getränk" } else { "{groups.len()} Getränke" }
                        }
                    }
                }
            }
        }
        BackBar { edit: direct }
    }
}

#[component]
fn SectionPage(index: usize, section: usize) -> Element {
    let app = use_app();
    let sections = app.catalog.read().sections(CATEGORIES[index].name);
    let (name, groups) = sections.into_iter().nth(section).unwrap_or_default();
    rsx! {
        Header { title: name, category: index }
        EditHint {}
        div { class: "body",
            for group in groups {
                DrinkRow { key: "{group.key()}", group: group.clone() }
            }
        }
        BackBar { home: true, edit: true }
    }
}

#[component]
fn SearchPage() -> Element {
    let app = use_app();
    let mut query = use_signal(String::new);
    let searching = !query.read().trim().is_empty();
    let hits = if searching { app.catalog.read().search(&query.read()) } else { app.recent_groups(8) };
    rsx! {
        header { class: "top find",
            input {
                id: "q",
                r#type: "search",
                autocomplete: "off",
                placeholder: "Getränk oder Zutat",
                aria_label: "Getränk suchen",
                value: "{query}",
                oninput: move |e| query.set(e.value()),
                onmounted: move |e| async move { let _ = e.set_focus(true).await; },
            }
        }
        EditHint {}
        div { class: "body",
            if searching && hits.is_empty() {
                p { class: "empty", "Nichts gefunden. Versuch es mit einer Zutat wie „Gin“, oder leg das Getränk auf der Startseite unter „Fehlt was?“ an." }
            } else if !searching && !hits.is_empty() {
                h2 { "Zuletzt getrunken" }
            }
            for group in hits {
                DrinkRow { key: "{group.key()}", group: group.clone() }
            }
        }
        BackBar { edit: true }
    }
}

#[component]
fn LogPage() -> Element {
    let app = use_app();
    let mut log = app.log.read().clone();
    log.sort_by(|a, b| b.logged_at.cmp(&a.logged_at));
    let today = browser::now()[..10].to_string();
    let empty = log.is_empty();
    let mut days: Vec<(String, Vec<Entry>)> = Vec::new();
    for entry in log {
        match days.last_mut() {
            Some((day, entries)) if day == entry.day() => entries.push(entry),
            _ => days.push((entry.day().to_string(), vec![entry])),
        }
    }
    let offline = match *app.offline.read() {
        Offline::Ready => "Offline bereit: Die App startet auch ohne Internet.",
        Offline::Preparing => "Wird für offline geladen …",
        Offline::Unavailable => "Offline nicht verfügbar. Öffne die App einmal mit Internet.",
    };
    rsx! {
        Header { title: "Protokoll" }
        div { class: "body",
            if empty {
                p { class: "empty", "Noch nichts eingetragen." }
            }
            for (day, entries) in days {
                h2 { key: "{day}",
                    if day == today { "Heute" } else { {browser::day_label(&day)} }
                    small { "{entries.len()}" }
                }
                for entry in entries {
                    LogRow { key: "{entry.id}", entry: entry.clone() }
                }
            }
            button { class: "share", disabled: empty, onclick: move |_| app.share(), "Daten teilen" }
            p { class: "hint", "Teilt zwei CSV-Dateien: alle Einträge und die Getränkekarte mit deinen Korrekturen." }
            p { class: "hint", "{offline}" }
        }
        BackBar {}
    }
}

#[component]
fn LogRow(entry: Entry) -> Element {
    let app = use_app();
    let item = app.catalog.read().item(&entry.drink_id).cloned();
    let (name, size) = item.map_or((entry.drink_id.clone(), String::new()), |i| (i.name, i.size));
    let id = entry.id;
    rsx! {
        div { class: "entry",
            div { class: "main",
                span { class: "name", "{name} " i { "{size}" } }
                input {
                    r#type: "datetime-local",
                    aria_label: "Zeitpunkt für {name}",
                    value: "{&entry.logged_at[..16]}",
                    onchange: move |e| {
                        if let Some(time) = browser::from_input(&e.value()) {
                            app.move_entry(id, time);
                        }
                    },
                }
            }
            button { aria_label: "{name} löschen", onclick: move |_| app.delete_entry(id), "✕" }
        }
    }
}

#[component]
fn ToastBar() -> Element {
    let app = use_app();
    let toast = app.toast.read().clone();
    rsx! {
        div { role: "status",
            if let Some(toast) = toast {
                div { class: "toast",
                    span { "{toast.text}" }
                    if let Some(id) = toast.undo {
                        button { onclick: move |_| app.delete_entry(id), "Rückgängig" }
                    }
                }
            }
        }
    }
}

/// The three choices of the editor, in the words of the menu.
pub fn coverage_text(coverage: Coverage) -> &'static str {
    match coverage {
        Coverage::Extra => "Kein Paket",
        Coverage::AllIn => "Nur ALL IN",
        Coverage::Fun => "FUN + ALL IN",
    }
}
