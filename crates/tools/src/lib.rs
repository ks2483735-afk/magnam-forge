// Tool runtime placeholder for M0+.
// Shell commands, file edits, git operations — all approval-gated.
pub mod shell;
pub mod files;
pub mod git;

pub fn tool_names() -> Vec<&'static str> {
    vec!["shell.read", "shell.exec", "file.read", "file.write", "git.status", "git.diff"]
}
