use clap::Subcommand;

pub mod doctor;
pub mod import;
pub mod init;
pub mod install;
pub mod link;
pub mod list;
pub mod login;
pub mod publish;
pub mod remove;
pub mod search;
pub mod self_update;
pub mod update;

#[derive(Subcommand)]
pub enum Commands {
    /// Install a package and its dependencies
    Install {
        /// Package name (@scope/name) or path
        package: String,
        /// Install scope: global or project
        #[arg(long, default_value = "global")]
        scope: String,
        /// Target specific platforms
        #[arg(long)]
        platform: Option<Vec<String>>,
        /// License key for paid packages
        #[arg(long)]
        license: Option<String>,
        /// Install from local cache only
        #[arg(long)]
        offline: bool,
        /// Non-interactive CI mode
        #[arg(long)]
        ci: bool,
        /// Show what would be installed without installing
        #[arg(long)]
        dry_run: bool,
        /// Show detailed progress
        #[arg(long, short)]
        verbose: bool,
        /// Fail if lockfile would change
        #[arg(long)]
        frozen: bool,
    },
    /// Update packages to latest compatible versions
    Update {
        /// Specific package to update (updates all if omitted)
        package: Option<String>,
        /// Update everything including transitive dependencies
        #[arg(long)]
        all: bool,
        /// Show what would be updated
        #[arg(long)]
        dry_run: bool,
    },
    /// Remove a package
    Remove {
        /// Package name to remove
        package: String,
        /// Remove even if other packages depend on it
        #[arg(long)]
        force: bool,
    },
    /// Publish current package to the registry
    Publish {
        /// Visibility: public, private, or paid
        #[arg(long, default_value = "public")]
        access: String,
        /// Publish under a team namespace
        #[arg(long)]
        team: Option<String>,
        /// Version tag
        #[arg(long, default_value = "latest")]
        tag: String,
        /// Validate and package without uploading
        #[arg(long)]
        dry_run: bool,
    },
    /// Search the registry for packages
    Search {
        /// Search query
        query: String,
        /// Filter by package type
        #[arg(long, value_name = "TYPE")]
        r#type: Option<String>,
        /// Sort order: downloads, rating, recent
        #[arg(long, default_value = "downloads")]
        sort: String,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// List installed packages
    List {
        /// Show packages with available updates
        #[arg(long)]
        outdated: bool,
        /// Output as JSON
        #[arg(long)]
        json: bool,
        /// Filter by scope: global or project
        #[arg(long)]
        scope: Option<String>,
    },
    /// Initialize a new package in the current directory
    Init {
        /// Package type: skill, hook, mcp, agent, bundle
        #[arg(long, value_name = "TYPE")]
        r#type: Option<String>,
        /// Package name (@scope/name)
        #[arg(long)]
        name: Option<String>,
    },
    /// Authenticate with the registry
    Login {
        /// Use an API token directly (for CI)
        #[arg(long)]
        token: Option<String>,
    },
    /// Symlink current directory for development
    Link,
    /// Diagnose installation issues
    Doctor {
        /// Run pre-publish checks
        #[arg(long)]
        check_publish: bool,
    },
    /// Import an existing skill from GitHub or local path
    Import {
        /// Source: github:user/repo/path or local path
        source: String,
    },
    /// Update the agi CLI itself
    SelfUpdate,
}

pub async fn execute(cmd: Commands) -> std::result::Result<(), Box<dyn std::error::Error>> {
    match cmd {
        Commands::Init { r#type, name } => init::run(r#type, name).await,
        Commands::Install { .. } => {
            println!("install: not yet implemented");
            Ok(())
        }
        Commands::Update { .. } => {
            println!("update: not yet implemented");
            Ok(())
        }
        Commands::Remove { .. } => {
            println!("remove: not yet implemented");
            Ok(())
        }
        Commands::Publish { .. } => {
            println!("publish: not yet implemented");
            Ok(())
        }
        Commands::Search { .. } => {
            println!("search: not yet implemented");
            Ok(())
        }
        Commands::List { .. } => {
            println!("list: not yet implemented");
            Ok(())
        }
        Commands::Login { .. } => {
            println!("login: not yet implemented");
            Ok(())
        }
        Commands::Link => {
            println!("link: not yet implemented");
            Ok(())
        }
        Commands::Doctor { .. } => {
            println!("doctor: not yet implemented");
            Ok(())
        }
        Commands::Import { .. } => {
            println!("import: not yet implemented");
            Ok(())
        }
        Commands::SelfUpdate => {
            println!("self-update: not yet implemented");
            Ok(())
        }
    }
}
