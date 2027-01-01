//! `mise-cli` binary entry point (named `mise-cli` to avoid PATH collision with `jdx/mise`).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use mise_cli::commands::{bundles, contracts, mcp, plugins};
use mise_cli::resolve_data_dir;

#[derive(Debug, Parser)]
#[command(
    name = "mise-cli",
    version,
    about = "Authoritative recipe contract validator, .mise bundle toolchain, plugin runner, and MCP 2026-07-28 server"
)]
struct Cli {
    /// Emit strict machine-readable JSON on stdout (diagnostics go to stderr).
    #[arg(long, global = true)]
    json: bool,

    /// Persistent local Mise data directory (defaults to MISE_DATA_DIR or OS app support dir).
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Check CLI health, embedded Draft 2020-12 meta-schemas, MCP version, and local store state.
    Doctor,

    /// Export official versioned JSON Schema Draft 2020-12 contract files.
    Schema {
        #[command(subcommand)]
        action: SchemaAction,
    },

    /// Validate a Schema.org Recipe JSON-LD file, v2 manifest JSON, or .mise ZIP archive offline.
    Validate {
        /// File path to validate (.mise, .json, or .jsonld).
        path: PathBuf,
        /// Explicit contract kind: auto, recipe, or bundle.
        #[arg(long, default_value = "auto")]
        kind: String,
    },

    /// Pack a recipe source directory (Schema.org JSON-LD or CookLikeHOC) into a validated .mise v2 archive.
    Pack {
        /// Source directory (or single Schema.org JSON file) to pack.
        source: PathBuf,
        /// Output `.mise` archive path.
        #[arg(long, short)]
        out: PathBuf,
        /// Importer plugin selector: auto, cooklikehoc, or schema_org.
        #[arg(long, default_value = "auto")]
        plugin: String,
        /// Optional bundle display name.
        #[arg(long)]
        name: Option<String>,
        /// Optional bundle author.
        #[arg(long)]
        author: Option<String>,
        /// Optional bundle license identifier.
        #[arg(long)]
        license: Option<String>,
    },

    /// Import a `.mise` archive or Schema.org JSON-LD document into the local SQLite store.
    Import {
        /// Path to a `.mise` archive or Schema.org JSON-LD file.
        path: PathBuf,
        /// Optional external source label for idempotent re-import tracking.
        #[arg(long)]
        source_label: Option<String>,
    },

    /// Export stored recipes from the local SQLite store as `.mise` v2, Schema.org JSON-LD or Markdown.
    Export {
        /// Destination file path.
        #[arg(long, short)]
        out: PathBuf,
        /// Export format: bundle, schema-org or markdown.
        #[arg(long, default_value = "bundle")]
        format: String,
        /// Optional single Recipe UUID to export (defaults to all recipes).
        #[arg(long)]
        recipe_id: Option<String>,
        /// Include CookLog history entries when exporting `.mise` bundles.
        #[arg(long)]
        include_cook_logs: bool,
    },

    /// Inspect and execute sandboxed `MisePlugin` extensions.
    Plugins {
        #[command(subcommand)]
        action: PluginAction,
    },

    /// Start the standard MCP 2026-07-28 server wired directly to MiseKernelApp.
    Mcp {
        /// Transport mode: stdio or http.
        #[arg(long, default_value = "stdio")]
        transport: String,
        /// Bind socket address when `--transport http` is used (loopback recommended).
        #[arg(long, default_value = "127.0.0.1:8787")]
        bind: String,
        /// External AI Agent actor identifier evaluated by Mise's capability policy.
        #[arg(long, default_value = "mise-mcp-agent")]
        actor_id: String,
        /// Optional Bearer token enabling authenticated HTTP access.
        #[arg(long)]
        bearer_token: Option<String>,
        /// Seed built-in StarterPack if opening an empty store.
        #[arg(long)]
        seed_starter: bool,
    },
}

#[derive(Debug, Subcommand)]
enum SchemaAction {
    /// Export recipe.schema.json and bundle-manifest.v2.schema.json.
    Export {
        /// Optional target directory to write schema files into.
        #[arg(long, short)]
        out: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum PluginAction {
    /// List registered MisePlugins and their active extension points.
    List,
    /// Run a registered importer or tool plugin.
    Run {
        /// Plugin key or shorthand (e.g. `cooklikehoc`, `mise.official.cooklikehoc`, `cookbook_tools`).
        plugin_id: String,
        /// Source path for `mise.importer` plugins.
        #[arg(long)]
        source: Option<PathBuf>,
        /// Output path for `.mise` archives produced by importer plugins.
        #[arg(long, short)]
        out: Option<PathBuf>,
        /// Tool name for `mise.tool` plugins.
        #[arg(long)]
        tool: Option<String>,
        /// Optional JSON object passed as parameters to the plugin.
        #[arg(long)]
        input: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let data_dir = resolve_data_dir(cli.data_dir.as_deref());

    let code = match cli.command {
        Commands::Doctor => contracts::cmd_doctor(&data_dir).render(cli.json),
        Commands::Schema {
            action: SchemaAction::Export { out },
        } => contracts::cmd_schema_export(out.as_deref()).render(cli.json),
        Commands::Validate { path, kind } => contracts::cmd_validate(&path, &kind).render(cli.json),
        Commands::Pack {
            source,
            out,
            plugin,
            name,
            author,
            license,
        } => bundles::cmd_pack(
            &source,
            &out,
            &plugin,
            name.as_deref(),
            author.as_deref(),
            license.as_deref(),
        )
        .render(cli.json),
        Commands::Import { path, source_label } => {
            bundles::cmd_import(&data_dir, &path, source_label.as_deref()).render(cli.json)
        }
        Commands::Export {
            out,
            format,
            recipe_id,
            include_cook_logs,
        } => bundles::cmd_export(
            &data_dir,
            &out,
            &format,
            recipe_id.as_deref(),
            include_cook_logs,
        )
        .render(cli.json),
        Commands::Plugins {
            action: PluginAction::List,
        } => plugins::cmd_plugins_list(&data_dir).render(cli.json),
        Commands::Plugins {
            action:
                PluginAction::Run {
                    plugin_id,
                    source,
                    out,
                    tool,
                    input,
                },
        } => plugins::cmd_plugins_run(
            &data_dir,
            &plugin_id,
            source.as_deref(),
            out.as_deref(),
            tool.as_deref(),
            input.as_deref(),
        )
        .render(cli.json),
        Commands::Mcp {
            transport,
            bind,
            actor_id,
            bearer_token,
            seed_starter,
        } => match transport.as_str() {
            "stdio" => mcp::run_mcp_stdio(&data_dir, &actor_id, seed_starter),
            "http" => mcp::run_mcp_http(
                &data_dir,
                &bind,
                &actor_id,
                bearer_token.as_deref(),
                seed_starter,
            ),
            other => {
                eprintln!("mise-cli mcp: unsupported transport `{other}` (use `stdio` or `http`)");
                mise_cli::EXIT_USAGE
            }
        },
    };

    ExitCode::from(u8::try_from(code.clamp(0, 255)).unwrap_or(1))
}
