// small utility for, uh, not seeing the output of nixos-rebuild. mostly because I'm too lazy to fix
// eval warnings, and I do not like looking at them.
// also rust looks cool in the language overview on github
use std::{
    env,
    fs::File,
    io::{self, IsTerminal, Read, Write},
    process::{self, Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const LOG: &str = "/tmp/last_nix_rebuild.log";
const EVAL_WARNINGS_LOG: &str = "/tmp/eval_warnings.log";
const TIOCGWINSZ: u64 = 0x5413;

const RESET: &str = "\x1b[0m";
const DIM: &str = "\x1b[38;5;242m";
const LIGHT: &str = "\x1b[38;5;248m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BOLD_RED: &str = "\x1b[1;31m";
const BOLD_MAGENTA: &str = "\x1b[1;35m";
const CLEAR_LINE: &str = "\r\x1b[2K";

const SPINNER_FRAMES: &[&str] = &[":3      ", " :3     ", "  :3    ", "   :3   ", "    :3  ", "     :3 ", "      :3", "      Ɛ:", "     Ɛ: ", "    Ɛ:  ", "   Ɛ:   ", "  Ɛ:    ", " Ɛ:     ", "Ɛ:      "];

const MESSAGES: &[&str] = &[
    "rebuilding... (๑•̀ㅂ•́)و✧",
    "hiding eval warnings... (・ω・)",
    "asking nix nicely... (｡•̀ᴗ-)✧",
    "petting cats... (=^･ω･^=)",
    "nix eval says no... (╥﹏╥)",
    "the machine spirit demands another reboot... (｀・ω・´)",
    "the flake is not flaking... (´･ω･`)",
    "consulting the wonderful scrolls of the nix manual... (・ω・)ノ",
    "sacrificing you to the nix gods... (￣▽￣)ノ",
    "consulting the manual... (｀・ω・´)",
    "reversing time... (◕‿◕✿)",
    "touching grass (deferred)... (˘ω˘)",
    "greetings! today your shirt matches the color of your eyes very well (◕‿◕✿)",
    ":3ing... :3",
    "eating your resources... (๑´ڡ`๑)",
    "I ask of you: are you my master? (｡•̀ᴗ-)✧",
];

const EVAL_MESSAGES: &[&str] = &[
    "evaluating your slop... (・ω・)",
    "reading nix files... (｀・ω・´)",
    "convincing the thing... (￣▽￣)",
    "taking a long time because your config is ass... (￣▽￣;)",
    "asking nix what it thinks... (｡•̀ᴗ-)✧",
];

const FETCH_MESSAGES: &[&str] = &[
    "downloading more bloat... (￣▽￣)",
    "searching for a package that doesn't exist... (・_・;)",
    "copying paths from the internet... (・_・;)",
    "unpacking tarballs... (๑´ڡ`๑)",
];

const BUILD_MESSAGES: &[&str] = &[
    "compiling your sins... (￢‿￢)",
    "building derivations... (๑•̀ㅂ•́)و✧",
    "almost there... (￣▽￣)ノ",
    "making the computer do math... (｀・ω・´)",
];

const ACTIVATE_MESSAGES: &[&str] = &[
    "activating the configuration... (・ω・)ノ",
    "calm down it's finishing bro... (｀・ω・´)",
    "poking systemd with a stick... (￣▽￣)",
    "switching to the new system... (｡•̀ᴗ-)✧",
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    Generic,
    Eval,
    Fetch,
    Build,
    Activate,
}

enum ParsedLine {
    Print(String),
    EvalWarning(String),
    NewConfig(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Context {
    None,
    Warning,
    Error,
}

struct LogTail {
    file: File,
    buf: Vec<u8>,
}

impl LogTail {
    fn new() -> io::Result<Self> {
        Ok(Self {
            file: File::open(LOG)?,
            buf: Vec::new(),
        })
    }

    fn poll(&mut self) -> Vec<String> {
        let _ = self.file.read_to_end(&mut self.buf);
        let mut lines = Vec::new();

        while let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
            let raw = String::from_utf8_lossy(&self.buf[..pos]).into_owned();
            self.buf.drain(..=pos);
            if let Some(line) = clean_line(&raw) {
                lines.push(line);
            }
        }

        if self.buf.len() > 64 * 1024 {
            self.buf.clear();
        }

        lines
    }

    fn flush(&mut self) -> Option<String> {
        let _ = self.file.read_to_end(&mut self.buf);
        if self.buf.is_empty() {
            return None;
        }
        let raw = String::from_utf8_lossy(&self.buf).into_owned();
        self.buf.clear();
        clean_line(&raw)
    }
}

fn clean_line(raw: &str) -> Option<String> {
    let segment = raw
        .split('\r')
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    let line = strip_ansi(segment).replace('\t', " ");
    let line = line.trim();
    if line.is_empty() {
        None
    } else {
        Some(line.to_owned())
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

fn parse_log_line(line: &str, context: &mut Context) -> ParsedLine {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];

    if trimmed.starts_with("evaluation warning:") {
        ParsedLine::EvalWarning(line.to_owned())
    } else if let Some(rest) = trimmed.strip_prefix("warning:") {
        *context = Context::Warning;
        ParsedLine::Print(format!(
            "{indent}{DIM}[ {YELLOW}warning{RESET}{DIM} ]:{rest}{RESET}"
        ))
    } else if let Some(rest) = trimmed.strip_prefix("error:") {
        *context = Context::Error;
        ParsedLine::Print(format!("{indent}{RED}[ error ]:{rest}{RESET}"))
    } else if let Some(rest) = trimmed.strip_prefix("Done.") {
        *context = Context::None;
        if let Some(pos) = rest.find('/') {
            ParsedLine::NewConfig(rest[pos..].trim().to_owned())
        } else {
            ParsedLine::Print(format!(
                "{indent}{DIM}[ {GREEN}Done.{RESET}{DIM} ]{rest}{RESET}"
            ))
        }
    } else if detect_phase(line).is_some() {
        *context = Context::None;
        ParsedLine::Print(format!("{DIM}|  {line}{RESET}"))
    } else {
        match context {
            Context::None => ParsedLine::Print(format!("{DIM}|  {line}{RESET}")),
            Context::Warning => {
                ParsedLine::Print(format!("{YELLOW}|{RESET}{LIGHT}  {line}{RESET}"))
            }
            Context::Error => ParsedLine::Print(format!("{RED}|{RESET}{LIGHT}  {line}{RESET}")),
        }
    }
}

fn detect_phase(line: &str) -> Option<Phase> {
    let l = line.trim();
    if l.starts_with("switching to system configuration")
        || l.starts_with("activating the configuration")
        || l.starts_with("setting up /etc")
        || l.starts_with("reloading ")
        || l.starts_with("restarting ")
        || l.starts_with("Starting [")
        || l.starts_with("Started [")
        || l.starts_with("Checking switch inhibitors")
        || l.contains("switch-to-configuration")
    {
        Some(Phase::Activate)
    } else if (l.starts_with("these ") && l.contains("derivations will be built"))
        || l.starts_with("building '/nix/store/")
        || l.starts_with("building \"/nix/store/")
    {
        Some(Phase::Build)
    } else if l.starts_with("copying path")
        || l.starts_with("unpacking ")
        || l.contains("will be fetched")
        || l.starts_with("fetching ")
        || l.starts_with("downloading ")
    {
        Some(Phase::Fetch)
    } else if l.starts_with("building the system configuration") || l.starts_with("evaluating ") {
        Some(Phase::Eval)
    } else {
        None
    }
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

fn status_line(spinner: &str, message: &str, cols: usize) -> String {
    let width = cols.saturating_sub(1);
    let prefix = format!("[ {spinner} ] ");
    let prefix_width = prefix.chars().count();

    if width <= prefix_width {
        return truncate(&prefix, width);
    }

    let message = truncate(message, width - prefix_width);
    format!("[{GREEN} {spinner} {RESET}] {message}")
}

fn random_message(phase: Phase) -> &'static str {
    let messages: &[&str] = match phase {
        Phase::Generic => MESSAGES,
        Phase::Eval => EVAL_MESSAGES,
        Phase::Fetch => FETCH_MESSAGES,
        Phase::Build => BUILD_MESSAGES,
        Phase::Activate => ACTIVATE_MESSAGES,
    };
    let index = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize % messages.len())
        .unwrap_or(0);
    messages[index]
}

fn process_lines(
    lines: Vec<String>,
    interactive: bool,
    eval_log: &mut File,
    eval_count: &mut usize,
    phase: &mut Phase,
    context: &mut Context,
    new_config: &mut Option<String>,
    message: &mut &'static str,
    spinner_drawn: &mut bool,
) {
    if lines.is_empty() {
        return;
    }

    if interactive && *spinner_drawn {
        print!("{CLEAR_LINE}");
        *spinner_drawn = false;
    }

    for line in lines {
        if let Some(next_phase) = detect_phase(&line) {
            if next_phase > *phase {
                *phase = next_phase;
                *message = random_message(next_phase);
            }
        }

        match parse_log_line(&line, context) {
            ParsedLine::EvalWarning(raw) => {
                *eval_count += 1;
                let _ = writeln!(eval_log, "{raw}");
            }
            ParsedLine::Print(rendered) => {
                if interactive {
                    println!("{rendered}");
                }
            }
            ParsedLine::NewConfig(path) => {
                *new_config = Some(path);
            }
        }
    }

    if interactive {
        io::stdout().flush().ok();
    }
}

fn wait_with_spinner(
    child: &mut Child,
    tail: &mut LogTail,
    eval_log: &mut File,
    eval_count: &mut usize,
) -> io::Result<(ExitStatus, Option<String>)> {
    let interactive = io::stdout().is_terminal();
    let mut phase = Phase::Generic;
    let mut context = Context::None;
    let mut new_config = None;
    let mut message = random_message(phase);
    let mut tick = 0usize;
    let mut spinner_drawn = false;

    let status = loop {
        let lines = tail.poll();
        process_lines(
            lines,
            interactive,
            eval_log,
            eval_count,
            &mut phase,
            &mut context,
            &mut new_config,
            &mut message,
            &mut spinner_drawn,
        );

        if let Some(status) = child.try_wait()? {
            let remaining = tail.flush().into_iter().collect();
            process_lines(
                remaining,
                interactive,
                eval_log,
                eval_count,
                &mut phase,
                &mut context,
                &mut new_config,
                &mut message,
                &mut spinner_drawn,
            );
            break status;
        }

        if tick % 50 == 49 {
            message = random_message(phase);
        }

        if interactive {
            let spinner = SPINNER_FRAMES[tick % SPINNER_FRAMES.len()];
            print!(
                "{CLEAR_LINE}{}",
                status_line(spinner, message, term_cols())
            );
            io::stdout().flush().ok();
            spinner_drawn = true;
        }

        thread::sleep(Duration::from_millis(200));
        tick += 1;
    };

    if interactive {
        print!("{CLEAR_LINE}");
        io::stdout().flush().ok();
    }

    Ok((status, new_config))
}

fn report_failure(status: ExitStatus) -> ! {
    let reason = match status.code() {
        Some(code) => format!("exit code {code}"),
        None => "killed by signal".to_owned(),
    };

    eprintln!("{BOLD_RED}󰅖{RESET} system rebuild failed ({reason})");
    process::exit(status.code().unwrap_or(1));
}

fn print_eval_warning_summary(count: usize) {
    if count == 0 {
        return;
    }
    let noun = if count == 1 { "warning" } else { "warnings" };
    println!(
        "{YELLOW}{count}{RESET} evaluation {noun} hidden, see {EVAL_WARNINGS_LOG}"
    );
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
    let mut eval_log = File::create(EVAL_WARNINGS_LOG).unwrap_or_else(|e| {
        eprintln!("failed to create eval warnings log file: {e} (╥﹏╥)");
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

    let mut eval_count = 0usize;
    let (status, new_config) =
        wait_with_spinner(&mut child, &mut tail, &mut eval_log, &mut eval_count).unwrap_or_else(
            |e| {
                eprintln!("{BOLD_RED}✗{RESET} failed to wait on nixos-rebuild: {e} (╥﹏╥)");
                process::exit(1);
            },
        );

    if status.success() {
        println!("{GREEN}󰄬{RESET} system rebuilt successfully! {BOLD_MAGENTA}(≧▽≦){RESET}");
        if let Some(path) = new_config {
            println!("new config: [ {GREEN}{path}{RESET} ]");
        }
        println!("logs at {LOG}");
        print_eval_warning_summary(eval_count);
    } else {
        report_failure(status);
    }
}
