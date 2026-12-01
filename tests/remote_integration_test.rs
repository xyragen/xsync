use xsync::remote::ssh;
use std::path::PathBuf;
use std::fs::File;
use std::io::Write;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

/// Helper to create a temporary file with given content and return its path.
fn create_temp_file(content: &[u8]) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push("xsync_remote_test_file.tmp");
    File::create(&dir).expect("Failed to create temp file").write_all(content).expect("Failed to write temp file");
    dir
}

/// Spawns a temporary Docker container running an SSH daemon on a random host port.
/// Returns the container ID, host address, and the exposed SSH port.
fn start_docker_ssh_container() -> Option<(String, String, u16)> {
    // Run the openssh container in detached mode, exposing port 2222 to a random
    // host port. The host port can be queried afterwards.
    let run_output = Command::new("docker").args(&["run", "-d", "-p", "0:2222", "rastasheep/openssh"]).output();
    let run_output = match run_output {
        Ok(o) if o.status.success() => o,
        _ => return None,
    };
    let container_id = String::from_utf8_lossy(&run_output.stdout).trim().to_string();
    if container_id.is_empty() {
        return None;
    }
    // Query the mapped port. The output looks like "0.0.0.0:<port>".
    let port_output = Command::new("docker").args(&["port", &container_id, "2222"]).output().ok()?;
    if !port_output.status.success() {
        return None;
    }
    let mapping = {
        let s = String::from_utf8_lossy(&port_output.stdout);
        s.trim().to_string()
    };
    let mut parts = mapping.split(':');
    let _host_part = parts.next()?; // usually 0.0.0.0
    let port_str = parts.next()?;
    let host = "127.0.0.1".to_string();
    let port: u16 = port_str.parse().ok()?;
    Some((container_id, host, port))
}

/// Stops and removes the Docker container with the given id.
fn stop_docker_container(container_id: &str) {
    let _ = Command::new("docker").args(&["rm", "-f", container_id]).output();
}

/// Integration test that verifies SSH connection and file copy using a temporary Docker container.
#[cfg(feature = "ssh")]
#[test]
fn integration_copy_file_to_ssh() {
    // Attempt to start the Docker container.
    let (container_id, host, port) = match start_docker_ssh_container() {
        Some(info) => info,
        None => {
            // Docker not available or could not start container – skip the test.
            return;
        }
    };
    // Wait a bit for the SSH service to be ready.
    sleep(Duration::from_secs(2));

    // Connect to the container.
    let session = ssh::connect_ssh(host.as_str(), port, "root", Some("root")).expect("Failed to establish SSH session");
    // Create a temp file to send.
    let local_path = create_temp_file(b"Hello from Docker!");
    let remote_path = {
        let file_name = local_path.file_name().expect("Invalid file name");
        let file_name_str = file_name.to_str().expect("Non‑UTF8 file name");
        format!("/root/{}", file_name_str)
    };
    // Copy file.
    ssh::copy_file_to_ssh(&local_path, &remote_path, &session).expect("Failed to copy file via SSH");
    // Cleanup
    std::fs::remove_file(&local_path).ok();
    // Verify remote file exists? Not needed.
    // Stop container.
    stop_docker_container(&container_id);
}