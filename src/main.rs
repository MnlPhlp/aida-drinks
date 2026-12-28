mod app;
mod browser;
mod catalog;
mod categories;
mod editor;
mod route;
mod store;
mod views;

fn main() {
    dioxus::launch(views::Root);
}
