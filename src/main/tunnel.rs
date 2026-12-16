use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use super::config::TunnelConfig;

/// Supervise the optional external tunnel process (e.g. cloudflared) from inside the gateway.
/// The child inherits the gateway's lifetime; if it exits unexpectedly it is restarted with a
/// bounded backoff until the gateway shuts down.
pub(super) fn spawn_supervisor(config: TunnelConfig, shutdown: CancellationToken) {
    if !config.enabled {
        return;
    }
    tokio::spawn(async move {
        let mut backoff_secs = 1u64;
        loop {
            if shutdown.is_cancelled() {
                return;
            }
            let mut command = Command::new(&config.binary);
            match &config.config {
                Some(path) => {
                    command
                        .arg("tunnel")
                        .arg("--config")
                        .arg(path)
                        .arg("run")
                        .arg(&config.name);
                }
                None => {
                    command.arg("tunnel").arg("run").arg(&config.name);
                }
            }
            command.stdin(Stdio::null());
            #[cfg(unix)]
            {
                command.process_group(0);
            }
            match command.spawn() {
                Ok(mut child) => {
                    backoff_secs = 1;
                    eprintln!(
                        "gemlatch tunnel supervisor started: {} (pid={})",
                        config.name,
                        child.id().unwrap_or(0)
                    );
                    let result = tokio::select! {
                        _ = shutdown.cancelled() => {
                            let _ = child.kill().await;
                            let _ = child.wait().await;
                            return;
                        }
                        status = child.wait() => status,
                    };
                    match result {
                        Ok(status) => {
                            eprintln!(
                                "gemlatch tunnel supervisor: child exited with {status}; restarting in {backoff_secs}s"
                            );
                        }
                        Err(error) => {
                            eprintln!("gemlatch tunnel supervisor: wait error: {error}");
                        }
                    }
                }
                Err(error) => {
                    eprintln!(
                        "gemlatch tunnel supervisor: failed to spawn {}: {error}",
                        config.binary
                    );
                }
            }
            tokio::select! {
                _ = shutdown.cancelled() => return,
                _ = tokio::time::sleep(Duration::from_secs(backoff_secs)) => {}
            }
            backoff_secs = (backoff_secs * 2).min(30);
        }
    });
}
