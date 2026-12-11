use clap::Parser;

#[derive(Parser, Default)]
#[command(
    name = "upload-server",
    author, // Uses authors from Cargo.toml
    version, // Uses version from Cargo.toml
    about, // Uses description from Cargo.toml
    long_about = None, // Uses `about` for long description as well
)]
pub struct Cli {
    #[clap(long, default_value = "127.0.0.1")]
    pub host: String,
    #[clap(long, default_value_t = 8080)]
    pub port: u16,
    #[clap(long, default_value = ".")]
    pub path: String,
}
