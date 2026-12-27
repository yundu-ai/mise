//! Standard MCP `2026-07-28` stdio and Streamable HTTP `/mcp` server wired directly to `MiseKernelApp`.

use std::net::SocketAddr;
use std::path::Path;

use axum::Router;
use http::HeaderMap;
use ironside_core::agent::{Actor, ActorKind};
use ironside_kernel::KernelHandle;
use ironside_protocol::http::auth::{
    AuthError, HEADER_ACTOR_ID, HEADER_ACTOR_KIND, HttpActorAuthenticator, StaticTokenAuthenticator,
};
use ironside_protocol::http::{HttpGatewayConfig, HttpServerHandle, build_router};
use ironside_protocol::mcp::{McpServerAdapter, serve_stdio};

use crate::{EXIT_ERROR, EXIT_OK, open_cli_runtime};

/// Loopback-only HTTP authenticator allowing standard MCP `2026-07-28` clients to connect
/// locally as a constrained `ActorKind::Agent` (still subject to `RecipeDraft` / `Approval` guardrails).
#[derive(Debug, Clone)]
pub struct LoopbackAgentAuthenticator {
    default_actor_id: String,
}

impl LoopbackAgentAuthenticator {
    pub fn new(default_actor_id: impl Into<String>) -> Self {
        Self {
            default_actor_id: default_actor_id.into(),
        }
    }
}

impl HttpActorAuthenticator for LoopbackAgentAuthenticator {
    fn authenticate(&self, headers: &HeaderMap) -> Result<Actor, AuthError> {
        if let (Some(kind_h), Some(id_h)) =
            (headers.get(HEADER_ACTOR_KIND), headers.get(HEADER_ACTOR_ID))
        {
            let kind_str = kind_h
                .to_str()
                .map_err(|_| AuthError::InvalidCredentials("invalid actor kind header".into()))?
                .trim()
                .to_ascii_lowercase();
            let id_str = id_h
                .to_str()
                .map_err(|_| AuthError::InvalidCredentials("invalid actor id header".into()))?
                .trim();
            if id_str.is_empty() {
                return Err(AuthError::InvalidCredentials(
                    "actor id header must not be empty".into(),
                ));
            }
            let kind = match kind_str.as_str() {
                "agent" => ActorKind::Agent,
                "human" => ActorKind::Human,
                "plugin" => ActorKind::Plugin,
                "system" => ActorKind::System,
                other => {
                    return Err(AuthError::InvalidCredentials(format!(
                        "unsupported actor kind `{other}`"
                    )));
                }
            };
            return Ok(match kind {
                ActorKind::Agent => Actor::agent(id_str),
                ActorKind::Human => Actor::human(id_str),
                ActorKind::Plugin => Actor::plugin(id_str),
                ActorKind::System => Actor::system(id_str),
            });
        }
        Ok(Actor::agent(self.default_actor_id.clone()))
    }

    fn is_loopback_only(&self) -> bool {
        true
    }

    fn is_configured_for_remote(&self) -> bool {
        false
    }
}

/// Builds a live `axum::Router` serving Streamable HTTP MCP `2026-07-28` at `/mcp`,
/// wired to real SQLite `MiseKernelApp` with `RecipeDraft` / `Approval` guardrails.
pub fn build_mcp_http_router(
    data_dir: &Path,
    actor_id: &str,
    bearer_token: Option<&str>,
    seed_starter: bool,
) -> Result<(Router, KernelHandle), String> {
    let (kernel, _host) = open_cli_runtime(data_dir, seed_starter).map_err(|e| e.to_string())?;
    let handle = KernelHandle::spawn(kernel);
    let config = build_http_config(actor_id, bearer_token);
    let router = build_router(handle.clone(), config);
    Ok((router, handle))
}

fn build_http_config(actor_id: &str, bearer_token: Option<&str>) -> HttpGatewayConfig {
    match bearer_token.filter(|t| !t.trim().is_empty()) {
        Some(token) => HttpGatewayConfig::new().with_authenticator(
            StaticTokenAuthenticator::new().with_token(token, Actor::agent(actor_id)),
        ),
        None => {
            HttpGatewayConfig::new().with_authenticator(LoopbackAgentAuthenticator::new(actor_id))
        }
    }
}

/// Runs the MCP `2026-07-28` server over stdio (newline-delimited JSON-RPC 2.0).
pub fn run_mcp_stdio(data_dir: &Path, actor_id: &str, seed_starter: bool) -> i32 {
    let (kernel, _host) = match open_cli_runtime(data_dir, seed_starter) {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("mise-cli mcp: failed to open runtime: {err}");
            return EXIT_ERROR;
        }
    };
    let handle = KernelHandle::spawn(kernel);
    let mut adapter = McpServerAdapter::new(handle, Actor::agent(actor_id));
    if let Err(err) = serve_stdio(&mut adapter) {
        eprintln!("mise-cli mcp (stdio): {err}");
        return EXIT_ERROR;
    }
    EXIT_OK
}

/// Runs the MCP `2026-07-28` Streamable HTTP server bound to `bind_addr` serving `/mcp`.
pub fn run_mcp_http(
    data_dir: &Path,
    bind_addr: &str,
    actor_id: &str,
    bearer_token: Option<&str>,
    seed_starter: bool,
) -> i32 {
    let addr: SocketAddr = match bind_addr.parse() {
        Ok(a) => a,
        Err(err) => {
            eprintln!("mise-cli mcp: invalid bind address `{bind_addr}`: {err}");
            return crate::EXIT_USAGE;
        }
    };
    let (kernel, _host) = match open_cli_runtime(data_dir, seed_starter) {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("mise-cli mcp: failed to open runtime: {err}");
            return EXIT_ERROR;
        }
    };
    let handle = KernelHandle::spawn(kernel);
    let config = build_http_config(actor_id, bearer_token);
    let server = match HttpServerHandle::spawn_background(addr, handle, config) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("mise-cli mcp (http): failed to start server on {addr}: {err}");
            return EXIT_ERROR;
        }
    };
    eprintln!(
        "mise-cli mcp listening on http://{}/mcp (MCP 2026-07-28, actor=agent:{actor_id})",
        server.local_addr()
    );
    // Block cleanly until process receives Ctrl-C / SIGTERM.
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(err) => {
            eprintln!("mise-cli mcp: runtime init failed: {err}");
            return EXIT_ERROR;
        }
    };
    rt.block_on(async {
        let _ = tokio::signal::ctrl_c().await;
    });
    let _ = server.shutdown();
    EXIT_OK
}
