use std::{
    env, fs,
    io::{BufRead, BufReader},
    os::unix::net::UnixStream,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

const BAR: &str = "v.bar";
const RETRY: Duration = Duration::from_secs(1);
const NOTIFY_DELAY: Duration = Duration::from_millis(50);

fn main() {
    let Some(path) = socket_path() else {
        return;
    };

    // the old one sometimes disconnected for no reason and I have no idea why so uh
    loop {
        if let Ok(stream) = UnixStream::connect(&path) {
            read_events(stream);
        }
        thread::sleep(RETRY);
    }
}

fn socket_path() -> Option<PathBuf> {
    let runtime = env::var_os("XDG_RUNTIME_DIR")?;
    let signature = env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    Some(
        PathBuf::from(runtime)
            .join("hypr")
            .join(signature)
            .join(".socket2.sock"),
    )
}

fn read_events(stream: UnixStream) {
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    let mut bar_open = false;

    loop {
        line.clear();
        let Ok(read) = reader.read_until(b'\n', &mut line) else {
            return;
        };
        if read == 0 {
            return;
        }

        let line = String::from_utf8_lossy(&line);
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let Some((event, args)) = line.split_once(">>") else {
            continue;
        };

        match (event, args) {
            ("openlayer", BAR) => {
                bar_open = true;
                close_notifications();
            }
            ("closelayer", BAR) => bar_open = false,
            ("workspacev2", _) if !bar_open => {
                if let Some(name) = workspace_name(args) {
                    notify(name);
                }
            }
            ("custom", "clock") if !bar_open => {
                if let Some(time) = current_time() {
                    notify(&time);
                }
            }
            ("custom", "battery") if !bar_open => {
                if let Some(capacity) = battery_capacity() {
                    notify(&format!("{capacity}%"));
                }
            }
            _ => {}
        }
    }
}

fn workspace_name(args: &str) -> Option<&str> {
    let name = args
        .split_once(',')
        .map_or(args, |(_, name)| name)
        .trim();
    (!name.is_empty()).then_some(name)
}

fn current_time() -> Option<String> {
    let output = Command::new("date")
        .arg("+%H:%M")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let time = String::from_utf8(output.stdout).ok()?;
    let time = time.trim();
    (!time.is_empty()).then(|| time.to_owned())
}

fn battery_capacity() -> Option<u32> {
    fs::read_to_string("/sys/class/power_supply/BAT0/capacity")
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn notify(message: &str) {
    close_notifications();
    thread::sleep(NOTIFY_DELAY);
    run_quietly("notify-send", &["--", message]);
}

fn close_notifications() {
    run_quietly("dunstctl", &["close-all"]);
}

fn run_quietly(program: &str, args: &[&str]) {
    let _ = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
