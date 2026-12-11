use std::env;

use clap::Parser;

mod common;
mod dbus;
#[cfg(feature = "gtk")]
mod gtk;
#[cfg(feature = "qt")]
mod qt;

#[derive(Parser)]
struct Args {
    /// Force the app to use GTK for the frontend
    #[arg(long, conflicts_with = "force_qt")]
    force_gtk: bool,

    /// Force the app to use Qt for the frontend
    #[arg(long)]
    force_qt: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.force_gtk {
        gtk::run().await;
    } else if args.force_qt {
        qt::run();
    } else if env::var("XDG_SESSION_DESKTOP").is_ok_and(|s| s == "gnome") {
        gtk::run().await;
    } else {
        qt::run();
    }
}
