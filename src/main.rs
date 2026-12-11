use clap::Parser;
use upload_server::{cli::Cli, uploader::Uploader};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Info)
        .init();

    let cli = Cli::parse();
    Uploader::new(&cli.host, cli.port, cli.path.as_str())
        .run()
        .await
}
