mod common;

use common::{free_port, node, serve, SERVE};
use heldby_lib::scan::{holder, listening, scan, taken, Raw, Scan};
use std::net::TcpStream;
use tempfile::tempdir;

fn raw(scan: &Scan, pid: u32) -> &Raw {
    let mut rows = scan.raws.iter().filter(|r| r.pids.contains(&pid));
    let row = rows.next().expect("no row for this pid");
    assert!(rows.next().is_none(), "more than one row for this pid");
    row
}

#[test]
fn one_row_for_v4_v6_and_many_ports() {
    let dir = tempdir().unwrap();
    let mut ports = [free_port(), free_port()];
    let server = serve(dir.path(), &ports, &[]);
    ports.sort();
    let s = scan().ok().unwrap();
    assert_eq!(raw(&s, server.0.id()).ports, ports);
    assert_eq!(s.ports[&server.0.id()], ports);
    assert_eq!(listening(server.0.id()).unwrap(), ports);
}

#[test]
fn reads_folder_command_and_env_without_admin() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("งาน ของฉัน");
    std::fs::create_dir(&dir).unwrap();
    let server = serve(&dir, &[free_port()], &[("HELDBY_T", "ค่า ลับ")]);
    let s = scan().ok().unwrap();
    let proc = &raw(&s, server.0.id()).proc;
    assert_eq!(
        proc.cwd.as_ref().unwrap().canonicalize().unwrap(),
        dir.canonicalize().unwrap()
    );
    assert!(
        proc.whole
            && proc
                .cmd
                .iter()
                .any(|a| a.to_string_lossy().ends_with("serve.mjs"))
    );
    assert!(proc.env.iter().any(|e| e == "HELDBY_T=ค่า ลับ"));
    assert!(proc.exe.as_ref().unwrap().is_absolute());
    assert!(proc.same_user && !proc.app && proc.mem > 0);
}

#[cfg(unix)]
#[test]
fn a_renamed_process_shows_no_env() {
    let dir = tempdir().unwrap();
    for (title, shown) in [
        ("npm run dev", "npm run dev"),
        ("", "node"),
        ("node", "node"),
    ] {
        let port = free_port().to_string();
        let script = format!("process.title = '{title}'; require('net').createServer().listen({port}, () => console.log('ready'))");
        let (server, _) = node(dir.path(), &["-e", &script], &[("HELDBY_T", "x")]);
        let s = scan().ok().unwrap();
        let proc = &raw(&s, server.0.id()).proc;
        assert!(!proc.whole, "title {title:?}");
        // not assert_eq: a failure would print the environment
        assert!(
            proc.cmd == [shown],
            "title {title:?}: the command has {} parts",
            proc.cmd.len()
        );
        assert!(proc.env.is_empty());
    }
}

#[test]
fn an_empty_argument_lets_no_env_in() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("serve.mjs"), SERVE).unwrap();
    let (server, _) = node(dir.path(), &["serve.mjs", "", "x"], &[("HELDBY_T", "x")]);
    let s = scan().ok().unwrap();
    let proc = &s.procs[&server.0.id()];
    assert!(proc.whole);
    assert!(
        proc.cmd[1..] == ["serve.mjs", "", "x"],
        "the command has {} parts",
        proc.cmd.len()
    );
    assert!(proc.env.iter().any(|e| e == "HELDBY_T=x"));
}

#[test]
fn a_shared_socket_is_one_row() {
    let dir = tempdir().unwrap();
    std::fs::write(
        dir.path().join("parent.cjs"),
        "const { fork } = require('child_process');
         const server = require('net').createServer().listen(+process.argv[2], () => {
           const child = fork('./child.cjs');
           child.on('message', () => console.log(child.pid));
           child.send('take', server);
         });",
    )
    .unwrap();
    // the socket would keep it running after its parent is killed
    let child = "process.on('message', (m, server) => { global.kept = server; process.send('got') }).on('disconnect', () => process.exit())";
    std::fs::write(dir.path().join("child.cjs"), child).unwrap();
    let port = free_port();
    let (server, child) = node(dir.path(), &["parent.cjs", &port.to_string()], &[]);
    let child: u32 = child.parse().unwrap();
    let s = scan().ok().unwrap();
    let rows: Vec<&Raw> = s.raws.iter().filter(|r| r.ports.contains(&port)).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].proc.pid, server.0.id());
    // Windows names only the one that opened the socket
    if cfg!(unix) {
        assert_eq!(rows[0].pids, [server.0.id(), child]);
    }
    assert!(s.kids(server.0.id()).contains(&child));
    assert_eq!(s.parent(&s.procs[&child]).unwrap().pid, server.0.id());
}

#[test]
fn threads_are_not_processes() {
    let dir = tempdir().unwrap();
    let server = serve(dir.path(), &[free_port()], &[]);
    let s = scan().ok().unwrap();
    assert!(s.procs.contains_key(&server.0.id()));
    assert_eq!(
        s.procs
            .values()
            .filter(|p| p.parent == Some(server.0.id()))
            .count(),
        0
    );
}

#[cfg(unix)]
#[test]
fn a_finished_child_is_not_there() {
    use heldby_lib::scan::alive;
    let dir = tempdir().unwrap();
    let script = "const c = require('child_process').spawn('sleep', ['1']); console.log(c.pid); process.kill(process.pid, 'SIGSTOP')";
    let (parent, child) = node(dir.path(), &["-e", script], &[]);
    let child: u32 = child.parse().unwrap();
    let started = scan().ok().unwrap().procs[&child].started;
    assert!(alive(child, started));
    assert!(!alive(child, started + 1));
    std::thread::sleep(std::time::Duration::from_millis(1500));
    assert_eq!(
        unsafe { libc::kill(child as i32, 0) },
        0,
        "its parent collected it, so this proves nothing"
    );
    let gone = !scan().ok().unwrap().procs.contains_key(&child);
    let dead = !alive(child, started);
    unsafe { libc::kill(parent.0.id() as i32, libc::SIGCONT) };
    assert!(gone && dead);
}

#[test]
fn a_client_is_not_a_holder() {
    let dir = tempdir().unwrap();
    let port = free_port();
    let server = serve(dir.path(), &[port], &[]);
    let _client = TcpStream::connect(("127.0.0.1", port)).unwrap();
    assert_eq!(holder(port), [server.0.id()]);
}

#[cfg(unix)]
#[test]
fn survives_a_deleted_folder() {
    let temp = tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap().join("gone");
    std::fs::create_dir(&dir).unwrap();
    let port = free_port();
    let server = serve(&dir, &[port], &[]);
    std::fs::remove_dir_all(&dir).unwrap();
    let s = scan().ok().unwrap();
    let row = raw(&s, server.0.id());
    assert_eq!(row.ports, [port]);
    assert!(
        row.proc.cwd.is_none() || row.proc.cwd.as_ref() == Some(&dir),
        "{:?}",
        row.proc.cwd
    );
}

#[test]
fn taken_has_every_listener() {
    let dir = tempdir().unwrap();
    let port = free_port();
    let server = serve(dir.path(), &[port], &[]);
    assert!(taken().unwrap().contains(&port));
    assert!(scan().ok().unwrap().taken.contains(&port));
    drop(server);
    assert!(!taken().unwrap().contains(&port));
}
