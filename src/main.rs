mod app;
mod reviewer;

fn main() {
    std::process::exit(app::ffi::run_app());
}
