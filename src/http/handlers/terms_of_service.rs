use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    let terms = markdown::to_html(include_str!("../../../resources/markdown/terms.md"));

    inertia::render("TermsOfService", props! { terms })
}
