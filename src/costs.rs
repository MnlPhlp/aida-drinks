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
    pub start: u32,
    /// Running total at the end of each day in `Costs::days`.
    pub totals: Vec<u32>,
}

impl Series {
    pub fn end(&self) -> u32 {
        self.totals.last().copied().unwrap_or(self.start)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Costs {
    /// Every day from the first logged drink to the last, days without a drink included.
    pub days: Vec<String>,
    /// Without a package first, then each package that has a price.
    pub series: Vec<Series>,
}

/// Keeps one mistyped year from producing an endless chart.
const MAX_DAYS: usize = 200;

pub fn costs(log: &[Entry], catalog: &Catalog, prices: &Prices) -> Costs {
    let mut log: Vec<&Entry> = log.iter().collect();
    log.sort_by(|a, b| a.day().cmp(b.day()));
    let mut days: Vec<String> = Vec::new();
    if let (Some(first), Some(last)) = (log.first(), log.last()) {
        days.push(first.day().into());
        while days.len() < MAX_DAYS && days[days.len() - 1] != last.day() {
            days.push(next_day(&days[days.len() - 1]));
        }
    }

    let series = [Plan::NoPackage, Plan::AllIn, Plan::Fun].into_iter().filter_map(|plan| {
        let start = prices.get(plan)?;
        let mut paid = log
            .iter()
            .filter_map(|e| Some((e.day(), catalog.item(&e.drink_id)?)))
            .filter(|(_, item)| !plan.covers(item.coverage))
            .peekable();
        let mut total = start;
        let totals = days
            .iter()
            .map(|day| {
                while let Some((_, item)) = paid.next_if(|(d, _)| d == day) {
                    total += item.price_cents;
                }
                total
            })
            .collect();
        Some(Series { plan, start, totals })
    });
    Costs { series: series.collect(), days }
}

fn next_day(date: &str) -> String {
    let part = |range: std::ops::Range<usize>| date[range].parse::<u32>().unwrap_or(1);
    let (mut year, mut month, mut day) = (part(0..4), part(5..7), part(8..10) + 1);
    let leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    let length = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if day > length {
        (day, month) = (1, month + 1);
    }
    if month > 12 {
        (month, year) = (1, year + 1);
    }
    format!("{year:04}-{month:02}-{day:02}")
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
        Entry { id: 0.0, drink_id: drink.into(), logged_at: format!("{day}T20:00:00+01:00") }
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
        let lines: Vec<_> = result.series.iter().map(|s| (s.plan, s.start, s.totals.clone())).collect();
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
    }

    #[test]
    fn a_mistyped_year_does_not_hang() {
        let log = [entry("mojito", "0002-01-01"), entry("mojito", "2027-01-01")];
        assert_eq!(calculate(&log, &Prices::default()).days.len(), MAX_DAYS);
    }

    #[test]
    fn calendar() {
        assert_eq!(next_day("2027-02-28"), "2027-03-01");
        assert_eq!(next_day("2028-02-28"), "2028-02-29");
        assert_eq!(next_day("2026-12-31"), "2027-01-01");
        assert_eq!(next_day("2027-04-30"), "2027-05-01");
    }

    #[test]
    fn axis_steps_are_round() {
        assert_eq!([0, 390, 2000, 30500, 80001].map(axis_step), [100, 100, 500, 10000, 50000]);
    }
}
