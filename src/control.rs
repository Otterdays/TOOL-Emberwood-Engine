//! Start, stop and toggle the wallpaper through a local socket. Also keeps it to one copy.
use std::{
    env, fs, io::{self, Read, Write},
    os::unix::{fs::DirBuilderExt, net::{UnixListener, UnixStream}, process::CommandExt},
    path::PathBuf, process::{Command, Stdio}, thread, time::Duration,
};

fn socket() -> io::Result<PathBuf> {
    // The runtime directory is private to the user, so nobody else can send commands.
    let dir = env::var_os("XDG_RUNTIME_DIR").ok_or_else(|| io::Error::other("XDG_RUNTIME_DIR is not set"))?;
    Ok(PathBuf::from(dir).join("emberwood.sock"))
}

pub fn log_path() -> io::Result<PathBuf> {
    let state = env::var_os("XDG_STATE_HOME").map(PathBuf::from)
        .or_else(|| env::home_dir().map(|h| h.join(".local/state")))
        .ok_or_else(|| io::Error::other("no home directory"))?;
    Ok(state.join("emberwood/engine.log"))
}

pub fn running() -> bool { socket().is_ok_and(|p| UnixStream::connect(p).is_ok()) }

/// Claim the socket and obey commands on it. Fails if another copy is running.
pub fn serve() -> io::Result<()> {
    if running() { return Err(io::Error::other("already running")); }
    let path = socket()?;
    let _ = fs::remove_file(&path); // left behind if the last copy was killed
    let listener = UnixListener::bind(&path)?;
    thread::spawn(move || for mut s in listener.incoming().flatten() {
        let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
        let mut cmd = [0; 4];
        if s.read_exact(&mut cmd).is_ok() && &cmd == b"stop" {
            eprintln!("stopped on request");
            let _ = fs::remove_file(&path);
            std::process::exit(0);
        }
    });
    Ok(())
}

pub fn stop() -> io::Result<()> {
    let Ok(mut s) = UnixStream::connect(socket()?) else { return Ok(()) };
    s.write_all(b"stop")?;
    for _ in 0..40 {
        if !running() { return Ok(()); }
        thread::sleep(Duration::from_millis(50));
    }
    Err(io::Error::other("it did not stop"))
}

/// Run in the background, detached from whatever launched it, with output in the log.
pub fn start(args: &[String]) -> io::Result<()> {
    if running() { return Ok(()); }
    let log = log_path()?;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(log.parent().unwrap())?;
    let out = fs::File::create(&log)?;
    let mut child = Command::new(env::current_exe()?).args(args).process_group(0)
        .stdin(Stdio::null()).stdout(out.try_clone()?).stderr(out).spawn()?;
    for _ in 0..60 {
        if running() { return Ok(()); }
        if child.try_wait()?.is_some() { break; }
        thread::sleep(Duration::from_millis(50));
    }
    Err(io::Error::other(format!("it did not start, see {}", log.display())))
}
