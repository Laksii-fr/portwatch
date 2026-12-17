//! Finds what is listening on each TCP port, and closes it.

use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState};
use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::identify::{identify, Kind};

#[derive(Debug, Clone, Serialize)]
pub struct Listener {
    pub port: u16,
    pub pid: u32,
    /// Process start time. Together with the PID it identifies one exact
    /// process, because Windows reuses PIDs.
    pub started: u64,
    /// Friendly name, such as "Next.js".
    pub label: String,
    /// Executable name, such as "node.exe".
    pub process: String,
    pub kind: Kind,
    pub project: Option<String>,
    pub path: Option<String>,
    pub command: String,
    /// True when other devices on the network can reach the port.
    pub exposed: bool,
}

/// (port, pid) -> reachable from the network
fn listening() -> Result<BTreeMap<(u16, u32), bool>, String> {
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    )
    .map_err(|e| format!("Could not read the list of open ports: {e}"))?;

    let mut found = BTreeMap::new();
    for socket in sockets {
        let ProtocolSocketInfo::Tcp(tcp) = &socket.protocol_socket_info else {
            continue;
        };
        if tcp.state != TcpState::Listen {
            continue;
        }
        for pid in &socket.associated_pids {
            *found.entry((tcp.local_port, *pid)).or_insert(false) |= !tcp.local_addr.is_loopback();
        }
    }
    Ok(found)
}

fn snapshot() -> Result<System, String> {
    let mut system =
        System::new().map_err(|e| format!("Could not read the running processes: {e}"))?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always)
            .with_cwd(UpdateKind::Always),
    );
    Ok(system)
}

pub fn scan() -> Result<Vec<Listener>, String> {
    let ports = listening()?;
    let system = snapshot()?;
    Ok(ports
        .into_iter()
        .map(|((port, pid), exposed)| describe(&system, port, pid, exposed))
        .collect())
}

fn describe(system: &System, port: u16, pid: u32, exposed: bool) -> Listener {
    let process = system.process(Pid::from_u32(pid));
    let name = process
        .map(|p| p.name().to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| {
            if pid == 4 {
                "System".into()
            } else {
                "Unknown".into()
            }
        });
    let command = process.map(|p| join(p.cmd())).unwrap_or_default();
    let exe = process
        .and_then(|p| p.exe())
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();

    let (label, kind) = identify(pid, &name, &exe, &command);
    let folder = match kind {
        Kind::Dev => process.and_then(|p| p.cwd()).map(project_root),
        _ => None,
    };

    Listener {
        port,
        pid,
        started: process.map(|p| p.start_time()).unwrap_or(0),
        label,
        process: name,
        kind,
        project: folder
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned()),
        path: folder.map(|f| {
            f.to_string_lossy()
                .trim_end_matches(['\\', '/'])
                .to_string()
        }),
        command,
        exposed,
    }
}

fn join(args: &[OsString]) -> String {
    args.iter()
        .map(|a| a.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Walks up from the working directory to the folder that looks like the project.
fn project_root(cwd: &Path) -> PathBuf {
    const MARKERS: [&str; 10] = [
        "package.json",
        "deno.json",
        "pyproject.toml",
        "requirements.txt",
        "manage.py",
        "Cargo.toml",
        "go.mod",
        "pom.xml",
        "composer.json",
        ".git",
    ];
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    cwd.ancestors()
        .take(6)
        .take_while(|dir| Some(*dir) != home.as_deref())
        .find(|dir| MARKERS.iter().any(|m| dir.join(m).exists()))
        .unwrap_or(cwd)
        .to_path_buf()
}

/// Closes the process holding `port`, along with everything it started.
pub fn close(port: u16, pid: u32, started: u64) -> Result<(), String> {
    // Look again instead of trusting the window: the list may be seconds old.
    let ports = listening()?;
    if !ports.contains_key(&(port, pid)) {
        return Ok(()); // Already closed.
    }
    let system = snapshot()?;
    let target = describe(&system, port, pid, false);
    if target.started != started {
        return Err(format!(
            "Port {port} changed hands. Check the list and try again."
        ));
    }
    match target.kind {
        Kind::System => {
            return Err(format!(
                "{} is part of Windows, so PortWatch won't stop it.",
                target.label
            ))
        }
        Kind::Container => {
            return Err(format!(
                "Port {port} belongs to a container or WSL. Stop it from there instead."
            ))
        }
        Kind::Dev | Kind::Service | Kind::App => {}
    }

    // Parent first, so it can't restart a child that was just closed.
    for id in tree(&system, Pid::from_u32(pid)) {
        if let Some(process) = system.process(id) {
            process.kill();
        }
    }

    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let now = listening()?;
        if !now.contains_key(&(port, pid)) {
            break;
        }
        if Instant::now() > deadline {
            return Err(format!(
                "Windows wouldn't let PortWatch stop {}. Run PortWatch as administrator and try again.",
                target.label
            ));
        }
        sleep(Duration::from_millis(100));
    }

    // Some tools restart a server as soon as it stops. Say so if that happens.
    sleep(Duration::from_millis(400));
    if let Some((_, new_pid)) = listening()?.into_keys().find(|(p, _)| *p == port) {
        if !ports.contains_key(&(port, new_pid)) {
            return Err(format!(
                "{} stopped, but something started it again on port {port}.",
                target.label
            ));
        }
    }
    Ok(())
}

/// The process and all its descendants, parents before children.
fn tree(system: &System, root: Pid) -> Vec<Pid> {
    let own = Pid::from_u32(std::process::id());
    let mut seen = HashSet::from([root]);
    let mut order = vec![root];
    let mut next = 0;
    while next < order.len() {
        let parent = order[next];
        next += 1;
        let born = system
            .process(parent)
            .map(|p| p.start_time())
            .unwrap_or(u64::MAX);
        for (id, process) in system.processes() {
            // A "child" older than its parent only shares a reused PID with it.
            if process.parent() == Some(parent)
                && process.start_time() >= born
                && *id != own
                && seen.insert(*id)
            {
                order.push(*id);
            }
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn finds_a_listening_port() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        let found = scan()
            .unwrap()
            .into_iter()
            .find(|l| l.port == port)
            .unwrap();
        assert_eq!(found.pid, std::process::id());
        assert!(!found.exposed);
    }

    #[test]
    fn refuses_when_the_process_is_not_the_one_listed() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        // Same PID, different start time: must not be closed.
        assert!(close(port, std::process::id(), 1).is_err());
    }

    #[test]
    fn closing_a_free_port_is_fine() {
        assert!(close(1, 999_999, 0).is_ok());
    }
}
