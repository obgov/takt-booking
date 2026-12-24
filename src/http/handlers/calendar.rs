use laravel::inertia::{self, Page, props};
pub async fn show() -> Page {
    inertia::render("Calendar", props! {version=>laravel::VERSION})
}
