use std::process;

fn main() {
    if let Err(e) = volume_scroller::run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}
