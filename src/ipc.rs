//! Unix domain socket IPC for single-instance enforcement and remote control.
//!
//! Ensures only one instance of `cosmic-applet-git-hud` runs per user session.
//! Secondary launches forward commands (show settings, toggle HUD, quit) to the
//! running daemon and exit immediately.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::PathBuf;

/// Commands forwarded via IPC from CLI / desktop launcher to running instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpcCommand {
    ShowSettings,
    ToggleSettings,
    ToggleHud,
    Quit,
    Ping,
    ReloadConfig,
}

impl fmt::Display for IpcCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShowSettings => write!(f, "SHOW_SETTINGS"),
            Self::ToggleSettings => write!(f, "TOGGLE_SETTINGS"),
            Self::ToggleHud => write!(f, "TOGGLE_HUD"),
            Self::Quit => write!(f, "QUIT"),
            Self::Ping => write!(f, "PING"),
            Self::ReloadConfig => write!(f, "RELOAD_CONFIG"),
        }
    }
}

impl std::str::FromStr for IpcCommand {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "SHOW_SETTINGS" => Ok(Self::ShowSettings),
            "TOGGLE_SETTINGS" => Ok(Self::ToggleSettings),
            "TOGGLE_HUD" => Ok(Self::ToggleHud),
            "QUIT" => Ok(Self::Quit),
            "PING" => Ok(Self::Ping),
            "RELOAD_CONFIG" => Ok(Self::ReloadConfig),
            other => Err(format!("Unknown IPC command: {other}")),
        }
    }
}

/// Computes the path for the user session Unix domain socket.
#[must_use]
pub fn socket_path() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(runtime_dir).join("cosmic-applet-git-hud.sock")
    } else {
        std::env::temp_dir().join("cosmic-applet-git-hud.sock")
    }
}

/// Send a command to an already running instance over the Unix domain socket.
///
/// # Errors
/// Returns [`std::io::Error`] if the socket cannot be connected to or written to.
pub fn send_command(cmd: IpcCommand) -> Result<String, std::io::Error> {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let path = socket_path();
    let mut stream = UnixStream::connect(&path)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;

    writeln!(stream, "{cmd}")?;
    stream.flush()?;

    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_line(&mut response)?;
    Ok(response.trim().to_string())
}

/// Attempts to bind the user session socket to become the primary instance.
///
/// Returns `Ok(listener)` if this process is the primary instance.
/// Returns `Err(ErrorKind::AddrInUse)` if an active instance is already running.
pub fn try_bind_primary() -> Result<std::os::unix::net::UnixListener, std::io::Error> {
    let path = socket_path();
    match std::os::unix::net::UnixStream::connect(&path) {
        Ok(_) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AddrInUse,
                "Another instance is running",
            ));
        }
        Err(_) => {
            let _ = std::fs::remove_file(&path);
        }
    }
    std::os::unix::net::UnixListener::bind(&path)
}

/// Spawns an asynchronous tokio task to process incoming IPC connections
/// on an already bound standard UnixListener.
///
/// # Errors
/// Returns [`std::io::Error`] if the listener fails to configure non-blocking mode.
pub fn spawn_ipc_listener(
    listener: std::os::unix::net::UnixListener,
    cmd_tx: tokio::sync::mpsc::Sender<IpcCommand>,
) -> Result<tokio::task::JoinHandle<()>, std::io::Error> {
    listener.set_nonblocking(true)?;
    let tokio_listener = tokio::net::UnixListener::from_std(listener)?;

    let handle = tokio::spawn(async move {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        while let Ok((mut stream, _)) = tokio_listener.accept().await {
            let (read_half, mut write_half) = stream.split();
            let mut reader = BufReader::new(read_half);
            let mut line = String::new();

            if reader.read_line(&mut line).await.is_ok() {
                if let Ok(cmd) = line.trim().parse::<IpcCommand>() {
                    let _ = cmd_tx.send(cmd).await;
                    let _ = write_half.write_all(b"OK\n").await;
                    let _ = write_half.flush().await;
                } else {
                    let _ = write_half.write_all(b"ERROR\n").await;
                    let _ = write_half.flush().await;
                }
            }
        }
    });

    Ok(handle)
}

/// Removes the socket file from disk on shutdown.
pub fn cleanup_socket() {
    let path = socket_path();
    let _ = std::fs::remove_file(path);
}

/// Computes the path for the dedicated settings window Unix domain socket.
#[must_use]
pub fn settings_socket_path() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(runtime_dir).join("cosmic-applet-git-hud-settings.sock")
    } else {
        std::env::temp_dir().join("cosmic-applet-git-hud-settings.sock")
    }
}

/// Send a command to an already running settings window.
///
/// # Errors
/// Returns [`std::io::Error`] if the settings socket cannot be connected to or written to.
pub fn send_settings_command(cmd: IpcCommand) -> Result<String, std::io::Error> {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let path = settings_socket_path();
    let mut stream = UnixStream::connect(&path)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;

    writeln!(stream, "{cmd}")?;
    stream.flush()?;

    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_line(&mut response)?;
    Ok(response.trim().to_string())
}

/// Attempts to bind the settings socket to become the active settings window.
///
/// # Errors
/// Returns [`std::io::Error`] if an active settings window is already running or binding fails.
pub fn try_bind_settings() -> Result<std::os::unix::net::UnixListener, std::io::Error> {
    let path = settings_socket_path();
    match std::os::unix::net::UnixStream::connect(&path) {
        Ok(_) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AddrInUse,
                "Settings window already running",
            ));
        }
        Err(_) => {
            let _ = std::fs::remove_file(&path);
        }
    }
    std::os::unix::net::UnixListener::bind(&path)
}

/// Removes the settings socket file from disk on shutdown.
pub fn cleanup_settings_socket() {
    let path = settings_socket_path();
    let _ = std::fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_all_ipc_commands() {
        let commands = [
            IpcCommand::ShowSettings,
            IpcCommand::ToggleSettings,
            IpcCommand::ToggleHud,
            IpcCommand::Quit,
            IpcCommand::Ping,
            IpcCommand::ReloadConfig,
        ];

        for cmd in commands {
            let text = cmd.to_string();
            let parsed: IpcCommand = text.parse().expect("valid parse");
            assert_eq!(cmd, parsed);
        }
    }

    #[test]
    fn rejects_invalid_ipc_command() {
        assert!("INVALID_CMD".parse::<IpcCommand>().is_err());
    }

    #[tokio::test]
    async fn socket_server_and_client_roundtrip() {
        let temp_dir = tempfile::tempdir().unwrap();
        let sock_path = temp_dir.path().join("test-hud.sock");
        let _ = std::fs::remove_file(&sock_path);

        let listener = tokio::net::UnixListener::bind(&sock_path).unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::channel::<IpcCommand>(4);

        let server_task = tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
            if let Ok((mut stream, _)) = listener.accept().await {
                let (read_half, mut write_half) = stream.split();
                let mut reader = BufReader::new(read_half);
                let mut line = String::new();
                if reader.read_line(&mut line).await.is_ok() {
                    let cmd: IpcCommand = line.trim().parse().unwrap();
                    let _ = tx.send(cmd).await;
                    let _ = write_half.write_all(b"OK\n").await;
                }
            }
        });

        // Client connect
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let mut client = tokio::net::UnixStream::connect(&sock_path).await.unwrap();
        client.write_all(b"SHOW_SETTINGS\n").await.unwrap();
        client.flush().await.unwrap();

        let mut response = String::new();
        let mut reader = BufReader::new(client);
        reader.read_line(&mut response).await.unwrap();
        assert_eq!(response.trim(), "OK");

        let received = rx.recv().await.unwrap();
        assert_eq!(received, IpcCommand::ShowSettings);

        let _ = server_task.await;
    }
}
