//! What the logged drinks cost so far: paid one by one, with ALL IN, and with FUN.

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, Coverage, Entry};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plan {
    NoPackage,
    AllIn,
    Fun,
}

impl Plan {
    pub const PACKAGES: [Self; 2] = [Self::AllIn, Self::Fun];

    pub fn label(self) -> &'static str {
        match self {
            Self::NoPackage => "Ohne Paket",
            Self::AllIn => "ALL IN",
            Self::Fun => "FUN",
        }
    }

    fn covers(self, drink: Coverage) -> bool {
        match self {
            Self::NoPackage => false,
            Self::AllIn => drink != Coverage::Extra,
            Self::Fun => drink == Coverage::Fun,
        }
    }
}

/// Package prices for the whole trip, as far as they were entered.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Prices {
    all_in_cents: Option<u32>,
    fun_cents: Option<u32>,
}

impl Prices {
    pub fn get(&self, plan: Plan) -> Option<u32> {
        match plan {
            Plan::NoPackage => Some(0),
            Plan::AllIn => self.all_in_cents,
            Plan::Fun => self.fun_cents,
        }
    }

    pub fn set(&mut self, plan: Plan, cents: Option<u32>) {
        match plan {
            Plan::NoPackage => {}
            Plan::AllIn => self.all_in_cents = cents,
            Plan::Fun => self.fun_cents = cents,
        }
    }
}

/// One line of the chart: the price of the plan, then rising with every drink it does not cover.
#[derive(Clone, PartialEq, Debug)]
pub struct Series {
    pub plan: Plan,
    /// Running total at each of `Costs::times`. The first one is the bare price of the plan.
    pub points: Vec<u32>,
    /// Running total at the end of each day in `Costs::days`.
    pub totals: Vec<u32>,
}

impl Series {
    pub fn end(&self) -> u32 {
        self.points.last().copied().unwrap_or(0)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Costs {
    /// Evenly spaced from the first logged drink to the last, in minutes as counted by `minute`.
    /// Empty without a drink, otherwise always `STEPS` + 1 long.
    pub times: Vec<i64>,
    /// Every day from the first logged drink to the last, days without a drink included.
    pub days: Vec<String>,
    /// Without a package first, then each package that has a price.
    pub series: Vec<Series>,
}

/// Resolution of the chart: a few minutes per step for one evening, a few hours for a whole cruise.
pub const STEPS: usize = 100;

/// Shortest time the chart covers, so that a single drink has a line too.
const MIN_SPAN: i64 = 60;

/// Keeps one mistyped year from producing an endless table.
const MAX_DAYS: usize = 200;

pub const DAY: i64 = 24 * 60;

pub fn costs(log: &[Entry], catalog: &Catalog, prices: &Prices) -> Costs {
    let mut log: Vec<(i64, &Entry)> = log.iter().map(|e| (minute(&e.logged_at), e)).collect();
    log.sort_by_key(|(time, _)| *time);
    let mut times = Vec::new();
    let mut days = Vec::new();
    if let (Some((first, _)), Some((last, _))) = (log.first(), log.last()) {
        let span = (last - first).max(MIN_SPAN);
        times.extend((0..=STEPS as i64).map(|i| last - span + span * i / STEPS as i64));
        days.extend((first.div_euclid(DAY)..=last.div_euclid(DAY)).take(MAX_DAYS));
    }

    let series = [Plan::NoPackage, Plan::AllIn, Plan::Fun].into_iter().filter_map(|plan| {
        let start = prices.get(plan)?;
        let paid: Vec<(i64, u32)> = log
            .iter()
            .filter_map(|(time, e)| Some((*time, catalog.item(&e.drink_id)?)))
            .filter(|(_, item)| !plan.covers(item.coverage))
            .map(|(time, item)| (time, item.price_cents))
            .collect();
        let total =
            |until: i64| start + paid.iter().take_while(|(t, _)| *t <= until).map(|(_, cents)| cents).sum::<u32>();
        Some(Series {
            plan,
            points: std::iter::once(start).chain(times.iter().skip(1).map(|t| total(*t))).collect(),
            totals: days.iter().map(|day| total((day + 1) * DAY - 1)).collect(),
        })
    });
    Costs { series: series.collect(), days: days.iter().map(|day| timestamp(day * DAY)[..10].into()).collect(), times }
}

/// Minutes from 1970 to a timestamp like "2027-01-01T20:15", by the clock on the wall. The offset is ignored, so
/// that every drink stays on the day and time the log shows, also after the ship changed the time zone.
fn minute(timestamp: &str) -> i64 {
    let part = |range: std::ops::Range<usize>| i64::from(timestamp[range].parse::<u32>().unwrap_or(1));
    let (year, month, day) = (part(0..4), part(5..7), part(8..10));
    // Years start in March here, that puts the leap day last.
    let year = if month <= 2 { year - 1 } else { year };
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) + day_of_year - 719_468;
    days * DAY + part(11..13) * 60 + part(14..16)
}

/// The reverse of `minute`.
pub fn timestamp(minute: i64) -> String {
    let days = minute.div_euclid(DAY) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let year = era * 400 + year_of_era + i64::from(month <= 2);
    let time = minute.rem_euclid(DAY);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}", time / 60, time % 60)
}

/// Minutes between two marks on the time axis, at most seven marks fit into `span`.
pub fn time_step(span: i64) -> i64 {
    let steps = [15, 30, 60, 120, 180, 360, 720];
    steps.into_iter().find(|step| span <= step * 6).unwrap_or_else(|| (span - 1).div_euclid(DAY * 6) * DAY + DAY)
}

/// Round axis step in cents that fits `max` into at most four steps.
pub fn axis_step(max: u32) -> u32 {
    let mut unit = 100;
    loop {
        for factor in [1, 2, 5] {
            if unit * factor * 4 >= max {
                return unit * factor;
            }
        }
        unit *= 10;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{DRINKS_CSV, parse_drinks};

    fn entry(drink: &str, day: &str) -> Entry {
        entry_at(drink, &format!("{day}T20:00"))
    }

    fn entry_at(drink: &str, time: &str) -> Entry {
        Entry { id: 0.0, drink_id: drink.into(), logged_at: format!("{time}:00+01:00") }
    }

    fn calculate(log: &[Entry], prices: &Prices) -> Costs {
        costs(log, &Catalog::new(parse_drinks(DRINKS_CSV).unwrap(), &[], &[]), prices)
    }

    #[test]
    fn package_lines_rise_only_for_drinks_they_do_not_cover() {
        // Out of order on purpose: cappuccino 4,10 is in FUN, mojito 9,20 in ALL IN, starbucks 4,70 in none.
        let log = [
            entry("starbucks-cappuccino-tall", "2027-01-02"),
            entry("cappuccino", "2026-12-31"),
            entry("mojito", "2026-12-31"),
        ];
        let mut prices = Prices::default();
        prices.set(Plan::AllIn, Some(30000));
        prices.set(Plan::Fun, Some(14000));
        let result = calculate(&log, &prices);
        assert_eq!(result.days, ["2026-12-31", "2027-01-01", "2027-01-02"]);
        let lines: Vec<_> = result.series.iter().map(|s| (s.plan, s.points[0], s.totals.clone())).collect();
        assert_eq!(
            lines,
            [
                (Plan::NoPackage, 0, vec![1330, 1330, 1800]),
                (Plan::AllIn, 30000, vec![30000, 30000, 30470]),
                (Plan::Fun, 14000, vec![14920, 14920, 15390]),
            ]
        );
    }

    #[test]
    fn packages_without_a_price_have_no_line() {
        let mut prices = Prices::default();
        prices.set(Plan::Fun, Some(14000));
        let plans: Vec<_> = calculate(&[], &prices).series.iter().map(|s| s.plan).collect();
        assert_eq!(plans, [Plan::NoPackage, Plan::Fun]);
        assert!(calculate(&[], &prices).days.is_empty());
        assert!(calculate(&[], &prices).times.is_empty());
    }

    #[test]
    fn points_follow_the_time_of_day() {
        let log = [
            entry_at("mojito", "2026-12-31T23:20"),
            entry_at("cappuccino", "2026-12-31T21:40"),
            entry_at("cappuccino", "2026-12-31T22:30"),
        ];
        let result = calculate(&log, &Prices::default());
        // 100 minutes, so one per step.
        assert_eq!(result.times.len(), STEPS + 1);
        assert_eq!(timestamp(result.times[50]), "2026-12-31T22:30");
        let points = &result.series[0].points;
        assert_eq!([0, 1, 49, 50, 99, 100].map(|i| points[i]), [0, 410, 410, 820, 820, 1740]);
    }

    #[test]
    fn a_long_log_has_as_many_points() {
        let log = [entry("mojito", "2026-12-31"), entry("mojito", "2027-01-14")];
        let result = calculate(&log, &Prices::default());
        assert_eq!(result.times.len(), STEPS + 1);
        assert_eq!(timestamp(result.times[STEPS]), "2027-01-14T20:00");
        assert_eq!(result.series[0].end(), 1840);
    }

    #[test]
    fn a_single_drink_ends_an_hour() {
        let result = calculate(&[entry("mojito", "2027-01-01")], &Prices::default());
        assert_eq!([0, STEPS].map(|i| timestamp(result.times[i])), ["2027-01-01T19:00", "2027-01-01T20:00"]);
        assert_eq!([0, STEPS - 1, STEPS].map(|i| result.series[0].points[i]), [0, 0, 920]);
    }

    #[test]
    fn a_mistyped_year_does_not_hang() {
        let log = [entry("mojito", "0002-01-01"), entry("mojito", "2027-01-01")];
        assert_eq!(calculate(&log, &Prices::default()).days.len(), MAX_DAYS);
    }

    #[test]
    fn calendar() {
        assert_eq!(minute("1970-01-01T00:00"), 0);
        let next_day = |date: &str| timestamp(minute(&format!("{date}T20:15")) + DAY);
        assert_eq!(next_day("2027-02-28"), "2027-03-01T20:15");
        assert_eq!(next_day("2028-02-28"), "2028-02-29T20:15");
        assert_eq!(next_day("2026-12-31"), "2027-01-01T20:15");
        assert_eq!(next_day("2027-04-30"), "2027-05-01T20:15");
    }

    #[test]
    fn time_steps_are_round() {
        assert_eq!(
            [60, 300, 1440, 6 * DAY, 6 * DAY + 1, 14 * DAY].map(time_step),
            [15, 60, 360, DAY, 2 * DAY, 3 * DAY]
        );
    }

    #[test]
    fn axis_steps_are_round() {
        assert_eq!([0, 390, 2000, 30500, 80001].map(axis_step), [100, 100, 500, 10000, 50000]);
    }
}
