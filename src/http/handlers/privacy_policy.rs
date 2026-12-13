use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    let policy = markdown::to_html(include_str!("../../../resources/markdown/policy.md"));

    inertia::render("PrivacyPolicy", props! { policy })
}
