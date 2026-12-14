use crate::convert::which;
use std::process::{Command, Stdio};

pub const TERMINALS: [(&str, &[&str]); 11] = [
    ("konsole", &["-e"]),
    ("ptyxis", &["-x"]),
    ("gnome-terminal", &["--"]),
    ("kgx", &["-e"]),
    ("xfce4-terminal", &["-x"]),
    ("alacritty", &["-e"]),
    ("kitty", &[]),
    ("foot", &[]),
    ("wezterm", &["start", "--"]),
    ("x-terminal-emulator", &["-e"]),
    ("xterm", &["-e"]),
];

pub fn find() -> Option<&'static str> {
    TERMINALS.iter().map(|t| t.0).find(|name| which(name).is_some())
}

pub fn quote(word: &str) -> String {
    let safe = !word.is_empty()
        && word.chars().all(|c| c.is_ascii_alphanumeric() || "@%+=:,./-_".contains(c));
    if safe {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', "'\"'\"'"))
    }
}

pub fn join(argv: &[String]) -> String {
    argv.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ")
}

pub fn command_for(name: &str, argv: &[String], pause_text: &str) -> Vec<String> {
    let script = format!("{}; echo; read -r -p {} _", join(argv), quote(pause_text));
    let shell = vec!["bash".to_string(), "-c".to_string(), script];
    let args = TERMINALS.iter().find(|t| t.0 == name).map(|t| t.1).unwrap_or(&[]);
    let mut cmd = vec![name.to_string()];
    cmd.extend(args.iter().map(|a| a.to_string()));
    if name == "ptyxis" {
        cmd.push(join(&shell));
    } else {
        cmd.extend(shell);
    }
    cmd
}

pub fn command(argv: &[String], pause_text: &str) -> Option<Vec<String>> {
    find().map(|name| command_for(name, argv, pause_text))
}

pub fn run(argv: &[String], pause_text: &str) -> bool {
    let Some(cmd) = command(argv, pause_text) else { return false };
    let home = dirs::home_dir().unwrap_or_else(|| "/".into());
    let mut child = Command::new(&cmd[0]);
    child.args(&cmd[1..]).current_dir(home).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    unsafe {
        use std::os::unix::process::CommandExt;
        child.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    child.spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_and_commands_like_python() {
        assert_eq!(quote("abc"), "abc");
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), "'it'\"'\"'s'");
        assert_eq!(quote(""), "''");
        assert_eq!(quote("Grüße"), "'Grüße'");
        let argv = vec!["claude".to_string(), "login".to_string()];
        assert_eq!(
            command_for("konsole", &argv, "Enter …"),
            vec!["konsole", "-e", "bash", "-c", "claude login; echo; read -r -p 'Enter …' _"]
        );
        assert_eq!(
            command_for("ptyxis", &argv, "Enter"),
            vec!["ptyxis", "-x", "bash -c 'claude login; echo; read -r -p Enter _'"]
        );
        assert_eq!(command_for("kitty", &argv, "x")[..3], ["kitty", "bash", "-c"]);
    }
}
