//! With the real Docker, only when HELDBY_DOCKER=1. Touches nothing but its own containers, by their full id.
//! A run that is killed can leave containers called heldby-test-*. None of them comes back after a restart of Docker.

mod common;

use common::free_port;
use heldby_lib::docker::{kill, list, memory, opener, start, stop, Container, Docker};
use heldby_lib::scan::{scan, taken};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

const LONG: Duration = Duration::from_secs(30);

fn wanted() -> bool {
    let wanted = std::env::var("HELDBY_DOCKER").is_ok_and(|v| v == "1");
    if !wanted {
        eprintln!("skipped: HELDBY_DOCKER=1 runs it");
    }
    wanted
}

fn docker(args: &[&str]) -> String {
    let done = Command::new("docker").args(args).output().unwrap();
    let error = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{error}");
    String::from_utf8(done.stdout).unwrap().trim().into()
}

/// A container of the test, removed with its volume when the test is over, also after a failure.
struct Own {
    id: String,
    name: String,
    port: u16,
}

impl Own {
    fn new(options: &[&str], command: &[&str]) -> Own {
        let port = free_port();
        let name = format!("heldby-test-{}-{port}", std::process::id());
        let publish = format!("{port}:6379");
        let args = ["create", "--name", &name, "-p", &publish];
        let id = docker(&[&args, options, &["redis:8-alpine"], command].concat());
        assert_eq!(id.len(), 64);
        Own { id, name, port }
    }

    fn start(self) -> Own {
        docker(&["start", &self.id]);
        self
    }

    fn found(&self) -> Option<Container> {
        let Docker::Ready(all) = list(LONG) else {
            panic!("docker does not answer")
        };
        all.into_iter().find(|c| c.id == self.id)
    }

    fn open(&self) -> bool {
        taken().unwrap().contains(&self.port)
    }

    fn until_open(&self, open: bool) {
        let end = Instant::now() + LONG;
        while self.open() != open {
            assert!(Instant::now() < end, "the port should be open: {open}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["rm", "-f", "-v", &self.id])
            .output();
    }
}

#[test]
fn stops_one_and_starts_it_again() {
    if !wanted() {
        return;
    }
    let own = Own::new(&[], &[]).start();
    let c = own.found().expect("not in the list");
    // Podman says where it is from too
    assert!(c.name == own.name && c.image.ends_with("redis:8-alpine"));
    assert_eq!(c.ports, [own.port]);
    assert!(["SIGTERM", "15"].contains(&&*c.signal)); // a number in Podman
    assert!(c.cmd.iter().any(|a| a == "redis-server") && !c.rm);
    let now = SystemTime::UNIX_EPOCH.elapsed().unwrap().as_secs();
    // the clock of the virtual machine can be a little off
    assert!(c.started.abs_diff(now) < 300);
    assert!(memory(&c.host)[&c.id] > 0);
    assert!(stop(&c, None).unwrap());
    own.until_open(false);
    assert!(own.found().is_none());
    docker(&["info"]);
    // it is stopped already, so that is what was asked for
    assert!(stop(&c, Some(LONG)).unwrap());
    kill(&c).unwrap();
    start(&c).unwrap();
    own.until_open(true);
    assert!(own.found().is_some());
}

#[test]
fn asks_and_does_not_force() {
    if !wanted() {
        return;
    }
    let deaf = "trap '' TERM; for i in $(seq 120); do sleep 1; done";
    let own = Own::new(&["--entrypoint", "sh"], &["-c", deaf]).start();
    let c = own.found().expect("not in the list");
    let from = Instant::now();
    assert!(!stop(&c, Some(Duration::from_secs(2))).unwrap());
    assert!(from.elapsed() >= Duration::from_secs(2));
    assert!(own.found().is_some() && own.open());
    kill(&c).unwrap();
    own.until_open(false);
}

#[test]
fn a_polite_stop_lasts() {
    if !wanted() {
        return;
    }
    // not `always`, which would outlive a killed test run
    let fails = "trap 'exit 1' TERM; for i in $(seq 120); do sleep 0.1; done";
    let options = ["--restart", "on-failure", "--entrypoint", "sh"];
    let own = Own::new(&options, &["-c", fails]).start();
    let c = own.found().expect("not in the list");
    // it does come back when it ends by itself
    let _ = Command::new("docker")
        .args(["exec", &own.id, "kill", "-TERM", "1"])
        .output();
    let count = ["inspect", "--format", "{{.RestartCount}}", &own.id];
    let end = Instant::now() + LONG;
    while docker(&count) != "1" || own.found().is_none() {
        assert!(Instant::now() < end, "it does not come back");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(stop(&c, Some(LONG)).unwrap());
    std::thread::sleep(Duration::from_secs(5));
    assert!(own.found().is_none() && !own.open());
    assert_eq!(docker(&count), "1");
}

#[test]
fn a_signal_that_forces_is_not_polite() {
    if !wanted() {
        return;
    }
    let own = Own::new(&["--stop-signal", "SIGKILL"], &[]).start();
    let c = own.found().expect("not in the list");
    assert!(!stop(&c, Some(Duration::from_secs(2))).unwrap());
    assert!(own.found().is_some() && own.open());
}

#[test]
fn a_paused_one_can_be_stopped() {
    if !wanted() {
        return;
    }
    let own = Own::new(&[], &[]).start();
    docker(&["pause", &own.id]);
    let c = own.found().expect("not in the list");
    assert_eq!(c.ports, [own.port]);
    assert!(stop(&c, Some(LONG)).unwrap());
    own.until_open(false);
}

#[cfg(unix)]
#[test]
fn a_docker_that_hangs_does_not_take_a_minute() {
    if !wanted() {
        return;
    }
    // takes the call and never says anything
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("docker.sock");
    let _hangs = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let own = Own::new(&[], &[]).start();
    let c = Container {
        host: format!("unix://{}", socket.display()),
        ..own.found().expect("not in the list")
    };
    let from = Instant::now();
    let fail = stop(&c, Some(Duration::from_secs(1))).unwrap_err();
    assert_eq!(fail.code, "docker_failed");
    assert!(from.elapsed() < LONG, "{:?}", from.elapsed());
}

#[test]
fn knows_the_command_that_holds_it_open() {
    if !wanted() {
        return;
    }
    let own = Own::new(&["--rm"], &[]);
    let mut attached = Command::new("docker")
        .args(["start", "-a", &own.id])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    own.until_open(true);
    let c = own.found().expect("not in the list");
    assert!(c.rm);
    assert_eq!(opener(&c, &scan().ok().unwrap()), Some(attached.id()));
    // it is gone afterwards, not only stopped
    assert!(stop(&c, Some(LONG)).unwrap());
    attached.wait().unwrap();
    assert_eq!(start(&c).unwrap_err().code, "docker_failed");
}
