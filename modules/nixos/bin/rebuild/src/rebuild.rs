// small utility for, uh, not seeing the output of nixos-rebuild. mostly because I'm too lazy to fix
// eval warnings, and I do not like looking at them.
// also rust looks cool in the language overview on github
use std::{
    env,
    fs::{self, File},
    io::{self, IsTerminal, Read, Write},
    process::{self, Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const LOG: &str = "/tmp/last_nix_rebuild.log";
const TIOCGWINSZ: u64 = 0x5413;
const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

const MESSAGES: &[&str] = &[
    "rebuilding... (๑•̀ㅂ•́)و✧",
    "hiding eval warnings... (・ω・)",
    "asking nix nicely... (｡•̀ᴗ-)✧",
    "petting cats... (=^･ω･^=)",
    "fetching half of cache.nixos.org... (￣▽￣)ノ",
    "taking a long time because your config is ass... (￣▽￣;)",
    "nix eval says no... (╥﹏╥)",
    "searching for a package that doesn't exist... (・_・;)",
    "the machine spirit demands another reboot... (｀・ω・´)",
    "the flake is not flaking... (´･ω･`)",
    "consulting the wonderful scrolls of the nix manual... (・ω・)ノ",
    "sacrificing you to the nix gods... (￣▽￣)ノ",
    "consulting the manual... (｀・ω・´)",
    "larping touhou... (◕‿◕✿)",
    "touching grass (deferred)... (˘ω˘)",
    "pretending this is reproducible... (￢‿￢)",
    ":3ing... :3",
    "eating your resources... (๑´ڡ`๑)",
    "I ask of you: are you my master? (｡•̀ᴗ-)✧",
];

// there's a crate for this but i don't wanna do that so
#[repr(C)]
struct WinSize {
    rows: u16,
    cols: u16,
    x_pixel: u16,
    y_pixel: u16,
}

unsafe extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}

struct LogTail {
    file: File,
    buf: Vec<u8>,
    last: String,
}

impl LogTail {
    fn new() -> io::Result<Self> {
        Ok(Self {
            file: File::open(LOG)?,
            buf: Vec::new(),
            last: "starting... (˘ω˘)".into(),
        })
    }

    fn poll(&mut self) -> &str {
        let _ = self.file.read_to_end(&mut self.buf);

        if let Some(pos) = self.buf.iter().rposition(|&b| b == b'\n' || b == b'\r') {
            let new_last = {
                let text = String::from_utf8_lossy(&self.buf[..=pos]);
                text.split(|c: char| c == '\n' || c == '\r')
                    .rev()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
                    .map(|line| strip_ansi(line).replace('\t', " "))
            };
            if let Some(line) = new_last {
                self.last = line;
            }
            self.buf.drain(..=pos);
        }

        if self.buf.len() > 64 * 1024 {
            self.buf.clear();
        }

        &self.last
    }
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn term_cols() -> usize {
    let mut ws = WinSize {
        rows: 0,
        cols: 0,
        x_pixel: 0,
        y_pixel: 0,
    };
    let ok = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut WinSize) } == 0;
    if ok && ws.cols > 0 {
        ws.cols as usize
    } else {
        80
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        let keep = max.saturating_sub(3);
        format!("{}...", s.chars().take(keep).collect::<String>())
    }
}

fn status_line(spinner: &str, message: &str, log_line: &str, cols: usize) -> String {
    let width = cols.saturating_sub(1);
    let prefix_plain = format!("[ {spinner} ] {message} (");
    let log_budget = width.saturating_sub(prefix_plain.chars().count() + 1);

    if log_budget < 4 {
        return truncate(&format!("[ {spinner} ] {message}"), width);
    }

    format!(
        "[\x1b[32m {spinner} \x1b[0m] {message} \x1b[2m({})\x1b[0m",
        truncate(log_line, log_budget)
    )
}

fn random_message() -> &'static str {
    let index = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize % MESSAGES.len())
        .unwrap_or(0);
    MESSAGES[index]
}

fn wait_with_spinner(child: &mut Child, tail: &mut LogTail) -> io::Result<ExitStatus> {
    let interactive = io::stdout().is_terminal();
    let mut message = random_message();
    let mut tick = 0usize;

    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }

        let log_line = tail.poll();

        if tick % 50 == 49 {
            message = random_message();
        }

        if interactive {
            let spinner = SPINNER_FRAMES[tick % SPINNER_FRAMES.len()];
            print!(
                "\r\x1b[2K{}",
                status_line(spinner, message, log_line, term_cols())
            );
            io::stdout().flush().ok();
        }

        thread::sleep(Duration::from_millis(200));
        tick += 1;
    };

    if interactive {
        print!("\r\x1b[2K");
        io::stdout().flush().ok();
    }

    Ok(status)
}

fn report_failure(status: ExitStatus) -> ! {
    let log = fs::read_to_string(LOG).unwrap_or_else(|_| "could not read log file".into());
    let reason = match status.code() {
        Some(code) => format!("exit code {code}"),
        None => "killed by signal".to_owned(),
    };

    eprintln!("\x1b[31m󰅖\x1b[0m system rebuild failed ({reason}) (╥﹏╥). Log at {LOG}:");
    eprintln!("{log}");
    process::exit(status.code().unwrap_or(1));
}

fn main() {
    let log_file = File::create(LOG).unwrap_or_else(|e| {
        eprintln!("failed to create log file: {e} (╥﹏╥)");
        process::exit(1);
    });
    let err_log = log_file.try_clone().unwrap_or_else(|e| {
        eprintln!("failed to clone log file: {e} (╥﹏╥)");
        process::exit(1);
    });
    let mut tail = LogTail::new().unwrap_or_else(|e| {
        eprintln!("failed to open log file: {e} (╥﹏╥)");
        process::exit(1);
    });

    let mut child = match Command::new("nixos-rebuild")
        .args(env::args_os().skip(1))
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(err_log))
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("failed to run nixos-rebuild: {e} (╥﹏╥)");
            process::exit(127);
        }
    };

    let status = wait_with_spinner(&mut child, &mut tail).unwrap_or_else(|e| {
        eprintln!("\x1b[1;31m✗\x1b[0m failed to wait on nixos-rebuild: {e} (╥﹏╥)");
        process::exit(1);
    });

    if status.success() {
        println!("\x1b[32m󰄬\x1b[0m system rebuilt successfully! \x1b[1;35m(≧▽≦)\x1b[0m");
        println!("logs at {LOG}");
    } else {
        report_failure(status);
    }
}
