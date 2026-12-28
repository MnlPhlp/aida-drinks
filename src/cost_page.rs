use dioxus::prelude::*;

use crate::app::use_app;
use crate::browser;
use crate::catalog::{format_price, parse_price};
use crate::costs::{Costs, DAY, Plan, STEPS, Series, axis_step, costs, time_step, timestamp};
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
    // Point in time whose totals are shown above the chart. The latest one until the chart is tapped.
    let mut picked = use_signal(|| STEPS);
    let index = picked();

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
                    p { "Bis {time_label(costs.times[index])}" }
                    for line in &costs.series {
                        p { key: "{line.plan.label()}", class: class(line.plan),
                            "{line.plan.label()}"
                            b { "{format_price(line.points[index])} €" }
                        }
                    }
                }
                Chart { costs: costs.clone(), index, onpick: move |i| picked.set(i) }
                p { class: "hint", "Tippe in die Grafik, um einen Zeitpunkt zu sehen. Die Paketlinien beginnen beim Paketpreis und steigen nur mit Getränken, die nicht enthalten sind." }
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

/// "Freitag, 1. Januar, 20:15 Uhr"
fn time_label(minute: i64) -> String {
    let time = timestamp(minute);
    format!("{}, {} Uhr", browser::day_label(&time[..10]), &time[11..])
}

const WIDTH: f64 = 360.0;
const HEIGHT: f64 = 270.0;
const LEFT: f64 = 46.0;
const RIGHT: f64 = 340.0;
const TOP: f64 = 26.0;
const BOTTOM: f64 = 242.0;

/// Running totals in euros. The lines start on the left with the first drink and end with the last.
#[component]
fn Chart(costs: Costs, index: usize, onpick: EventHandler<usize>) -> Element {
    let Costs { times, series, .. } = costs;
    let max = series.iter().map(Series::end).max().unwrap_or(0);
    let step = axis_step(max);
    let top_value = step * max.div_ceil(step).max(1);

    let width = (RIGHT - LEFT) / STEPS as f64;
    let x = |point: usize| LEFT + width * point as f64;
    let y = |cents: u32| BOTTOM - (BOTTOM - TOP) * f64::from(cents) / f64::from(top_value);
    let path = |line: &Series| {
        let points = line.points.iter().enumerate();
        points.fold(String::new(), |path, (i, total)| {
            path + &format!("{}{:.1} {:.1}", if i == 0 { 'M' } else { 'L' }, x(i), y(*total))
        })
    };
    // Height of a line at any place between two points.
    let height = |line: &Series, at: f64| {
        let position = (at - LEFT) / width;
        let point = (position.max(0.0) as usize).min(STEPS - 1);
        let from = y(line.points[point]);
        from + (y(line.points[point + 1]) - from) * (position - point as f64)
    };
    // Packages are named where they start, "Ohne Paket" where it ends, above or below their line. If another line
    // runs through both places the name is left out, the colour key above the chart still has it.
    let name = |line: &Series| {
        let text_width = line.plan.label().len() as f64 * 7.5;
        let (left, own) = match line.plan {
            Plan::NoPackage => (RIGHT - 8.0 - text_width, y(line.end())),
            _ => (LEFT + 6.0, y(line.points[0])),
        };
        let is_free = |baseline: &f64| {
            let (top, bottom) = (baseline - 14.0, baseline + 5.0);
            let samples = || (0..=10).map(|i| left + text_width * f64::from(i) / 10.0);
            bottom < BOTTOM && series.iter().all(|l| samples().map(|at| height(l, at)).all(|h| h < top || h > bottom))
        };
        [own - 9.0, own + 18.0].into_iter().find(is_free).map(|baseline| (left, baseline))
    };
    // Marks at round times. Midnight shows the date of the day that begins there.
    let (from, to) = (times[0], times[STEPS]);
    let every = time_step(to - from);
    let marks = (from.div_euclid(every)..=to.div_euclid(every)).map(|i| i * every).filter(|time| *time >= from);
    let marks = marks.map(|time| {
        let label = timestamp(time);
        let label = if time % DAY == 0 { short_date(&label) } else { label[11..].to_string() };
        (LEFT + (RIGHT - LEFT) * (time - from) as f64 / (to - from) as f64, label)
    });
    let marked_x = x(index);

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
            for (x, label) in marks {
                g { key: "t{x}",
                    line { class: "grid", x1: x, x2: x, y1: BOTTOM, y2: BOTTOM + 5.0 }
                    text { x, y: BOTTOM + 19.0, text_anchor: "middle", "{label}" }
                }
            }
            line { class: "cursor", x1: marked_x, x2: marked_x, y1: TOP, y2: BOTTOM }
            for line in series.iter().rev() {
                path { key: "p{line.plan.label()}", class: class(line.plan), d: path(line) }
            }
            for line in series.iter().rev() {
                circle { key: "c{line.plan.label()}", class: class(line.plan), cx: marked_x, cy: y(line.points[index]), r: 5 }
            }
            for line in &series {
                if let Some((x, y)) = name(line) {
                    text { key: "n{line.plan.label()}", class: "name", x, y, "{line.plan.label()}" }
                }
            }
            for i in 1..=STEPS {
                rect {
                    key: "h{i}",
                    class: "hit",
                    x: x(i) - width / 2.0,
                    y: 0,
                    width,
                    height: HEIGHT,
                    onclick: move |_| onpick.call(i),
                }
            }
        }
    }
}
