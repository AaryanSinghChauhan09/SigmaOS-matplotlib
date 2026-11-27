#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-matplotlib", about = "SigmaOS Matplotlib figure manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-matplotlib: no entries configured."),
        Commands::Status => println!("sigmaos-matplotlib: ready."),
    }
}
