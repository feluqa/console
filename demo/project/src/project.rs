use ::feluqa::console::{CommandContext, CommandResult};
use ::std::borrow::ToOwned;
use ::std::convert::From;
use ::std::format;
use ::std::option::Option::{None, Some};
use ::std::path::PathBuf;
use ::std::process::Command;
use ::std::result::Result::{Err, Ok};
use ::std::string::ToString;

/// Dispatch a selected command to the existing project management script.
pub fn run(name: &str, context: &CommandContext<'_>) -> CommandResult {
    let root = match ::std::env::var_os("PROJECT_ROOT") {
        Some(path) => PathBuf::from(path),
        None => ::std::env::current_dir().map_err(|error| error.to_string())?,
    };
    let script = root.join("project.sh");
    if !script.is_file() {
        return Err(
            "Run inside the project root or set PROJECT_ROOT.".to_owned()
        );
    }
    let status = Command::new("bash")
        .arg(script)
        .arg(name)
        .args(context.arguments())
        .current_dir(root)
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Project command `{name}` failed: {status}"))
    }
}
