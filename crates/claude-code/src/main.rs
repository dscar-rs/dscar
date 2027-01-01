//! `dscar-claude-code`: the binary dsc runs for the Claude Code resources.

use dscar_claude_code::live::Live;
use dscar_claude_code::marketplace::resource::Marketplace;
use dscar_claude_code::mcp_server::resource::McpServer;
use dscar_claude_code::plugin::resource::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::run!(
        dscar_resource::render_chain;
        &Marketplace::new(Live),
        &Plugin::new(Live),
        &McpServer::new(Live),
    )
}
