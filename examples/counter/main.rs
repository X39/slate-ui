mod model;
mod store;
mod view_model;

use store::MemoryStore;
use view_model::CounterViewModel;

#[cfg(feature = "skia-gl")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Choose the service here so tests can supply their own.
    let store = MemoryStore::default();
    let view_model = CounterViewModel::new(store);

    slate_ui::application::run_view("counter.sxml", include_str!("counter.sxml"), view_model)
}

#[cfg(not(feature = "skia-gl"))]
fn main() {
    eprintln!("Run the desktop counter with the skia-gl feature enabled.");
    std::process::exit(1);
}

#[cfg(test)]
mod tests;
