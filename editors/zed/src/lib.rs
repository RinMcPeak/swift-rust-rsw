/*
 Tells Zed how to start rsw-lsp, the language server for .rsw files.

 The server is a program of its own, installed with `cargo install --path lsp`
 from the repository. This extension only looks for it on the PATH of the
 project that is open, and says so if it is not there.
*/

use zed_extension_api::{self as zed, LanguageServerId, Result};

const SERVER: &str = "rsw-lsp";

struct RswExtension;

impl zed::Extension for RswExtension {
    fn new() -> Self {
        RswExtension
    }

    /*
     The server is started with the project's own shell environment, because it
     runs the build tool, and the build tool has to find cargo, swiftc and
     python3 the way a terminal in that project would.
    */
    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let command = worktree.which(SERVER).ok_or_else(|| {
            format!("{SERVER} is not on your PATH. Install it with `cargo install --path lsp` from the swift-rust-rsw repository.")
        })?;
        Ok(zed::Command { command, args: Vec::new(), env: worktree.shell_env() })
    }
}

zed::register_extension!(RswExtension);
