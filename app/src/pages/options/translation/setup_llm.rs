use crate::texts::{t, t_args};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use viewshot_core::pkginstall;
use viewshot_core::tr::llm::{self, find_binary};

pub const CLAUDE_INSTALLER: &str = "curl -fsSL https://claude.ai/install.sh | bash";
pub const GROK_INSTALLER: &str = "curl -fsSL https://x.ai/cli/install.sh | bash";
pub const OLLAMA_SCRIPT: &str = "curl -fsSL https://ollama.com/install.sh | sh";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub text: String,
    pub ok: bool,
    pub install: bool,
    pub reinstall: bool,
    pub login: bool,
    pub login_unknown: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Npm,
    Run(Vec<String>),
    Missing,
}

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

fn npm_prefix() -> PathBuf {
    home().join(".local")
}

fn npm_package(method: &str) -> Option<&'static str> {
    match method {
        llm::CLAUDE => Some("@anthropic-ai/claude-code"),
        llm::GEMINI => Some("@google/gemini-cli"),
        llm::CHATGPT => Some("@openai/codex"),
        _ => None,
    }
}

pub fn login_command(method: &str) -> &'static str {
    match method {
        llm::CLAUDE => "claude",
        llm::GEMINI => "gemini",
        llm::CHATGPT => "codex login",
        _ => "grok login",
    }
}

fn login_files(method: &str) -> &'static [&'static str] {
    match method {
        llm::CLAUDE => &[".claude/.credentials.json"],
        llm::GEMINI => &[".gemini/oauth_creds.json"],
        llm::CHATGPT => &[".codex/auth.json"],
        _ => &[],
    }
}

fn login_env(method: &str) -> &'static [&'static str] {
    match method {
        llm::CLAUDE => &["ANTHROPIC_API_KEY", "CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_AUTH_TOKEN"],
        llm::GEMINI => &["GEMINI_API_KEY", "GOOGLE_API_KEY"],
        llm::CHATGPT => &["OPENAI_API_KEY"],
        llm::GROK => &["XAI_API_KEY", "GROK_CODE_XAI_API_KEY"],
        _ => &[],
    }
}

fn gemini_auth_chosen(home: &Path) -> bool {
    let dir = home.join(".gemini");
    if std::fs::read_to_string(dir.join(".env")).is_ok_and(|t| t.contains("GEMINI_API_KEY")) {
        return true;
    }
    std::fs::read_to_string(dir.join("settings.json")).is_ok_and(|t| t.contains("selectedType") || t.contains("selectedAuthType"))
}

pub fn logged_in_at(method: &str, home: &Path) -> Option<bool> {
    if login_env(method).iter().any(|v| std::env::var_os(v).is_some_and(|x| !x.is_empty())) {
        return Some(true);
    }
    if login_files(method).iter().any(|f| home.join(f).is_file()) {
        return Some(true);
    }
    if method == llm::GEMINI && gemini_auth_chosen(home) {
        return Some(true);
    }
    if method == llm::CHATGPT || method == llm::GROK { None } else { Some(false) }
}

pub fn logged_in(method: &str) -> Option<bool> {
    logged_in_at(method, &home())
}

pub fn broken(method: &str) -> bool {
    let Some(exe) = llm::binary(method).and_then(find_binary) else { return false };
    let real = std::fs::canonicalize(&exe).unwrap_or(exe.clone());
    if !real.to_string_lossy().contains("node_modules") {
        return false;
    }
    !Command::new(&exe)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn has(binary: &str) -> bool {
    find_binary(binary).is_some()
}

pub fn needs_npm(method: &str) -> bool {
    !((method == llm::CLAUDE || method == llm::GROK) && has("curl"))
}

pub fn can_install(method: &str) -> bool {
    !needs_npm(method) || has("npm") || pkginstall::install_command("npm", None).is_some()
}

pub fn manual_install_command(method: &str) -> String {
    match method {
        llm::CLAUDE => CLAUDE_INSTALLER.into(),
        llm::GROK => GROK_INSTALLER.into(),
        m => format!("npm install -g --prefix ~/.local {}", npm_package(m).unwrap_or("")),
    }
}

fn bash(script: &str) -> Vec<String> {
    vec!["bash".into(), "-c".into(), script.into()]
}

pub fn install_steps(method: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    if needs_npm(method) && !has("npm") {
        steps.push(Step::Npm);
    }
    if method == llm::CLAUDE && has("curl") {
        let npm_claude = npm_prefix().join("lib/node_modules/@anthropic-ai/claude-code").is_dir();
        if let Some(npm) = find_binary("npm").filter(|_| npm_claude) {
            steps.push(Step::Run(vec![
                npm.to_string_lossy().into(),
                "uninstall".into(),
                "-g".into(),
                "--prefix".into(),
                npm_prefix().to_string_lossy().into(),
                "@anthropic-ai/claude-code".into(),
            ]));
        }
        steps.push(Step::Run(bash(CLAUDE_INSTALLER)));
        return steps;
    }
    if method == llm::GROK {
        steps.push(if has("curl") { Step::Run(bash(GROK_INSTALLER)) } else { Step::Missing });
        return steps;
    }
    steps.push(Step::Run(Vec::new()));
    steps
}

pub fn resolve(step: &Step, method: &str) -> Option<Vec<String>> {
    match step {
        Step::Npm => pkginstall::install_command("npm", None),
        Step::Run(argv) if argv.is_empty() => npm_install_command(method),
        Step::Run(argv) => Some(argv.clone()),
        Step::Missing => None,
    }
}

fn npm_install_command(method: &str) -> Option<Vec<String>> {
    let npm = find_binary("npm")?;
    let package = npm_package(method)?;
    Some(vec![
        npm.to_string_lossy().into(),
        "install".into(),
        "-g".into(),
        "--prefix".into(),
        npm_prefix().to_string_lossy().into(),
        "--include=optional".into(),
        "--ignore-scripts=false".into(),
        package.into(),
    ])
}

pub fn shown_command(argv: &[String]) -> String {
    if argv.len() > 2 && argv[0] == "bash" && argv[1] == "-c" {
        argv[2].clone()
    } else {
        argv[1..].join(" ")
    }
}

pub fn run_step(argv: &[String]) -> Result<(), String> {
    let out = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err.trim().lines().last().unwrap_or("").to_string())
}

pub fn login_argv(method: &str) -> Option<Vec<String>> {
    let mut parts = login_command(method).split_whitespace();
    let exe = find_binary(parts.next()?)?;
    Some(std::iter::once(exe.to_string_lossy().to_string()).chain(parts.map(String::from)).collect())
}

pub fn status(method: &str, lang: &str) -> Status {
    let cmd = llm::binary(method).unwrap_or("");
    let found = llm::installed(method);
    let is_broken = found && broken(method);
    let login = if found && !is_broken { logged_in(method) } else { Some(false) };
    let text = if is_broken {
        t_args("tr_llm_broken", lang, &[("cmd", cmd)])
    } else if found {
        let second = match login {
            Some(true) => t("tr_llm_logged_in", lang),
            None => t_args("tr_llm_login_unknown", lang, &[("cmd", login_command(method))]),
            Some(false) => t("tr_llm_not_logged_in", lang),
        };
        format!("{}\n{second}", t_args("tr_llm_found", lang, &[("cmd", cmd)]))
    } else {
        let mut text = t_args("tr_llm_missing", lang, &[("cmd", cmd), ("hint", &manual_install_command(method))]);
        if needs_npm(method) && !has("npm") {
            text.push('\n');
            text.push_str(&t_args("tr_npm_missing", lang, &[("cmd", &pkginstall::manual_command("npm", None))]));
        }
        text
    };
    Status {
        text,
        ok: found && !is_broken && login != Some(false),
        install: (!found || is_broken) && can_install(method),
        reinstall: is_broken,
        login: found && !is_broken && login != Some(true),
        login_unknown: login.is_none(),
    }
}

pub fn gpu_vendor(drm: &Path) -> &'static str {
    let mut found = Vec::new();
    if let Ok(rd) = std::fs::read_dir(drm) {
        for e in rd.flatten() {
            if !e.file_name().to_string_lossy().starts_with("card") {
                continue;
            }
            match std::fs::read_to_string(e.path().join("device/vendor")).map(|v| v.trim().to_lowercase()).as_deref() {
                Ok("0x10de") => found.push("nvidia"),
                Ok("0x1002") => found.push("amd"),
                _ => {}
            }
        }
    }
    if found.contains(&"nvidia") {
        "nvidia"
    } else if found.contains(&"amd") {
        "amd"
    } else {
        ""
    }
}

pub fn ollama_install_script(os_release: Option<&str>, vendor: &str) -> String {
    let ids = pkginstall::distro_ids(os_release);
    let arch = ids.iter().any(|i| ["arch", "cachyos", "endeavouros", "manjaro"].iter().any(|n| i.starts_with(n)));
    if !arch {
        return OLLAMA_SCRIPT.into();
    }
    let package = match vendor {
        "nvidia" => "ollama-cuda",
        "amd" => "ollama-rocm",
        _ => "ollama",
    };
    format!("sudo pacman -S --needed {package} && sudo systemctl enable --now ollama")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_detection() {
        let home = std::env::temp_dir().join(format!("vs-login-{}", std::process::id()));
        std::fs::create_dir_all(home.join(".gemini")).unwrap();
        assert_eq!(logged_in_at(llm::GROK, &home).filter(|_| std::env::var_os("XAI_API_KEY").is_none()), None);
        if std::env::var_os("GEMINI_API_KEY").is_none() && std::env::var_os("GOOGLE_API_KEY").is_none() {
            assert_eq!(logged_in_at(llm::GEMINI, &home), Some(false));
            std::fs::write(home.join(".gemini/settings.json"), r#"{"selectedAuthType":"x"}"#).unwrap();
            assert_eq!(logged_in_at(llm::GEMINI, &home), Some(true));
        }
        std::fs::remove_dir_all(&home).ok();
    }

    #[test]
    fn commands() {
        assert_eq!(manual_install_command(llm::GEMINI), "npm install -g --prefix ~/.local @google/gemini-cli");
        assert_eq!(manual_install_command(llm::CLAUDE), CLAUDE_INSTALLER);
        assert_eq!(shown_command(&bash("echo hi")), "echo hi");
        assert_eq!(shown_command(&["/usr/bin/npm".into(), "install".into(), "x".into()]), "install x");
        let arch = "ID=cachyos\nID_LIKE=arch\n";
        assert_eq!(ollama_install_script(Some(arch), "amd"), "sudo pacman -S --needed ollama-rocm && sudo systemctl enable --now ollama");
        assert_eq!(ollama_install_script(Some("ID=fedora\n"), "nvidia"), OLLAMA_SCRIPT);
        assert_eq!(gpu_vendor(Path::new("/nonexistent")), "");
        assert_eq!(login_command(llm::CHATGPT), "codex login");
    }
}
