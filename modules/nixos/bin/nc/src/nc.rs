// I lwk let a clanker write a large part of this, might rewrite it fully by hand if there are bugs
use std::{
    collections::BTreeSet,
    env,
    ffi::CString,
    fs,
    io::{self, BufRead, BufReader, IsTerminal, Read, Write},
    os::raw::c_char,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

const R_OK: i32 = 4;
const W_OK: i32 = 2;
const TIOCGWINSZ: u64 = 0x5413;

#[repr(C)]
struct WinSize {
    rows: u16,
    cols: u16,
    x_pixel: u16,
    y_pixel: u16,
}

unsafe extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn geteuid() -> u32;
    fn access(pathname: *const c_char, mode: i32) -> i32;
}

struct Options {
    delete_old: bool,
    delete_older_than: Option<String>,
    max_freed: Option<String>,
    dry_run: bool,
    verbose: bool,
    passthrough: Vec<std::ffi::OsString>,
}

const HELP: &str = "\
nc - delete unreachable store objects

Options match nix-collect-garbage.
";

const COMMON_NO_ARG: &[&str] = &[
    "--verbose",
    "-v",
    "--quiet",
    "-q",
    "--no-build-output",
    "-Q",
    "--keep-going",
    "-k",
    "--keep-failed",
    "-K",
    "--fallback",
    "--readonly-mode",
    "--impure",
    "--repair",
    "--print-build-logs",
    "-L",
    "--debugger",
    "--show-trace",
];

const COMMON_ONE_ARG: &[&str] = &[
    "--log-format",
    "--max-jobs",
    "-j",
    "--cores",
    "--max-silent-time",
    "--timeout",
    "--attr",
    "-A",
    "--eval-store",
    "--expr",
    "-E",
    "--arg-from-stdin",
];

const COMMON_TWO_ARG: &[&str] = &["--arg", "--argstr", "--arg-from-file", "--option"];

fn fail(msg: &str) -> ! {
    eprintln!("error: {msg}");
    eprintln!("Check 'nix-collect-garbage --help' for options.");
    std::process::exit(1);
}

fn parse_options() -> Options {
    let args: Vec<std::ffi::OsString> = env::args_os().skip(1).collect();
    let mut opts = Options {
        delete_old: false,
        delete_older_than: None,
        max_freed: None,
        dry_run: false,
        verbose: false,
        passthrough: Vec::new(),
    };

    let mut i = 0usize;
    while i < args.len() {
        let tok = &args[i];
        let s = match tok.to_str() {
            Some(s) => s,
            None => fail("unexpected argument"),
        };

        match s {
            "--help" | "-h" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--version" => {
                println!("nc 0.1.0 (nix-collect-garbage rewrite)");
                std::process::exit(0);
            }
            "-d" | "--delete-old" => {
                opts.delete_old = true;
                i += 1;
            }
            "--delete-older-than" => {
                if i + 1 >= args.len() {
                    fail("'--delete-older-than' requires an argument");
                }
                opts.delete_old = true;
                opts.delete_older_than = Some(args[i + 1].to_string_lossy().into_owned());
                i += 2;
            }
            "--dry-run" => {
                opts.dry_run = true;
                i += 1;
            }
            "--max-freed" => {
                if i + 1 >= args.len() {
                    fail("'--max-freed' requires an argument");
                }
                opts.max_freed = Some(args[i + 1].to_string_lossy().into_owned());
                opts.passthrough.push(tok.clone());
                opts.passthrough.push(args[i + 1].clone());
                i += 2;
            }
            _ => {
                if COMMON_NO_ARG.contains(&s) {
                    if s == "--verbose" || s == "-v" {
                        opts.verbose = true;
                    }
                    opts.passthrough.push(tok.clone());
                    i += 1;
                } else if COMMON_ONE_ARG.contains(&s) {
                    if i + 1 >= args.len() {
                        fail(&format!("'{s}' requires an argument"));
                    }
                    opts.passthrough.push(tok.clone());
                    opts.passthrough.push(args[i + 1].clone());
                    i += 2;
                } else if COMMON_TWO_ARG.contains(&s) {
                    if i + 2 >= args.len() {
                        fail(&format!("'{s}' requires 2 arguments"));
                    }
                    opts.passthrough.push(args[i].clone());
                    opts.passthrough.push(args[i + 1].clone());
                    opts.passthrough.push(args[i + 2].clone());
                    i += 3;
                } else if s.starts_with("--") {
                    fail(&format!("unrecognised flag '{s}'"));
                } else if s.starts_with('-') && s.chars().skip(1).count() > 1 {
                    let mut rest = String::new();
                    let mut only_short_flags = true;
                    for c in s.chars().skip(1) {
                        if c == 'd' {
                            opts.delete_old = true;
                        } else if "vqQkKL".contains(c) {
                            if c == 'v' {
                                opts.verbose = true;
                            }
                            rest.push(c);
                        } else {
                            only_short_flags = false;
                            break;
                        }
                    }
                    if only_short_flags {
                        if !rest.is_empty() {
                            opts.passthrough.push(format!("-{rest}").into());
                        }
                        i += 1;
                    } else {
                        let first = s.chars().nth(1).unwrap();
                        match first {
                            'j' | 'A' | 'E' => {
                                opts.passthrough.push(tok.clone());
                                i += 1;
                            }
                            _ => fail(&format!("unrecognised flag '{s}'")),
                        }
                    }
                } else if s.starts_with('-') && s.len() > 1 {
                    fail(&format!("unrecognised flag '{s}'"));
                } else {
                    fail(&format!("unexpected argument '{s}'"));
                }
            }
        }
    }

    if opts.max_freed.is_some() && opts.dry_run {
        fail("options --max-freed and --dry-run cannot be combined");
    }
    if let Some(spec) = &opts.delete_older_than {
        if let Err(e) = validate_older_than_time_spec(spec) {
            fail(&e);
        }
    }

    opts
}

fn is_root() -> bool {
    unsafe { geteuid() == 0 }
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn nix_state_dir() -> PathBuf {
    env::var_os("NIX_STATE_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/nix/var/nix"))
}

fn state_dir() -> Option<PathBuf> {
    if let Some(v) = env::var_os("NIX_STATE_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(v));
    }
    if let Some(v) = env::var_os("XDG_STATE_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(v).join("nix"));
    }
    home_dir().map(|h| h.join(".local/state/nix"))
}

fn profiles_dir() -> PathBuf {
    if is_root() {
        nix_state_dir().join("profiles/per-user/root")
    } else {
        state_dir()
            .unwrap_or_else(|| nix_state_dir().join("profiles"))
            .join("profiles")
    }
}

fn default_profile_parent() -> Option<PathBuf> {
    let mut links = Vec::new();
    if let Some(home) = home_dir() {
        links.push(home.join(".nix-profile"));
    }
    if let Some(state) = state_dir() {
        links.push(state.join("profile"));
    }
    for link in links {
        if let Ok(target) = fs::read_link(&link) {
            let resolved = if target.is_absolute() {
                target
            } else {
                link.parent().unwrap_or_else(|| Path::new("/")).join(target)
            };
            if let Some(parent) = resolved.parent() {
                return Some(parent.to_path_buf());
            }
        }
    }
    None
}

fn path_accessible(path: &Path, mode: i32) -> bool {
    let c = match CString::new(path.as_os_str().as_bytes()) {
        Ok(c) => c,
        Err(_) => return false,
    };
    unsafe { access(c.as_ptr(), mode) == 0 }
}

fn validate_older_than_time_spec(spec: &str) -> Result<(), String> {
    if spec.is_empty() || !spec.ends_with('d') {
        return Err(format!(
            "invalid number of days '{spec}', expected something like '14d'"
        ));
    }
    let days_str = &spec[..spec.len() - 1];
    if days_str.is_empty() || !days_str.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("invalid number of days '{spec}'"));
    }
    let days: i64 = days_str
        .parse()
        .map_err(|_| format!("invalid number of days '{spec}'"))?;
    if days < 1 {
        return Err(format!("invalid number of days '{spec}'"));
    }
    Ok(())
}

fn handle_nix_env_line(line: &str, opts: &Options, show_other: bool) {
    if line.is_empty() || line == "(dry run; not doing anything)" {
        return;
    }
    if let Some(rest) = line.strip_prefix("removing profile version ") {
        eprintln!(
            "\x1b[2m  - removed profile version {} (｡•̀ᴗ-)✧\x1b[0m",
            rest.trim()
        );
    } else if let Some(rest) = line.strip_prefix("would remove profile version ") {
        eprintln!(
            "\x1b[2m  ~ would remove profile version {} (・ω・)\x1b[0m",
            rest.trim()
        );
    } else if let Some(rest) = line.strip_prefix("warning:") {
        eprintln!("\x1b[1;33m!\x1b[0m {}", rest.trim());
    } else if let Some(rest) = line.strip_prefix("error:") {
        eprintln!("\x1b[1;31m✗\x1b[0m {}", rest.trim());
    } else if line.contains("waiting for lock on profile") {
        // nix-env prints this when it blocks on a profile lock; not part of the normal output.
    } else if show_other {
        if opts.verbose {
            eprintln!("\x1b[2m  {line}\x1b[0m");
        } else {
            eprintln!("  {line}");
        }
    }
}

fn remove_profile_generations(profile: &Path, opts: &Options) {
    eprintln!(
        "\x1b[1;35m◆\x1b[0m removing old generations of profile \x1b[1m{}\x1b[0m \x1b[1;35m(・ω・)ノ\x1b[0m",
        profile.display()
    );

    let mut command = Command::new("nix-env");
    command.arg("--delete-generations");
    if let Some(spec) = &opts.delete_older_than {
        command.arg(spec);
    } else {
        command.arg("old");
    }
    command.arg("-p").arg(profile);
    if opts.dry_run {
        command.arg("--dry-run");
    }

    let output = match command.output() {
        Ok(output) => output,
        Err(e) => {
            eprintln!("\x1b[1;31m✗\x1b[0m failed to run nix-env: {e} (╥﹏╥)");
            return;
        }
    };

    let show_other = opts.verbose || !output.status.success();
    let mut saw_error = false;
    for stream in [&output.stdout, &output.stderr] {
        for raw_line in String::from_utf8_lossy(stream).lines() {
            let line = strip_ansi(raw_line).trim().to_string();
            if line.starts_with("error:") {
                saw_error = true;
            }
            handle_nix_env_line(&line, opts, show_other);
        }
    }

    if !output.status.success() && !saw_error {
        let reason = match output.status.code() {
            Some(code) => format!("exit code {code}"),
            None => "killed by signal".to_owned(),
        };
        eprintln!("\x1b[1;31m✗\x1b[0m nix-env failed ({reason}) (╥﹏╥)");
    }
}

fn remove_old_generations_in(dir: &Path, opts: &Options) {
    if !path_accessible(dir, R_OK) {
        return;
    }
    let can_write = path_accessible(dir, W_OK);

    let mut entries: Vec<_> = match fs::read_dir(dir) {
        Ok(entries) => entries.filter_map(|e| e.ok()).collect(),
        Err(_) => return,
    };
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(_) => continue,
        };
        let file_type = meta.file_type();
        if file_type.is_symlink() && can_write {
            if let Ok(target) = fs::read_link(&path) {
                if target.to_string_lossy().contains("link") {
                    remove_profile_generations(&path, opts);
                }
            }
        } else if file_type.is_dir() {
            remove_old_generations_in(&path, opts);
        }
    }
}

fn remove_old_generations(opts: &Options) {
    let mut dirs = BTreeSet::new();
    dirs.insert(profiles_dir());
    dirs.insert(nix_state_dir().join("profiles"));
    if let Some(parent) = default_profile_parent() {
        dirs.insert(parent);
    }
    for dir in dirs {
        remove_old_generations_in(&dir, opts);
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
    let ok = unsafe { ioctl(2, TIOCGWINSZ, &mut ws as *mut WinSize) } == 0;
    if ok && ws.cols > 0 {
        ws.cols as usize
    } else {
        80
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else if max <= 1 {
        String::new()
    } else {
        let keep = max - 1;
        format!("{}…", s.chars().take(keep).collect::<String>())
    }
}

fn status_line(spinner: &str, stage: &str, detail: &str, cols: usize) -> String {
    let width = cols.saturating_sub(1);
    let plain_prefix = format!("[ {spinner} ] {stage}");
    if detail.is_empty() {
        return format!("[\x1b[32m {spinner} \x1b[0m] {stage}");
    }
    let budget = width.saturating_sub(plain_prefix.chars().count() + 2);
    if budget < 4 {
        return truncate(&plain_prefix, width);
    }
    format!(
        "[\x1b[32m {spinner} \x1b[0m] {stage}  \x1b[2m{}\x1b[0m",
        truncate(detail, budget)
    )
}

enum Event {
    Line(bool, String),
    Eof,
}

fn forward_lines<R: Read + Send + 'static>(reader: R, is_out: bool, tx: mpsc::Sender<Event>) {
    let mut reader = BufReader::new(reader);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) => break,
            Ok(_) => {
                while matches!(buf.last(), Some(b'\n') | Some(b'\r')) {
                    buf.pop();
                }
                let line = String::from_utf8_lossy(&buf).into_owned();
                if tx.send(Event::Line(is_out, line)).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let _ = tx.send(Event::Eof);
}

fn parse_deleting_line(line: &str) -> Option<&str> {
    line.strip_prefix("deleting '")?.strip_suffix('\'')
}

struct GcState<'a> {
    opts: &'a Options,
    interactive: bool,
    stage: String,
    last_logged_stage: String,
    deleting: bool,
    deleted_count: usize,
    last_path: String,
    dead_count: usize,
    dead_paths: Vec<String>,
    final_line: Option<String>,
    warnings: Vec<String>,
    stray: Vec<String>,
}

impl<'a> GcState<'a> {
    fn new(opts: &'a Options, interactive: bool) -> Self {
        Self {
            opts,
            interactive,
            stage: "waking up the garbage collector (˘ω˘)".to_string(),
            last_logged_stage: String::new(),
            deleting: false,
            deleted_count: 0,
            last_path: String::new(),
            dead_count: 0,
            dead_paths: Vec::new(),
            final_line: None,
            warnings: Vec::new(),
            stray: Vec::new(),
        }
    }

    fn set_stage(&mut self, stage: &str) {
        if self.stage != stage {
            self.stage = stage.to_string();
            if !self.interactive {
                self.log_stage();
            }
        }
    }

    fn log_stage(&mut self) {
        if self.last_logged_stage != self.stage && !self.stage.is_empty() {
            eprintln!("\x1b[2m  • {}\x1b[0m", self.stage);
            self.last_logged_stage = self.stage.clone();
        }
    }

    fn handle(&mut self, is_out: bool, raw: String) {
        let line = strip_ansi(&raw).trim().to_string();
        if line.is_empty() {
            return;
        }

        if line.contains("store paths deleted") && line.contains("freed") {
            self.final_line = Some(line);
            return;
        }

        if is_out {
            if self.opts.dry_run {
                self.dead_count += 1;
                if self.opts.verbose {
                    self.dead_paths.push(line);
                }
            } else {
                self.stray.push(line);
            }
            return;
        }

        if let Some(path) = parse_deleting_line(&line) {
            let path = path.to_string();
            self.deleting = true;
            self.deleted_count += 1;
            self.last_path = path.clone();
            self.set_stage("deleting garbage (￣▽￣)ノ");
            if self.opts.verbose && !self.interactive {
                eprintln!("\x1b[2m  - {path}\x1b[0m");
            }
            return;
        }

        if line.contains("waiting for the big garbage collector lock") {
            self.set_stage("waiting for GC lock (｡•́︿•̀｡)");
        } else if line.contains("finding garbage collector roots") {
            self.set_stage("finding GC roots (・ω・)ノ");
        } else if line.contains("determining live/dead paths") {
            self.set_stage("determining live/dead paths (｀・ω・´)");
        } else if line.contains("deleting garbage") {
            self.set_stage("deleting garbage (￣▽￣)ノ");
        } else if line.contains("deleting unused links") {
            self.set_stage("deleting unused links (・ω・)");
        } else if line.starts_with("warning:") {
            self.warnings.push(line);
        } else if line.starts_with("error:") {
            self.stray.push(line);
        } else if line.starts_with("note:") || line.contains("freed by hard-linking") {
            if self.opts.verbose {
                self.stray.push(line);
            }
        } else {
            self.stray.push(line);
        }
    }

    fn detail(&self) -> String {
        if self.deleting && !self.last_path.is_empty() {
            format!("{} deleted · {}", self.deleted_count, self.last_path)
        } else {
            String::new()
        }
    }
}

fn pretty_freed(line: &str) -> String {
    const MID: &str = " store paths deleted, ";
    if let Some(idx) = line.find(MID) {
        let count = &line[..idx];
        let rest = &line[idx + MID.len()..];
        if let Some(size) = rest.strip_suffix(" freed") {
            return format!(
                "\x1b[1;32m✓\x1b[0m \x1b[1m{count}\x1b[0m store paths deleted, \x1b[1m{size}\x1b[0m freed  \x1b[1;35m(≧▽≦)\x1b[0m"
            );
        }
    }
    format!("\x1b[1;32m✓\x1b[0m {line}  \x1b[1;35m(≧▽≦)\x1b[0m")
}

fn run_gc(opts: &Options) -> i32 {
    let mut args: Vec<std::ffi::OsString> = Vec::new();
    args.push("--gc".into());
    for arg in &opts.passthrough {
        args.push(arg.clone());
    }
    if opts.dry_run {
        args.push("--print-dead".into());
    }

    let mut child = match Command::new("nix-store")
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("\x1b[1;31m✗\x1b[0m failed to run nix-store: {e} (╥﹏╥)");
            return 127;
        }
    };

    let stdout = match child.stdout.take() {
        Some(s) => s,
        None => return 1,
    };
    let stderr = match child.stderr.take() {
        Some(s) => s,
        None => return 1,
    };

    let (tx, rx) = mpsc::channel();
    let tx_out = tx.clone();
    let out_thread = thread::spawn(move || forward_lines(stdout, true, tx_out));
    let tx_err = tx.clone();
    let err_thread = thread::spawn(move || forward_lines(stderr, false, tx_err));
    drop(tx);

    let interactive = io::stderr().is_terminal();
    let mut state = GcState::new(opts, interactive);
    let spinner_frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let mut tick = 0usize;
    let mut last_render: Option<Instant> = None;

    let status = loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::Line(is_out, line)) => state.handle(is_out, line),
            Ok(Event::Eof) => {}
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {}
        }

        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                if interactive {
                    eprint!("\r\x1b[2K");
                    let _ = io::stderr().flush();
                }
                eprintln!("\x1b[1;31m✗\x1b[0m failed to wait on nix-store: {e} (╥﹏╥)");
                let _ = child.kill();
                return 1;
            }
        }

        if interactive
            && last_render
                .map(|t| t.elapsed() >= Duration::from_millis(80))
                .unwrap_or(true)
        {
            let line = status_line(
                spinner_frames[tick % spinner_frames.len()],
                &state.stage,
                &state.detail(),
                term_cols(),
            );
            eprint!("\r\x1b[2K{line}");
            let _ = io::stderr().flush();
            last_render = Some(Instant::now());
            tick += 1;
        }
    };

    while let Ok(event) = rx.recv() {
        if let Event::Line(is_out, line) = event {
            state.handle(is_out, line);
        }
    }
    let _ = out_thread.join();
    let _ = err_thread.join();

    if interactive {
        eprint!("\r\x1b[2K");
        let _ = io::stderr().flush();
    }

    for warning in &state.warnings {
        let msg = warning.strip_prefix("warning:").unwrap_or(warning).trim();
        eprintln!("\x1b[1;33m!\x1b[0m {msg}");
    }

    if !status.success() {
        for line in &state.stray {
            eprintln!("{line}");
        }
        let reason = match status.code() {
            Some(code) => format!("exit code {code}"),
            None => "killed by signal".to_owned(),
        };
        eprintln!("\x1b[1;31m✗\x1b[0m garbage collection failed ({reason}) (╥﹏╥)");
        return status.code().unwrap_or(1);
    }

    if opts.dry_run {
        if opts.verbose {
            for path in &state.dead_paths {
                eprintln!("\x1b[2m  {path}\x1b[0m");
            }
            for line in &state.stray {
                eprintln!("\x1b[2m  {line}\x1b[0m");
            }
        }
        eprintln!(
            "\x1b[1;33m~\x1b[0m \x1b[1m{}\x1b[0m store paths would be deleted  \x1b[1;35m(￣▽￣)\x1b[0m",
            state.dead_count
        );
    } else {
        if opts.verbose {
            for line in &state.stray {
                eprintln!("\x1b[2m  {line}\x1b[0m");
            }
        }
        match &state.final_line {
            Some(line) => eprintln!("{}", pretty_freed(line)),
            None => eprintln!(
                "\x1b[1;32m✓\x1b[0m \x1b[1m{}\x1b[0m store paths deleted  \x1b[1;35m(≧▽≦)\x1b[0m",
                state.deleted_count
            ),
        }
    }

    0
}

fn main() {
    let opts = parse_options();

    let dry = if opts.dry_run {
        " \x1b[2m(dry run)\x1b[0m"
    } else {
        ""
    };
    eprintln!(
        "\x1b[1;36m▸\x1b[0m \x1b[1mcollecting garbage\x1b[0m{dry} \x1b[1;35m(｡•̀ᴗ-)✧\x1b[0m"
    );

    if opts.delete_old {
        remove_old_generations(&opts);
    }

    let code = run_gc(&opts);
    if code != 0 {
        std::process::exit(code);
    }
}
