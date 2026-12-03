//! Local request/reply transport for the desktop window's visibility commands.

use std::fs::{self, DirBuilder};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(2);

extern "C" {
    fn geteuid() -> u32;
}

fn socket_path(data_dir: &Path, create: bool) -> io::Result<PathBuf> {
    let dir = data_dir.join("cli");
    if create {
        match DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }

    let metadata = fs::symlink_metadata(&dir)?;
    if !metadata.is_dir() || metadata.uid() != unsafe { geteuid() } || metadata.mode() & 0o077 != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "CLI directory must be private and owned by the current user",
        ));
    }
    Ok(dir.join("pet.sock"))
}

// Keep the socket in the app data directory, alongside the single-instance lock.
// A stopped or crashed GUI can leave its socket behind.
pub(crate) fn bind(data_dir: &Path) -> io::Result<UnixListener> {
    let path = socket_path(data_dir, true)?;
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.file_type().is_socket() => match UnixStream::connect(&path) {
            Err(err) if err.kind() == io::ErrorKind::ConnectionRefused => fs::remove_file(&path)?,
            Err(err) => return Err(err),
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AddrInUse,
                    "CLI socket is already active",
                ))
            }
        },
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "CLI socket path is occupied",
            ))
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    UnixListener::bind(path)
}

pub(crate) fn serve(listener: UnixListener, mut set_visible: impl FnMut(bool) -> bool) {
    for connection in listener.incoming() {
        let Ok(mut stream) = connection else { break };
        if stream.set_read_timeout(Some(TIMEOUT)).is_err()
            || stream.set_write_timeout(Some(TIMEOUT)).is_err()
        {
            continue;
        }
        let mut request = [0];
        if stream.read_exact(&mut request).is_err() {
            continue;
        }
        let success = match request[0] {
            b'S' => set_visible(true),
            b'H' => set_visible(false),
            _ => false,
        };
        let _ = stream.write_all(if success { b"K" } else { b"E" });
    }
}

fn request(data_dir: &Path, visible: bool) -> io::Result<()> {
    let mut stream = UnixStream::connect(socket_path(data_dir, false)?)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(if visible { b"S" } else { b"H" })?;
    let mut reply = [0];
    stream.read_exact(&mut reply)?;
    if reply == *b"K" {
        Ok(())
    } else {
        Err(io::Error::other(
            "KuroCat could not change the desktop window visibility",
        ))
    }
}

pub(crate) fn run(data_dir: &Path, visible: bool) -> Result<(), String> {
    request(data_dir, visible).map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused => {
            "No running KuroCat instance with CLI support. Start this build of KuroCat first."
                .to_owned()
        }
        _ => format!("Cannot contact the running KuroCat instance: {err}"),
    })
}
