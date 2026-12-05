use std::{env, fs, process::Command};

// from some random fastfetch config repo probably idk tbh
const NIX: [&str; 7] = [
    "  ▗▄   ▗▄ ▄▖    ",
    " ▄▄🬸█▄▄▄🬸█▛ ▃   ",
    "   ▟▛    ▜▃▟🬕   ",
    "🬋🬋🬫█      █🬛🬋🬋  ",
    " 🬷▛🮃▙    ▟▛     ",
    " 🮃 ▟█🬴▀▀▀█🬴▀▀   ",
    "  ▝▀ ▀▘   ▀▘    ",
];

// from: https://asciiart.website/art/2093
const TUX: [&str; 7] = [
    "    .--.",
    "   |o_o |",
    "   |:_/ |",
    "  //   \\ \\",
    " (|     | )",
    "/'\\_   _/`\\",
    "\\___)=(___/",
];

fn sh(cmd: &str) -> String {
    Command::new("sh")
        .args(["-c", cmd])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim_end().to_string())
        .unwrap_or_default()
}

fn os_field(release: &str, key: &str) -> String {
    release
        .lines()
        .find_map(|line| {
            let value = line.strip_prefix(key)?.strip_prefix('=')?;
            Some(value.trim_matches('"').to_owned())
        })
        .unwrap_or_default()
}

fn memory() -> String {
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total: u64 = 0;
    let mut available: u64 = 0;

    for line in meminfo.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("MemTotal:") => total = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            Some("MemAvailable:") => {
                available = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0)
            }
            _ => {}
        }
    }

    format!(
        "{}M / {}M",
        total.saturating_sub(available) / 1024,
        total / 1024
    )
}

fn main() {
    let user = env::var("USER").unwrap_or_default();
    let host = fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    let host = host.trim();
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let os = os_field(&release, "ID");
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    let kernel = kernel.trim();
    let wm = ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION"]
        .iter()
        .find_map(|key| env::var(key).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "unknown".to_owned());

    let nix = os == "nixos";
    let (logo, color) = if nix { (&NIX, 34) } else { (&TUX, 33) };
    let row = |k: &str, v: &str| format!("\x1b[1;32m{k}\x1b[0m: {v}");

    let info = [
        format!("\x1b[1;36m{user}\x1b[1;37m@\x1b[1;36m{host}\x1b[0m"),
        format!(
            "\x1b[1;36m{}\x1b[0m",
            "-".repeat(user.chars().count() + host.chars().count() + 1)
        ),
        row("OS", &os_field(&release, "PRETTY_NAME")),
        row("Kernel", kernel),
        row("Memory", &memory()),
        row(
            "Packages",
            &sh("if [ -e /run/current-system/sw ]; then nix-store -q --requisites /run/current-system/sw | wc -l; elif command -v pacman >/dev/null; then pacman -Qq | wc -l; else dpkg-query -f '.\\n' -W 2>/dev/null | wc -l; fi"),
        ),
        row("Disk", &sh("df -h / | awk 'NR==2{print $3 \" / \" $2}'")),
        row("WM/DE", &wm),
    ];

    for i in 0..logo.len().max(info.len()) {
        let art = logo
            .get(i)
            .copied()
            .unwrap_or("")
            .chars()
            .take(15)
            .collect::<String>();
        let text = info.get(i).map(String::as_str).unwrap_or("");
        println!("\x1b[1;{color}m{art:<15}\x1b[0m{text}");
    }
}
