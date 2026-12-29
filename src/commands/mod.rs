pub mod clean;
pub mod convert;
pub mod encode;
pub mod extract;
pub mod fetch;
pub mod filter;
pub mod fonts;
pub mod mux;
pub mod probe;
pub mod self_update;
pub mod shift;
pub mod stats;
pub mod sync;
pub mod tools;
pub mod translate;
pub mod tui;

use anyhow::Result;

use crate::cli::{Cli, Commands};
use crate::common::config::AppConfig;

/// Dispatch the root CLI to each command handler. `cfg` supplies defaults for
/// commands whose flags are optional; every flag wins over it.
pub async fn dispatch(cli: Cli, cfg: AppConfig) -> Result<()> {
    let config_arg = cli.config.clone();
    match cli.command {
        Commands::Extract(a) => extract::run(a).await,
        Commands::Clean(a) => clean::run(a).await,
        Commands::Shift(a) => shift::run(a).await,
        Commands::Sync(a) => sync::run(a, &cfg).await,
        Commands::Filter(a) => filter::run(a).await,
        Commands::Mux(a) => mux::run(a).await,
        Commands::Convert(a) => convert::run(a).await,
        Commands::Translate(a) => translate::run(a).await,
        Commands::Probe(a) => probe::run(a).await,
        Commands::Fetch(a) => fetch::run(a).await,
        Commands::Stats(a) => stats::run(a).await,
        Commands::Encode(a) => encode::run(a, &cfg).await,
        Commands::Tools(a) => tools::run(a, &cfg).await,
        Commands::Fonts(a) => fonts::run(a).await,
        Commands::Tui(a) => tui::run(a, cfg, config_arg).await,
        Commands::SelfUpdate(a) => self_update::run(a).await,
    }
}
