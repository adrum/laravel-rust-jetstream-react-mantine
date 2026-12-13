use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render(
        "Welcome",
        props! {
            canLogin => true,
            // @chisel-registration
            canRegister => true,
            // @end-chisel-registration
            laravelVersion => laravel::VERSION,
        },
    )
}
