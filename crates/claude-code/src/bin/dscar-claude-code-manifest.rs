//! `dscar-claude-code-manifest`: prints the manifests dsc discovers
//! `dscar-claude-code`'s types by, apart from `dscar-claude-code` so the
//! schema generation stays out of the binary dsc runs.

use dscar_claude_code::live::Live;
use dscar_claude_code::marketplace::resource::Marketplace;
use dscar_claude_code::mcp_server::resource::McpServer;
use dscar_claude_code::plugin::resource::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-claude-code"; Marketplace<Live>, Plugin<Live>, McpServer<Live>)
}
