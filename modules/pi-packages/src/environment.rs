//! The environment a build runs in, and a program run in it: git and
//! pnpm see who and where the account is and nothing a shell left set.

use std::path::Path;
use std::process::Command;

use crate::config::Config;

/// The variables a build keeps from the environment it was started in:
/// who and where the account is, and how TLS is trusted. Everything else,
/// a shell's pnpm settings above all, is left out.
const KEPT: [&str; 12] = [
    "HOME",
    "USER",
    "LANG",
    "TMPDIR",
    "SSL_CERT_FILE",
    "NIX_SSL_CERT_FILE",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "XDG_RUNTIME_DIR",
    "GIT_SSH_COMMAND",
];

/// The environment a build runs in.
#[must_use]
pub fn build_env(config: &Config) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = KEPT
        .iter()
        .filter(|name| !config.env.iter().any(|(key, _)| key == *name))
        .filter_map(|name| {
            std::env::var(name)
                .ok()
                .map(|value| ((*name).to_owned(), value))
        })
        .collect();
    env.extend(config.env.iter().filter(|(key, _)| key != "PATH").cloned());
    let path = std::env::join_paths(&config.path)
        .map_or_default(|path| path.to_string_lossy().into_owned());
    env.push(("PATH".to_owned(), path));
    env
}

/// Run a program in the build's environment and say what it printed.
///
/// # Errors
///
/// Says the program, its first word and what it said as it failed.
pub fn run(
    program: &Path,
    args: &[&str],
    cwd: &Path,
    env: &[(String, String)],
) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .envs(env.iter().map(|(key, value)| (key, value)))
        .output()
        .map_err(|error| format!("{}: {error}", program.display()))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
    }
    // pnpm says why on stdout, git on stderr; an error line is the why,
    // or else the last thing said.
    let said = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let lines = || said.lines().map(str::trim).filter(|line| !line.is_empty());
    let last = lines()
        .find(|line| line.contains("ERR_") || line.starts_with("fatal:"))
        .or_else(|| lines().next_back())
        .unwrap_or("it said nothing");
    let name = program.file_name().map_or_else(
        || program.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    Err(format!(
        "{name} {} failed: {}",
        args.first().unwrap_or(&""),
        last.trim()
    ))
}
