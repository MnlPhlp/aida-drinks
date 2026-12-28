use dioxus::prelude::*;

use crate::app::use_app;
use crate::browser;
use crate::catalog::{format_price, parse_price};
use crate::costs::{Costs, Plan, Series, axis_step, costs};
use crate::views::{BackBar, Header};

/// CSS class that gives a plan its colour.
fn class(plan: Plan) -> &'static str {
    match plan {
        Plan::NoPackage => "without",
        Plan::AllIn => "all-in",
        Plan::Fun => "fun",
    }
}

#[component]
pub fn CostPage() -> Element {
    let app = use_app();
    let prices = *app.prices.read();
    let costs = costs(&app.log.read(), &app.catalog.read(), &prices);
    // Day whose totals are shown above the chart. The latest one until a day is tapped.
    let mut picked = use_signal(|| None::<usize>);
    let index = picked().unwrap_or(usize::MAX).min(costs.days.len().saturating_sub(1));

    rsx! {
        Header { title: "Kosten" }
        div { class: "body",
            div { class: "form",
                fieldset {
                    legend { "Paketpreis für die ganze Reise in Euro" }
                    div { class: "prices",
                        for plan in Plan::PACKAGES {
                            PriceInput { key: "{plan.label()}", plan, price: prices.get(plan) }
                        }
                    }
                }
            }
            if costs.days.is_empty() {
                p { class: "empty", "Sobald du ein Getränk einträgst, siehst du hier Tag für Tag, was es ohne Paket kostet." }
            } else {
                Verdict { series: costs.series.clone() }
                div { class: "readout",
                    p { "Bis {browser::day_label(&costs.days[index])}" }
                    for line in &costs.series {
                        p { key: "{line.plan.label()}", class: class(line.plan),
                            "{line.plan.label()}"
                            b { "{format_price(line.totals[index])} €" }
                        }
                    }
                }
                Chart { costs: costs.clone(), index, onpick: move |i| picked.set(Some(i)) }
                p { class: "hint", "Tippe in die Grafik, um einen Tag zu sehen. Die Paketlinien beginnen beim Paketpreis und steigen nur mit Getränken, die nicht enthalten sind." }
                h2 { "Tag für Tag" }
                table {
                    thead { tr {
                        th { "Bis" }
                        for line in &costs.series {
                            th { key: "{line.plan.label()}", "{line.plan.label()}" }
                        }
                    } }
                    tbody {
                        for (i, day) in costs.days.iter().enumerate().rev() {
                            tr { key: "{day}",
                                td { "{short_date(day)}" }
                                for line in &costs.series {
                                    td { key: "{line.plan.label()}", "{format_price(line.totals[i])}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        BackBar {}
    }
}

#[component]
fn PriceInput(plan: Plan, price: Option<u32>) -> Element {
    let app = use_app();
    let mut invalid = use_signal(|| false);
    rsx! {
        label { class: class(plan),
            span { "{plan.label()}" }
            input {
                id: "price-{class(plan)}",
                inputmode: "decimal",
                autocomplete: "off",
                enterkeyhint: "done",
                placeholder: "aus myAIDA",
                initial_value: price.map(format_price).unwrap_or_default(),
                onchange: move |e| {
                    let text = e.value();
                    let cents = parse_price(&text);
                    let ok = cents.is_some() || text.trim().is_empty();
                    invalid.set(!ok);
                    if ok {
                        app.set_package_price(plan, cents);
                    }
                },
            }
            if invalid() {
                span { class: "error", role: "alert", "Bitte wie 305 oder 305,50 eingeben." }
            }
        }
    }
}

/// Names the cheapest plan so far. Needs at least one package price to compare with.
#[component]
fn Verdict(series: Vec<Series>) -> Element {
    let mut order: Vec<&Series> = series.iter().collect();
    order.sort_by_key(|s| s.end());
    let [first, second, ..] = order[..] else { return rsx! {} };
    let difference = second.end() - first.end();
    let with = |plan: Plan| match plan {
        Plan::NoPackage => "ohne Paket".to_string(),
        _ => format!("mit {}", plan.label()),
    };
    let start = match first.plan {
        Plan::NoPackage => first.plan.label().to_string(),
        _ => format!("Mit {}", first.plan.label()),
    };
    rsx! {
        p { class: "verdict",
            if difference == 0 {
                "{start} und {with(second.plan)} kostet es bisher gleich viel."
            } else {
                "{start} ist es bisher am günstigsten: {format_price(difference)} € weniger als {with(second.plan)}."
            }
        }
    }
}

/// "2027-01-02" to "2.1."
fn short_date(date: &str) -> String {
    format!("{}.{}.", date[8..10].trim_start_matches('0'), date[5..7].trim_start_matches('0'))
}

const WIDTH: f64 = 360.0;
const HEIGHT: f64 = 270.0;
const LEFT: f64 = 46.0;
const RIGHT: f64 = 346.0;
const TOP: f64 = 26.0;
const BOTTOM: f64 = 242.0;

/// Running totals in euros. The lines start on the left before the first drink, each day ends one step further.
#[component]
fn Chart(costs: Costs, index: usize, onpick: EventHandler<usize>) -> Element {
    let Costs { days, series } = costs;
    let max = series.iter().map(Series::end).max().unwrap_or(0);
    let step = axis_step(max);
    let top_value = step * max.div_ceil(step).max(1);

    let width = (RIGHT - LEFT) / days.len() as f64;
    let x = |day: usize| LEFT + width * day as f64;
    let y = |cents: u32| BOTTOM - (BOTTOM - TOP) * f64::from(cents) / f64::from(top_value);
    let path = |line: &Series| {
        let points = line.totals.iter().enumerate();
        points.fold(format!("M{LEFT:.1} {:.1}", y(line.start)), |path, (i, total)| {
            path + &format!("L{:.1} {:.1}", x(i + 1), y(*total))
        })
    };
    // Height of a line at any point between two days.
    let height = |line: &Series, at: f64| {
        let position = (at - LEFT) / width;
        let day = (position.max(0.0) as usize).min(days.len() - 1);
        let from = if day == 0 { line.start } else { line.totals[day - 1] };
        y(from) + (y(line.totals[day]) - y(from)) * (position - day as f64)
    };
    // Packages are named where they start, "Ohne Paket" where it ends, above or below their line. If another line
    // runs through both places the name is left out, the colour key above the chart still has it.
    let name = |line: &Series| {
        let text_width = line.plan.label().len() as f64 * 7.5;
        let (left, own) = match line.plan {
            Plan::NoPackage => (RIGHT - 8.0 - text_width, y(line.end())),
            _ => (LEFT + 6.0, y(line.start)),
        };
        let is_free = |baseline: &f64| {
            let (top, bottom) = (baseline - 14.0, baseline + 5.0);
            let samples = || (0..=10).map(|i| left + text_width * f64::from(i) / 10.0);
            bottom < BOTTOM && series.iter().all(|l| samples().map(|at| height(l, at)).all(|h| h < top || h > bottom))
        };
        [own - 9.0, own + 18.0].into_iter().find(is_free).map(|baseline| (left, baseline))
    };
    // Dates sit under the end of their day, at most six of them, always including the last.
    let every = days.len().div_ceil(6);
    let marked_x = x(index + 1);

    rsx! {
        svg {
            class: "chart",
            view_box: "0 0 {WIDTH} {HEIGHT}",
            role: "img",
            "aria-label": "Verlauf der Kosten, alle Werte stehen in der Tabelle darunter",
            for value in (0..=top_value).step_by(step as usize) {
                line { key: "g{value}", class: "grid", x1: LEFT, x2: RIGHT, y1: y(value), y2: y(value) }
                text { x: LEFT - 8.0, y: y(value) + 4.5, text_anchor: "end", "{value / 100} €" }
            }
            for (i, day) in days.iter().enumerate().filter(|(i, _)| (days.len() - 1 - i).is_multiple_of(every)) {
                text { key: "d{i}", x: x(i + 1), y: BOTTOM + 19.0, text_anchor: if i + 1 == days.len() { "end" } else { "middle" }, "{short_date(day)}" }
            }
            line { class: "cursor", x1: marked_x, x2: marked_x, y1: TOP, y2: BOTTOM }
            for line in series.iter().rev() {
                path { key: "p{line.plan.label()}", class: class(line.plan), d: path(line) }
            }
            for line in series.iter().rev() {
                circle { key: "c{line.plan.label()}", class: class(line.plan), cx: marked_x, cy: y(line.totals[index]), r: 5 }
            }
            for line in &series {
                if let Some((x, y)) = name(line) {
                    text { key: "n{line.plan.label()}", class: "name", x, y, "{line.plan.label()}" }
                }
            }
            for i in 0..days.len() {
                rect {
                    key: "h{i}",
                    class: "hit",
                    x: x(i + 1) - if i == 0 { width } else { width / 2.0 },
                    y: 0,
                    width: if i == 0 { width * 1.5 } else { width },
                    height: HEIGHT,
                    onclick: move |_| onpick.call(i),
                }
            }
        }
    }
}
