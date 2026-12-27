//! Subcommand implementations and uniform JSON / human output formatting for `mise-cli`.

pub mod bundles;
pub mod contracts;
pub mod mcp;
pub mod plugins;

use serde_json::{Value, json};

use crate::EXIT_OK;

/// Structured outcome emitted cleanly to stdout (`--json`) or human-readable lines + exit code.
#[derive(Debug)]
pub struct CmdResult {
    pub exit_code: i32,
    pub command: String,
    pub ok: bool,
    pub data: Value,
    pub human_lines: Vec<String>,
    pub error: Option<String>,
}

impl CmdResult {
    pub fn ok(command: impl Into<String>, data: Value, human_lines: Vec<String>) -> Self {
        Self {
            exit_code: EXIT_OK,
            command: command.into(),
            ok: true,
            data,
            human_lines,
            error: None,
        }
    }

    pub fn fail(
        command: impl Into<String>,
        exit_code: i32,
        message: impl Into<String>,
        data: Value,
    ) -> Self {
        Self {
            exit_code,
            command: command.into(),
            ok: false,
            data,
            human_lines: Vec::new(),
            error: Some(message.into()),
        }
    }

    pub fn render(&self, as_json: bool) -> i32 {
        if as_json {
            let envelope = if self.ok {
                json!({
                    "ok": true,
                    "command": self.command,
                    "version": env!("CARGO_PKG_VERSION"),
                    "data": self.data,
                })
            } else {
                json!({
                    "ok": false,
                    "command": self.command,
                    "version": env!("CARGO_PKG_VERSION"),
                    "error": self.error,
                    "data": self.data,
                })
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| "{}".into())
            );
        } else if self.ok {
            for line in &self.human_lines {
                println!("{line}");
            }
        } else if let Some(ref err) = self.error {
            eprintln!("error [{}]: {err}", self.command);
        }
        self.exit_code
    }
}
