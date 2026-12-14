//! `bn gui` — open the bones-ui desktop app.
//!
//! bones-ui is a separate crate (`cargo install bones-ui`). This command finds
//! it on `PATH` and starts it in the background on the current project, so the
//! terminal stays free. When it is not installed, it says how to install it.

use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use clap::Args;
use serde::Serialize;

use crate::output::{CliError, OutputMode, render, render_error};

/// The desktop app's executable name.
const GUI_BIN: &str = "bones-ui";

/// Arguments for `bn gui`.
#[derive(Args, Debug)]
pub struct GuiArgs {
    /// Run bones-ui in the foreground and wait for it to exit.
    #[arg(long)]
    pub wait: bool,

    /// Extra options for bones-ui, after `--` (for example `-- --dark`).
    #[arg(last = true)]
    pub gui_args: Vec<String>,
}

#[derive(Debug, Serialize)]
struct GuiLaunched {
    launched: &'static str,
    pid: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    project: Option<String>,
}

/// Start bones-ui on `project_root`, or on its own choice of project when
/// there is none (it reopens the most recent one or shows a welcome screen).
pub fn run_gui(
    args: &GuiArgs,
    output: OutputMode,
    project_root: Option<&Path>,
) -> anyhow::Result<()> {
    let mut command = build_command(GUI_BIN, args, project_root);
    if args.wait {
        let status = match command.status() {
            Ok(status) => status,
            Err(err) => return not_launched(output, &err),
        };
        if !status.success() {
            anyhow::bail!("bones-ui exited with {status}");
        }
        return Ok(());
    }

    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach(&mut command);
    let child = match command.spawn() {
        Ok(child) => child,
        Err(err) => return not_launched(output, &err),
    };
    let launched = GuiLaunched {
        launched: GUI_BIN,
        pid: child.id(),
        project: project_root.map(|p| p.display().to_string()),
    };
    render(output, &launched, |l, out: &mut dyn Write| {
        match &l.project {
            Some(project) => writeln!(out, "Opened bones-ui on {project}"),
            None => writeln!(out, "Opened bones-ui"),
        }
    })
}

fn build_command(bin: &str, args: &GuiArgs, project_root: Option<&Path>) -> Command {
    let mut command = Command::new(bin);
    if let Some(root) = project_root {
        command.arg(root);
    }
    command.args(&args.gui_args);
    command
}

/// Keep the app running when the terminal that started it sends Ctrl+C or
/// closes.
fn detach(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
}

fn not_launched(output: OutputMode, err: &io::Error) -> anyhow::Result<()> {
    let error = if err.kind() == io::ErrorKind::NotFound {
        CliError::with_details(
            "bones-ui is not installed",
            "install the desktop app with `cargo install bones-ui`, then run `bn gui` again",
            "gui_not_installed",
        )
    } else {
        CliError::with_details(
            format!("could not start bones-ui: {err}"),
            "check that `bones-ui` on your PATH runs",
            "gui_launch_failed",
        )
    };
    render_error(output, &error)?;
    anyhow::bail!("{}", error.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(wait: bool, gui_args: &[&str]) -> GuiArgs {
        GuiArgs {
            wait,
            gui_args: gui_args.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    #[test]
    fn passes_the_project_then_extra_args() {
        let command = build_command(GUI_BIN, &args(false, &["--dark"]), Some(Path::new("/p")));
        let argv: Vec<_> = command.get_args().collect();
        assert_eq!(argv, ["/p", "--dark"]);
    }

    #[test]
    fn without_a_project_passes_only_extra_args() {
        let command = build_command(GUI_BIN, &args(false, &[]), None);
        assert_eq!(command.get_args().count(), 0);
    }

    #[test]
    fn missing_binary_reports_how_to_install() {
        let err = io::Error::from(io::ErrorKind::NotFound);
        let result = not_launched(OutputMode::Json, &err);
        assert!(result.unwrap_err().to_string().contains("not installed"));
    }

    #[test]
    fn missing_binary_is_not_found_on_spawn() {
        let err = build_command("bones-ui-does-not-exist-3psd", &args(true, &[]), None)
            .status()
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }
}
