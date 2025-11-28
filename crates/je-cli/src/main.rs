//! JE Game Engine CLI
//!
//! A user-friendly command-line interface for building and running games
//! with the JE Game Engine.

mod commands;
mod config;
mod utils;

use clap::{Parser, Subcommand};
use console::style;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// JE Game Engine CLI - Build cross-platform games with ease
#[derive(Parser)]
#[command(name = "je")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    quiet: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new game project
    New {
        /// Name of the project
        name: String,

        /// Directory to create the project in (defaults to ./<name>)
        #[arg(short, long)]
        path: Option<String>,

        /// Project template to use
        #[arg(short, long, default_value = "default")]
        template: String,
    },

    /// Initialize a project in the current directory
    Init {
        /// Project name (defaults to directory name)
        #[arg(short, long)]
        name: Option<String>,
    },

    /// Build the game for one or more platforms
    Build {
        /// Target platform(s): windows, linux, web, or all
        #[arg(short, long, default_value = "native")]
        target: String,

        /// Build in release mode with optimizations
        #[arg(short, long)]
        release: bool,

        /// Enable specific features
        #[arg(short, long)]
        features: Vec<String>,
    },

    /// Run the game
    Run {
        /// Run in release mode
        #[arg(short, long)]
        release: bool,

        /// Additional arguments to pass to the game
        #[arg(last = true)]
        args: Vec<String>,
    },

    /// Open the editor
    Editor {
        /// Project path (defaults to current directory)
        #[arg(short, long)]
        project: Option<String>,
    },

    /// Package the game for distribution
    Package {
        /// Target platform(s): windows, linux, web, or all
        #[arg(short, long, default_value = "native")]
        target: String,

        /// Output directory
        #[arg(short, long, default_value = "dist")]
        output: String,

        /// Include debug symbols
        #[arg(long)]
        debug_symbols: bool,
    },

    /// Manage project assets
    Assets {
        #[command(subcommand)]
        command: AssetsCommands,
    },

    /// Clean build artifacts
    Clean {
        /// Also remove downloaded dependencies
        #[arg(long)]
        deps: bool,
    },

    /// Check project for issues without building
    Check {
        /// Fix issues automatically where possible
        #[arg(long)]
        fix: bool,
    },

    /// Update the engine and dependencies
    Update {
        /// Update to a specific engine version
        #[arg(long)]
        engine_version: Option<String>,
    },

    /// Show information about the project and environment
    Info,

    /// Manage engine configuration
    Config {
        #[command(subcommand)]
        command: Option<ConfigCommands>,
    },
}

#[derive(Subcommand)]
enum AssetsCommands {
    /// Import assets from a file or directory
    Import {
        /// Path to the asset(s) to import
        path: String,

        /// Destination directory within assets/
        #[arg(short, long)]
        dest: Option<String>,
    },

    /// List all assets in the project
    List {
        /// Asset type filter (textures, models, audio, all)
        #[arg(short, long, default_value = "all")]
        r#type: String,
    },

    /// Optimize assets for the target platform
    Optimize {
        /// Target platform
        #[arg(short, long, default_value = "all")]
        target: String,
    },
}

#[derive(Subcommand)]
enum ConfigCommands {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key
        key: String,
        /// Configuration value
        value: String,
    },

    /// Reset configuration to defaults
    Reset,
}

fn main() {
    let cli = Cli::parse();

    // Initialize logging
    let log_level = if cli.quiet {
        "error"
    } else if cli.verbose {
        "debug"
    } else {
        "info"
    };

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().without_time())
        .with(tracing_subscriber::EnvFilter::new(log_level))
        .init();

    // Print banner
    if !cli.quiet {
        println!();
        println!("  {}  {}", 
            style("⚡").cyan().bold(),
            style("JE Game Engine").cyan().bold()
        );
        println!();
    }

    // Execute command
    let result = match cli.command {
        Commands::New { name, path, template } => {
            commands::new_project(&name, path.as_deref(), &template)
        }
        Commands::Init { name } => {
            commands::init_project(name.as_deref())
        }
        Commands::Build { target, release, features } => {
            commands::build(&target, release, &features)
        }
        Commands::Run { release, args } => {
            commands::run(release, &args)
        }
        Commands::Editor { project } => {
            commands::editor(project.as_deref())
        }
        Commands::Package { target, output, debug_symbols } => {
            commands::package(&target, &output, debug_symbols)
        }
        Commands::Assets { command } => match command {
            AssetsCommands::Import { path, dest } => {
                commands::assets_import(&path, dest.as_deref())
            }
            AssetsCommands::List { r#type } => {
                commands::assets_list(&r#type)
            }
            AssetsCommands::Optimize { target } => {
                commands::assets_optimize(&target)
            }
        },
        Commands::Clean { deps } => {
            commands::clean(deps)
        }
        Commands::Check { fix } => {
            commands::check(fix)
        }
        Commands::Update { engine_version } => {
            commands::update(engine_version.as_deref())
        }
        Commands::Info => {
            commands::info()
        }
        Commands::Config { command } => match command {
            Some(ConfigCommands::Show) | None => {
                commands::config_show()
            }
            Some(ConfigCommands::Set { key, value }) => {
                commands::config_set(&key, &value)
            }
            Some(ConfigCommands::Reset) => {
                commands::config_reset()
            }
        },
    };

    if let Err(e) = result {
        eprintln!("{} {}", style("Error:").red().bold(), e);
        std::process::exit(1);
    }
}


