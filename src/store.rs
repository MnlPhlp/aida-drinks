//! IndexedDB persistence. Every write resolves only after its transaction committed.

use std::rc::Rc;

use indexed_db_futures::{database::Database, prelude::*, primitive::TryToJs, transaction::TransactionMode};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::catalog::{Correction, Entry, Item};
use crate::costs::Prices;

const DB_NAME: &str = "aida-drinks";
const LOG: &str = "log";
const FAVORITES: &str = "favorites";
const CORRECTIONS: &str = "corrections";
const OWN_DRINKS: &str = "own_drinks";
const SETTINGS: &str = "settings";

/// Raise this when a store is added. Existing stores and their data are kept.
const VERSION: u8 = 2;
const STORES: [&str; 5] = [LOG, FAVORITES, CORRECTIONS, OWN_DRINKS, SETTINGS];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Favorite {
    /// `Group::key`
    pub id: String,
    /// Milliseconds since the epoch, keeps the order in which they were added.
    pub added: f64,
}

#[derive(Default)]
pub struct Data {
    pub log: Vec<Entry>,
    pub favorites: Vec<Favorite>,
    pub corrections: Vec<Correction>,
    pub own: Vec<Item>,
    pub package_prices: Prices,
}

#[derive(Serialize, Deserialize)]
struct Settings {
    id: String,
    package_prices: Prices,
}

type Result<T> = std::result::Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone)]
pub struct Store(Rc<Database>);

impl Store {
    pub async fn open() -> Result<Self> {
        let db = Database::open(DB_NAME)
            .with_version(VERSION)
            .with_on_upgrade_needed(|_, db| {
                let existing: Vec<String> = db.object_store_names().collect();
                for name in STORES.into_iter().filter(|name| !existing.iter().any(|e| e == name)) {
                    db.create_object_store(name).with_key_path("id".into()).build()?;
                }
                Ok(())
            })
            .await
            .map_err(text)?;
        Ok(Self(Rc::new(db)))
    }

    /// Resolves when a newer version of the app in another window needs the database, after letting go of it.
    /// Without this the other window could not upgrade the storage.
    pub async fn replaced(&self) -> Result<()> {
        let mut changes = self.0.version_changes().map_err(text)?;
        changes.recv().await;
        Database::clone(&self.0).close();
        Ok(())
    }

    pub async fn load(&self) -> Result<Data> {
        let mut favorites: Vec<Favorite> = self.all(FAVORITES).await?;
        favorites.sort_by(|a, b| a.added.total_cmp(&b.added));
        Ok(Data {
            log: self.all(LOG).await?,
            favorites,
            corrections: self.all(CORRECTIONS).await?,
            own: self.all(OWN_DRINKS).await?,
            package_prices: self.all::<Settings>(SETTINGS).await?.pop().map(|s| s.package_prices).unwrap_or_default(),
        })
    }

    pub async fn put_entry(&self, entry: &Entry) -> Result<()> {
        self.put(LOG, entry).await
    }

    pub async fn delete_entry(&self, id: f64) -> Result<()> {
        self.delete(LOG, id).await
    }

    pub async fn put_favorite(&self, favorite: &Favorite) -> Result<()> {
        self.put(FAVORITES, favorite).await
    }

    pub async fn delete_favorite(&self, id: &str) -> Result<()> {
        self.delete(FAVORITES, id.to_string()).await
    }

    pub async fn put_correction(&self, correction: &Correction) -> Result<()> {
        self.put(CORRECTIONS, correction).await
    }

    pub async fn delete_correction(&self, id: &str) -> Result<()> {
        self.delete(CORRECTIONS, id.to_string()).await
    }

    pub async fn put_own(&self, item: &Item) -> Result<()> {
        self.put(OWN_DRINKS, item).await
    }

    pub async fn delete_own(&self, id: &str) -> Result<()> {
        self.delete(OWN_DRINKS, id.to_string()).await
    }

    pub async fn put_package_prices(&self, package_prices: Prices) -> Result<()> {
        self.put(SETTINGS, &Settings { id: "settings".into(), package_prices }).await
    }

    async fn all<T: DeserializeOwned + 'static>(&self, name: &str) -> Result<Vec<T>> {
        let tx = self.0.transaction(name).build().map_err(text)?;
        let store = tx.object_store(name).map_err(text)?;
        let rows = store.get_all::<T>().serde().map_err(text)?.await.map_err(text)?;
        rows.collect::<std::result::Result<_, _>>().map_err(text)
    }

    async fn put<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        let tx = self.0.transaction(name).with_mode(TransactionMode::Readwrite).build().map_err(text)?;
        let store = tx.object_store(name).map_err(text)?;
        store.put(value).serde().map_err(text)?.await.map_err(text)?;
        tx.commit().await.map_err(text)
    }

    async fn delete<K: TryToJs>(&self, name: &str, key: K) -> Result<()> {
        let tx = self.0.transaction(name).with_mode(TransactionMode::Readwrite).build().map_err(text)?;
        let store = tx.object_store(name).map_err(text)?;
        store.delete(key).await.map_err(text)?;
        tx.commit().await.map_err(text)
    }
}
