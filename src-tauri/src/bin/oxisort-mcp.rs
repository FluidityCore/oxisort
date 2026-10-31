//! Console binary: stdout belongs exclusively to MCP's stdio transport.
fn main() {
    if let Err(error) = run() {
        eprintln!("oxisort-mcp: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let config = oxisort_lib::mcp::config_dir()?;
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?
        .block_on(oxisort_lib::mcp::serve(config))
}
