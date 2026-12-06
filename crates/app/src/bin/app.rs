#![windows_subsystem = "windows"]

#![forbid(unsafe_code)]

fn main() {
    if std::env::args().len() > 1 {
        std::process::exit(app::window::refuse_arguments())
    }
    if let Some(code) = app::window::refuse_data() {
        std::process::exit(code)
    }
    std::process::exit(app::window::run())
}
