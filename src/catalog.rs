//! The drink catalog: the CSV baked into the app, plus price corrections and own drinks from the device.

use serde::{Deserialize, Serialize};

pub const DRINKS_CSV: &str = include_str!("../data/drinks.csv");
pub const OWN_SUBCATEGORY: &str = "Eigene";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    /// In no package, always paid.
    Extra,
    /// Only in ALL IN.
    AllIn,
    /// In FUN and in ALL IN.
    Fun,
}

impl Coverage {
    pub const ALL: [Self; 3] = [Self::Extra, Self::AllIn, Self::Fun];

    pub fn label(self) -> &'static str {
        match self {
            Self::Extra => "extra",
            Self::AllIn => "ALL IN",
            Self::Fun => "FUN",
        }
    }
}

/// One orderable item. A drink sold in two sizes is two items.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub category: String,
    pub subcategory: String,
    pub name: String,
    pub size: String,
    pub details: String,
    pub alcohol: bool,
    pub price_cents: u32,
    pub price_status: String,
    pub coverage: Coverage,
    pub coverage_status: String,
    pub note: String,
}

impl Item {
    pub fn title(&self) -> String {
        format!("{} {}", self.name, self.size).trim_end().to_string()
    }

    /// Price for display, marked when it comes from an old menu.
    pub fn price_label(&self) -> String {
        let price = format_price(self.price_cents);
        if self.price_status == "outdated" { format!("ca. {price}") } else { price }
    }
}

/// A correction made on board to an item of the built-in catalog.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Correction {
    pub id: String,
    pub price_cents: u32,
    pub coverage: Coverage,
}

/// All sizes of one drink, shown as one entry in the menu.
#[derive(Clone, PartialEq, Debug)]
pub struct Group {
    pub items: Vec<Item>,
}

impl Group {
    pub fn first(&self) -> &Item {
        &self.items[0]
    }

    /// Favorites are stored under this key.
    pub fn key(&self) -> &str {
        &self.first().id
    }

    pub fn contains(&self, item_id: &str) -> bool {
        self.items.iter().any(|i| i.id == item_id)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Catalog {
    pub groups: Vec<Group>,
}

impl Catalog {
    pub fn new(mut items: Vec<Item>, corrections: &[Correction], own: &[Item]) -> Self {
        for c in corrections {
            // A correction for an item that a later catalog dropped has nothing to correct.
            if let Some(item) = items.iter_mut().find(|i| i.id == c.id) {
                if item.price_cents != c.price_cents || item.price_status == "outdated" {
                    item.price_status = "corrected".into();
                }
                if item.coverage != c.coverage || item.coverage_status == "inferred" {
                    item.coverage_status = "corrected".into();
                }
                item.price_cents = c.price_cents;
                item.coverage = c.coverage;
            }
        }
        items.extend_from_slice(own);

        let mut groups: Vec<Group> = Vec::new();
        for item in items {
            let same = |g: &&mut Group| {
                let f = g.first();
                (&f.category, &f.subcategory, &f.name) == (&item.category, &item.subcategory, &item.name)
            };
            match groups.iter_mut().find(same) {
                Some(group) => group.items.push(item),
                None => groups.push(Group { items: vec![item] }),
            }
        }
        Self { groups }
    }

    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.groups.iter().flat_map(|g| &g.items)
    }

    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items().find(|i| i.id == id)
    }

    pub fn group_of(&self, item_id: &str) -> Option<&Group> {
        self.groups.iter().find(|g| g.contains(item_id))
    }

    pub fn in_category(&self, category: &str) -> Vec<&Group> {
        self.groups.iter().filter(|g| g.first().category == category).collect()
    }

    /// Subcategories in catalog order, each with its drinks.
    pub fn sections(&self, category: &str) -> Vec<(String, Vec<Group>)> {
        let mut out: Vec<(String, Vec<Group>)> = Vec::new();
        for group in self.in_category(category) {
            let sub = &group.first().subcategory;
            match out.iter_mut().find(|(name, _)| name == sub) {
                Some((_, groups)) => groups.push(group.clone()),
                None => out.push((sub.clone(), vec![group.clone()])),
            }
        }
        out
    }

    /// Every word must appear in name, details or category. Names that start with the query come first.
    pub fn search(&self, query: &str) -> Vec<Group> {
        let query = fold(query);
        let words: Vec<&str> = query.split_whitespace().collect();
        let Some(first) = words.first() else { return Vec::new() };
        let mut hits: Vec<Group> = self
            .groups
            .iter()
            .filter(|g| {
                let i = g.first();
                let text = fold(&format!("{} {} {} {}", i.name, i.details, i.subcategory, i.category));
                words.iter().all(|w| text.contains(w))
            })
            .cloned()
            .collect();
        hits.sort_by_key(|g| {
            let name = fold(&g.first().name);
            if name.starts_with(first) {
                0
            } else if name.contains(first) {
                1
            } else {
                2
            }
        });
        hits
    }
}

/// Lower case without accents, so that "pina" finds "Piña".
fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.to_lowercase().chars() {
        match c {
            'ä' | 'à' | 'á' | 'â' => out.push('a'),
            'ö' | 'ò' | 'ó' | 'ô' => out.push('o'),
            'ü' | 'ù' | 'ú' | 'û' => out.push('u'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'í' | 'ì' | 'î' => out.push('i'),
            'ñ' => out.push('n'),
            'ç' => out.push('c'),
            'ß' => out.push_str("ss"),
            '’' | '\'' => {}
            '-' | '•' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

pub fn format_price(cents: u32) -> String {
    format!("{},{:02}", cents / 100, cents % 100)
}

/// Accepts "4", "4,1", "4.10" and an optional euro sign.
pub fn parse_price(text: &str) -> Option<u32> {
    let text = text.trim().trim_end_matches('€').trim_end().replace(',', ".");
    let (euros, cents) = text.split_once('.').unwrap_or((&text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if euros.is_empty() || euros.len() > 4 || cents.len() > 2 || !digits(euros) || !digits(cents) {
        return None;
    }
    Some(euros.parse::<u32>().ok()? * 100 + format!("{cents:0<2}").parse::<u32>().ok()?)
}

/// The columns of data/drinks.csv.
#[derive(Serialize, Deserialize)]
struct Row {
    id: String,
    category: String,
    subcategory: String,
    name: String,
    size: String,
    details: String,
    alcohol: u8,
    price_eur: String,
    price_status: String,
    fun: u8,
    all_in: u8,
    coverage_status: String,
    note: String,
}

pub fn parse_drinks(text: &str) -> Result<Vec<Item>, String> {
    csv::Reader::from_reader(text.as_bytes())
        .deserialize::<Row>()
        .map(|row| {
            let r = row.map_err(|e| e.to_string())?;
            let coverage = match (r.fun, r.all_in) {
                (0, 0) => Coverage::Extra,
                (0, 1) => Coverage::AllIn,
                (1, 1) => Coverage::Fun,
                other => return Err(format!("{}: invalid package flags {other:?}", r.id)),
            };
            Ok(Item {
                price_cents: parse_price(&r.price_eur).ok_or_else(|| format!("{}: invalid price", r.id))?,
                coverage,
                id: r.id,
                category: r.category,
                subcategory: r.subcategory,
                name: r.name,
                size: r.size,
                details: r.details,
                alcohol: r.alcohol == 1,
                price_status: r.price_status,
                coverage_status: r.coverage_status,
                note: r.note,
            })
        })
        .collect()
}

/// Same format as data/drinks.csv, so an export from the phone can replace that file.
pub fn drinks_csv(catalog: &Catalog) -> String {
    to_csv(catalog.items().map(|i| Row {
        id: i.id.clone(),
        category: i.category.clone(),
        subcategory: i.subcategory.clone(),
        name: i.name.clone(),
        size: i.size.clone(),
        details: i.details.clone(),
        alcohol: i.alcohol.into(),
        price_eur: format_price(i.price_cents).replace(',', "."),
        price_status: i.price_status.clone(),
        fun: (i.coverage == Coverage::Fun).into(),
        all_in: (i.coverage != Coverage::Extra).into(),
        coverage_status: i.coverage_status.clone(),
        note: i.note.clone(),
    }))
}

/// One logged drink. The price is deliberately not stored here.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: f64,
    pub drink_id: String,
    /// RFC 3339 with the offset the phone had at that moment.
    pub logged_at: String,
}

impl Entry {
    pub fn day(&self) -> &str {
        &self.logged_at[..10]
    }
}

#[derive(Serialize)]
struct LogRow<'a> {
    logged_at: &'a str,
    drink_id: &'a str,
    category: &'a str,
    name: &'a str,
    size: &'a str,
    price_eur: String,
    price_status: &'a str,
    fun: u8,
    all_in: u8,
}

/// The log joined with the current catalog, oldest first.
pub fn log_csv(log: &[Entry], catalog: &Catalog) -> String {
    let mut log: Vec<&Entry> = log.iter().collect();
    log.sort_by(|a, b| a.logged_at.cmp(&b.logged_at));
    to_csv(log.into_iter().map(|e| {
        let item = catalog.item(&e.drink_id);
        let text = |f: fn(&Item) -> &String| item.map_or("", |i| f(i).as_str());
        LogRow {
            logged_at: &e.logged_at,
            drink_id: &e.drink_id,
            category: text(|i| &i.category),
            name: text(|i| &i.name),
            size: text(|i| &i.size),
            price_eur: item.map_or(String::new(), |i| format_price(i.price_cents).replace(',', ".")),
            price_status: text(|i| &i.price_status),
            fun: item.is_some_and(|i| i.coverage == Coverage::Fun).into(),
            all_in: item.is_some_and(|i| i.coverage != Coverage::Extra).into(),
        }
    }))
}

fn to_csv<T: Serialize>(rows: impl Iterator<Item = T>) -> String {
    let mut writer = csv::Writer::from_writer(Vec::new());
    for row in rows {
        writer.serialize(row).expect("plain rows always serialize");
    }
    String::from_utf8(writer.into_inner().expect("writing to memory")).expect("input was UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(corrections: &[Correction], own: &[Item]) -> Catalog {
        Catalog::new(parse_drinks(DRINKS_CSV).unwrap(), corrections, own)
    }

    #[test]
    fn catalog_is_valid_and_exports_unchanged() {
        let items = parse_drinks(DRINKS_CSV).unwrap();
        let mut ids: Vec<_> = items.iter().map(|i| &i.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), items.len());
        assert_eq!(drinks_csv(&catalog(&[], &[])), DRINKS_CSV);
    }

    #[test]
    fn correcting_a_price_changes_drinks_already_logged() {
        let id = "radeberger-pilsner-vom-fass-05-l";
        let log = [Entry { id: 1.0, drink_id: id.into(), logged_at: "2027-01-01T20:00:00+01:00".into() }];
        assert!(log_csv(&log, &catalog(&[], &[])).contains(",5.50,menu,0,1"));
        let fix = Correction { id: id.into(), price_cents: 610, coverage: Coverage::AllIn };
        let fixed = catalog(&[fix], &[]);
        assert!(log_csv(&log, &fixed).contains(",6.10,corrected,0,1"));
        assert_eq!(fixed.item(id).unwrap().coverage_status, "menu");
    }

    #[test]
    fn a_logged_drink_missing_from_the_catalog_is_still_exported() {
        let log = [Entry { id: 1.0, drink_id: "gone".into(), logged_at: "2027-01-01T20:00:00+01:00".into() }];
        assert!(log_csv(&log, &catalog(&[], &[])).contains("20:00:00+01:00,gone,,,,,,0,0"));
    }

    #[test]
    fn sizes_share_one_group() {
        let c = catalog(&[], &[]);
        assert_eq!(c.group_of("radeberger-pilsner-vom-fass-05-l").unwrap().items.len(), 2);
        assert_eq!(c.in_category("Spirituosen").len(), 71);
    }

    #[test]
    fn search_ignores_accents_and_finds_ingredients() {
        let c = catalog(&[], &[]);
        assert_eq!(c.search("pina")[0].first().name, "Piña Colada");
        assert_eq!(c.search("weiss brogs").len(), 1);
        assert!(c.search("mango").iter().any(|g| g.first().name == "AIDA Iced Tea"));
        assert!(c.search("  ").is_empty());
    }

    #[test]
    fn prices_are_parsed_strictly() {
        for (text, cents) in [("4", 400), ("4,1", 410), ("4.10 €", 410), ("0,5", 50), (" 12,00", 1200)] {
            assert_eq!(parse_price(text), Some(cents), "{text}");
        }
        for text in ["", ",5", "abc", "4,105", "-3", "4,1,0", "99999"] {
            assert_eq!(parse_price(text), None, "{text}");
        }
    }
}
