//! Terminal entry point: every command prints JSON on stdout (see `oxisort-cli --help`).
fn main() {
    std::process::exit(oxisort_lib::agent::main(std::env::args_os()));
}
