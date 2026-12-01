//! The real binary: `rust-gateway run --config` serves the management API,
//! and `deploy` and `apply` work against it.

use crate::support::*;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rust-gateway"))
}

async fn start(dir: &std::path::Path) -> (Running, u16, u16) {
    let (traffic, management) = (free_port(), free_port());
    let config = format!(
        "organization: {ORG}\ntraffic: {{listen: '127.0.0.1:{traffic}'}}\n\
         management: {{listen: '127.0.0.1:{management}', admin_token: {TOKEN}}}\n\
         data_dir: {}\nstore: {{records: file}}\nenvironments: [test]\n\
         env_groups: [{{name: default, hostnames: [127.0.0.1], environments: [test]}}]\n",
        dir.join("data").display()
    );
    let path = dir.join("gateway.yaml");
    std::fs::write(&path, config).unwrap();
    let running = Running(
        binary()
            .args(["run", "--config"])
            .arg(&path)
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(("127.0.0.1", management))
            .await
            .is_ok()
        {
            return (running, traffic, management);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the management port never opened");
}

/// examples/config/apigee, with the target servers on `port`.
fn apigee_config(dir: &std::path::Path, port: u16) -> std::path::PathBuf {
    let copy = dir.join("apigee");
    for sub in ["org", "env/test", "api/weatherapi"] {
        let from = example("config/apigee").join(sub);
        std::fs::create_dir_all(copy.join(sub)).unwrap();
        for entry in std::fs::read_dir(&from).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path)
                .unwrap()
                .replace("8081", &port.to_string());
            std::fs::write(copy.join(sub).join(path.file_name().unwrap()), text).unwrap();
        }
    }
    copy
}

fn cli(args: &[&str], management: u16) -> std::process::Output {
    let url = format!("http://127.0.0.1:{management}");
    binary()
        .args(args)
        .args(["--url", &url, "--org", ORG])
        .env("GW_ADMIN_TOKEN", TOKEN)
        .output()
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_binary_runs_and_deploy_and_apply_drive_it() {
    let dir = tempfile::tempdir().unwrap();
    let (_running, traffic, management) = start(dir.path()).await;
    let backend = gw_testkit::MockBackend::start().await;
    let config = apigee_config(dir.path(), backend.addr().port());
    let applied = cli(&["apply", config.to_str().unwrap()], management);
    assert!(
        applied.status.success(),
        "{}",
        String::from_utf8_lossy(&applied.stderr)
    );

    let bundle = example("weatherapi");
    let deployed = cli(
        &["deploy", bundle.to_str().unwrap(), "--env", "test"],
        management,
    );
    assert!(
        deployed.status.success(),
        "{}",
        String::from_utf8_lossy(&deployed.stderr)
    );
    assert!(String::from_utf8_lossy(&deployed.stdout).contains("deployed revision 1"));

    let url = format!("http://127.0.0.1:{traffic}/v1/weather/current?apikey=imported-weather-key");
    let reply = || async {
        reqwest::get(&url)
            .await
            .map(|r| r.status().as_u16())
            .unwrap_or(0)
    };
    assert!(
        eventually(|| async { reply().await == 200 }).await,
        "the imported key works"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sigterm_stops_the_binary_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let (mut running, traffic, _management) = start(dir.path()).await;
    let pid = running.0.id().to_string();
    let signalled = Command::new("kill").args(["-TERM", &pid]).status().unwrap();
    assert!(signalled.success());

    let mut exited = None;
    for _ in 0..100 {
        exited = running.0.try_wait().unwrap();
        if exited.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        exited.is_some_and(|status| status.success()),
        "exit: {exited:?}"
    );
    let refused = tokio::net::TcpStream::connect(("127.0.0.1", traffic)).await;
    assert!(refused.is_err(), "the traffic port is still open");
}
