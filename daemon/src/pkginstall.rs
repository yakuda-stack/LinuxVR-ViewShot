use crate::convert::which;
use std::path::Path;

pub struct Manager {
    pub ids: &'static [&'static str],
    pub binary: &'static str,
    pub install: &'static [&'static str],
    pub short: &'static str,
}

pub const MANAGERS: [Manager; 4] = [
    Manager {
        ids: &["arch", "cachyos", "endeavouros", "manjaro"],
        binary: "pacman",
        install: &["-S", "--needed", "--noconfirm"],
        short: "pacman -S",
    },
    Manager {
        ids: &["fedora", "nobara", "bazzite", "rhel"],
        binary: "dnf",
        install: &["install", "-y"],
        short: "dnf install",
    },
    Manager {
        ids: &["debian", "ubuntu", "linuxmint", "pop"],
        binary: "apt-get",
        install: &["install", "-y"],
        short: "apt install",
    },
    Manager {
        ids: &["opensuse", "suse"],
        binary: "zypper",
        install: &["--non-interactive", "install"],
        short: "zypper install",
    },
];

pub const NAMES: [(&str, &str, &str); 5] = [
    ("dnf", "npm", "nodejs-npm"),
    ("dnf", "python-jeepney", "python3-jeepney"),
    ("apt-get", "python-jeepney", "python3-jeepney"),
    ("zypper", "python-jeepney", "python3-jeepney"),
    ("apt-get", "spectacle", "kde-spectacle"),
];

fn os_release_text(os_release: Option<&str>) -> Option<String> {
    match os_release {
        Some(text) => Some(text.to_string()),
        None => std::fs::read_to_string("/etc/os-release").ok(),
    }
}

pub fn distro_ids(os_release: Option<&str>) -> Vec<String> {
    let Some(text) = os_release_text(os_release) else { return Vec::new() };
    let mut ids = Vec::new();
    for line in text.lines() {
        let (key, value) = line.split_once('=').unwrap_or((line, ""));
        if key == "ID" || key == "ID_LIKE" {
            ids.extend(value.trim().trim_matches('"').to_lowercase().split_whitespace().map(String::from));
        }
    }
    ids
}

pub fn manager(os_release: Option<&str>) -> Option<&'static Manager> {
    let ids = distro_ids(os_release);
    MANAGERS
        .iter()
        .find(|m| ids.iter().any(|id| m.ids.iter().any(|n| id.starts_with(n))))
        .or_else(|| MANAGERS.iter().find(|m| which(m.binary).is_some()))
}

pub fn package_name(binary: &str, package: &str) -> String {
    NAMES.iter().find(|(b, p, _)| *b == binary && *p == package).map(|n| n.2).unwrap_or(package).to_string()
}

pub fn is_arch(os_release: Option<&str>) -> bool {
    manager(os_release).is_some_and(|m| m.binary == "pacman")
}

fn ostree() -> bool {
    Path::new("/run/ostree-booted").exists()
}

pub fn manual_command(package: &str, os_release: Option<&str>) -> String {
    if os_release.is_none() && ostree() {
        return format!("rpm-ostree install {package}   (+ Neustart / reboot)");
    }
    match manager(os_release) {
        None => package.to_string(),
        Some(m) => format!("sudo {} {}", m.short, package_name(m.binary, package)),
    }
}

pub fn install_command(package: &str, os_release: Option<&str>) -> Option<Vec<String>> {
    let pkexec = which("pkexec")?;
    if ostree() {
        return None;
    }
    let m = manager(os_release)?;
    let exe = which(m.binary)?;
    let mut cmd = vec![pkexec.to_string_lossy().into_owned(), exe.to_string_lossy().into_owned()];
    cmd.extend(m.install.iter().map(|a| a.to_string()));
    cmd.push(package_name(m.binary, package));
    Some(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CACHY: &str = "NAME=\"CachyOS Linux\"\nID=cachyos\nID_LIKE=arch\n";
    const NOBARA: &str = "ID=nobara\nID_LIKE=\"rhel centos fedora\"\n";
    const MINT: &str = "ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n";
    const SUSE: &str = "ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n";

    #[test]
    fn distros_and_commands() {
        assert_eq!(distro_ids(Some(NOBARA)), vec!["nobara", "rhel", "centos", "fedora"]);
        assert!(is_arch(Some(CACHY)) && !is_arch(Some(NOBARA)));
        assert_eq!(manager(Some(MINT)).unwrap().binary, "apt-get");
        assert_eq!(manager(Some(SUSE)).unwrap().binary, "zypper");
        assert_eq!(manual_command("wl-clipboard", Some(CACHY)), "sudo pacman -S wl-clipboard");
        assert_eq!(manual_command("python-jeepney", Some(NOBARA)), "sudo dnf install python3-jeepney");
        assert_eq!(manual_command("spectacle", Some(MINT)), "sudo apt install kde-spectacle");
        assert_eq!(package_name("pacman", "npm"), "npm");
    }
}
