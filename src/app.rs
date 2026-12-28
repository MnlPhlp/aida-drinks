//! Shared state and everything that changes it.

use std::sync::LazyLock;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::browser;
use crate::catalog::{Catalog, Correction, DRINKS_CSV, Entry, Group, Item, drinks_csv, log_csv, parse_drinks};
use crate::costs::{Plan, Prices};
use crate::route::{Page, Route};
use crate::store::{Data, Favorite, Store};

static BUILT_IN: LazyLock<Vec<Item>> =
    LazyLock::new(|| parse_drinks(DRINKS_CSV).expect("checked by the catalog tests"));

#[derive(Clone, PartialEq)]
pub struct Toast {
    pub text: String,
    /// Log entry that "Rückgängig" removes.
    pub undo: Option<f64>,
}

#[derive(Clone, PartialEq)]
pub enum Boot {
    Loading,
    Ready,
    Failed(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Offline {
    Preparing,
    Ready,
    Unavailable,
}

#[derive(Clone, Copy)]
pub struct App {
    store: Signal<Option<Store>>,
    corrections: Signal<Vec<Correction>>,
    own: Signal<Vec<Item>>,
    favorites: Signal<Vec<Favorite>>,
    pub log: Signal<Vec<Entry>>,
    /// What the packages cost for the whole trip.
    pub prices: Signal<Prices>,
    pub catalog: Memo<Catalog>,
    pub boot: Signal<Boot>,
    pub route: Signal<Route>,
    pub toast: Signal<Option<Toast>>,
    pub offline: Signal<Offline>,
    /// Tapping a drink opens the editor instead of logging it.
    pub editing: Signal<bool>,
}

pub fn use_app_provider() -> App {
    let corrections = use_signal(Vec::new);
    let own = use_signal(Vec::new);
    let catalog = use_memo(move || Catalog::new(BUILT_IN.clone(), &corrections.read(), &own.read()));
    let mut app = App {
        store: use_signal(|| None),
        corrections,
        own,
        catalog,
        favorites: use_signal(Vec::new),
        log: use_signal(Vec::new),
        prices: use_signal(Prices::default),
        boot: use_signal(|| Boot::Loading),
        route: use_signal(browser::route),
        toast: use_signal(|| None),
        offline: use_signal(|| Offline::Preparing),
        editing: use_signal(|| false),
    };
    use_context_provider(|| app);
    use_hook(move || {
        browser::on_route_change(move |route| {
            if route.page != app.route.peek().page {
                app.editing.set(false);
            }
            app.route.set(route);
        });
        spawn(async move {
            match boot().await {
                Ok((store, data)) => {
                    let watched = store.clone();
                    spawn(async move {
                        if watched.replaced().await.is_ok() {
                            browser::reload();
                        }
                    });
                    app.store.set(Some(store));
                    app.log.set(data.log);
                    app.favorites.set(data.favorites);
                    app.corrections.set(data.corrections);
                    app.own.set(data.own);
                    app.prices.set(data.package_prices);
                    app.boot.set(Boot::Ready);
                }
                Err(e) => app.boot.set(Boot::Failed(e)),
            }
            browser::persist_storage().await;
        });
        spawn(async move {
            // dx serve rebuilds constantly, a cache would only show old versions.
            let state = if cfg!(debug_assertions) || browser::install_offline().await.is_err() {
                Offline::Unavailable
            } else {
                Offline::Ready
            };
            app.offline.set(state);
        });
    });
    app
}

async fn boot() -> Result<(Store, Data), String> {
    let store = Store::open().await?;
    let data = store.load().await?;
    Ok((store, data))
}

pub fn use_app() -> App {
    use_context()
}

fn upsert<T: 'static>(mut list: Signal<Vec<T>>, value: T, same: impl Fn(&T) -> bool) {
    let mut list = list.write();
    match list.iter_mut().find(|x| same(x)) {
        Some(slot) => *slot = value,
        None => list.push(value),
    }
}

impl App {
    /// Runs a write to the end even if the page that started it is gone, and reports failures.
    fn write<F: Future<Output = Result<(), String>> + 'static>(self, action: impl FnOnce(Self, Store) -> F + 'static) {
        let Some(store) = self.store.peek().clone() else { return };
        spawn_forever(async move {
            if let Err(e) = action(self, store).await {
                self.say(format!("Nicht gespeichert: {e}"), None);
            }
        });
    }

    pub fn say(mut self, text: impl Into<String>, undo: Option<f64>) {
        let toast = Toast { text: text.into(), undo };
        self.toast.set(Some(toast.clone()));
        spawn_forever(async move {
            TimeoutFuture::new(6000).await;
            if self.toast.peek().as_ref() == Some(&toast) {
                self.toast.set(None);
            }
        });
    }

    pub fn log_drink(self, item: &Item) {
        // The time is the id. Two taps in the same millisecond still need two ids.
        let last = self.log.peek().iter().map(|e| e.id).fold(0.0, f64::max);
        let id = browser::now_ms().max(last + 1.0);
        let entry = Entry { id, drink_id: item.id.clone(), logged_at: browser::now() };
        let title = item.title();
        self.write(move |mut app, store| async move {
            store.put_entry(&entry).await?;
            app.say(format!("{title} · {}", &entry.logged_at[11..16]), Some(entry.id));
            app.log.write().push(entry);
            Ok(())
        });
    }

    pub fn delete_entry(self, id: f64) {
        self.write(move |mut app, store| async move {
            store.delete_entry(id).await?;
            app.log.write().retain(|e| e.id != id);
            if app.toast.peek().as_ref().is_some_and(|t| t.undo == Some(id)) {
                app.toast.set(None);
            }
            Ok(())
        });
    }

    pub fn move_entry(self, id: f64, logged_at: String) {
        let Some(mut entry) = self.log.peek().iter().find(|e| e.id == id).cloned() else { return };
        entry.logged_at = logged_at;
        self.write(move |app, store| async move {
            store.put_entry(&entry).await?;
            upsert(app.log, entry, |e| e.id == id);
            Ok(())
        });
    }

    pub fn is_favorite(self, group: &Group) -> bool {
        self.favorites.read().iter().any(|f| group.contains(&f.id))
    }

    pub fn favorite_groups(self) -> Vec<Group> {
        let catalog = self.catalog.read();
        self.favorites.read().iter().filter_map(|f| catalog.group_of(&f.id).cloned()).collect()
    }

    pub fn toggle_favorite(self, group: &Group) {
        let old = self.favorites.peek().iter().find(|f| group.contains(&f.id)).cloned();
        let id = group.key().to_string();
        self.write(move |mut app, store| async move {
            match old {
                Some(old) => {
                    store.delete_favorite(&old.id).await?;
                    app.favorites.write().retain(|f| f.id != old.id);
                }
                None => {
                    let favorite = Favorite { id, added: browser::now_ms() };
                    store.put_favorite(&favorite).await?;
                    upsert(app.favorites, favorite.clone(), |f| f.id == favorite.id);
                }
            }
            Ok(())
        });
    }

    pub fn is_own(self, id: &str) -> bool {
        self.own.read().iter().any(|i| i.id == id)
    }

    pub fn is_corrected(self, id: &str) -> bool {
        self.corrections.read().iter().any(|c| c.id == id)
    }

    pub fn save_correction(self, correction: Correction) {
        self.write(move |app, store| async move {
            store.put_correction(&correction).await?;
            let id = correction.id.clone();
            upsert(app.corrections, correction, |c| c.id == id);
            app.say("Gespeichert", None);
            Ok(())
        });
    }

    pub fn reset_correction(self, id: String) {
        self.write(move |mut app, store| async move {
            store.delete_correction(&id).await?;
            app.corrections.write().retain(|c| c.id != id);
            app.say("Zurückgesetzt", None);
            Ok(())
        });
    }

    pub fn save_own(self, item: Item, then_log: bool) {
        self.write(move |app, store| async move {
            store.put_own(&item).await?;
            upsert(app.own, item.clone(), |i| i.id == item.id);
            if then_log {
                app.log_drink(&item);
            } else {
                app.say("Gespeichert", None);
            }
            Ok(())
        });
    }

    pub fn delete_own(self, id: String) {
        self.write(move |mut app, store| async move {
            store.delete_own(&id).await?;
            app.own.write().retain(|i| i.id != id);
            app.say("Gelöscht", None);
            Ok(())
        });
    }

    pub fn set_package_price(self, plan: Plan, cents: Option<u32>) {
        let mut prices = *self.prices.peek();
        prices.set(plan, cents);
        self.write(move |mut app, store| async move {
            store.put_package_prices(prices).await?;
            app.prices.set(prices);
            Ok(())
        });
    }

    pub fn today_count(self) -> usize {
        let now = browser::now();
        self.log.read().iter().filter(|e| e.day() == &now[..10]).count()
    }

    pub fn today_count_of(self, group: &Group) -> usize {
        let now = browser::now();
        self.log.read().iter().filter(|e| e.day() == &now[..10] && group.contains(&e.drink_id)).count()
    }

    /// Drinks from the log, latest first, each once.
    pub fn recent_groups(self, limit: usize) -> Vec<Group> {
        let catalog = self.catalog.read();
        let mut log: Vec<_> = self.log.read().iter().cloned().collect();
        log.sort_by(|a, b| b.logged_at.cmp(&a.logged_at));
        let mut out: Vec<Group> = Vec::new();
        for entry in log {
            if out.len() == limit {
                break;
            }
            if !out.iter().any(|g| g.contains(&entry.drink_id)) {
                out.extend(catalog.group_of(&entry.drink_id).cloned());
            }
        }
        out
    }

    pub fn share(self) {
        let catalog = self.catalog.peek();
        let day = browser::now()[..10].to_string();
        let log = (format!("getraenke-{day}.csv"), log_csv(&self.log.peek(), &catalog));
        let drinks = ("drinks.csv".to_string(), drinks_csv(&catalog));
        spawn_forever(async move {
            if browser::share(&[(&log.0, log.1), (&drinks.0, drinks.1)]).await.is_err() {
                self.say("Teilen hat nicht geklappt", None);
            }
        });
    }

    pub fn open(self, page: Page) {
        browser::go(&page.into());
    }

    pub fn open_editor(self, id: &str) {
        browser::go(&Route { page: self.route.peek().page.clone(), editor: Some(id.to_string()) });
    }
}
