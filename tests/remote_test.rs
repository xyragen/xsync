#![cfg(feature = "ssh")]

use xsync::remote::ssh;
use std::path::{Path, PathBuf};
use std::fs;

// Helper to construct temporary file for testing
fn create_temp_file(content: &[u8]) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push("xsync_remote_test_file.tmp");
    fs::write(&dir, content).expect("Failed to write temp file");
    dir
}

fn get_env_var(name: &str) -> Option<String> {
    std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
}

#[test]
fn test_connect_ssh_invalid_host() {
    // Attempt to connect to an invalid host and ensure it fails.
    let result = ssh::connect_ssh("127.0.0.2", 22, "invalid_user", None);
    assert!(result.is_err(), "Connecting to an invalid host should return error");
}

// The following integration test requires an SSH server reachable via
// environment variables. Uncomment these if a test SSH server is available.
//
// Environment variables:
//   TEST_SSH_HOST: hostname or IP of SSH host.
//   TEST_SSH_USER: username.
//   TEST_SSH_PASSWORD: password for authentication.
//   REMOTE_DIR: remote directory path where to copy files.
// Ensure the remote directory exists and is writable.

#[cfg(any())]
#[test]
fn test_copy_file_to_ssh() {
    let host = get_env_var("TEST_SSH_HOST").expect("TEST_SSH_HOST not set");
    let user = get_env_var("TEST_SSH_USER").expect("TEST_SSH_USER not set");
    let password = get_env_var("TEST_SSH_PASSWORD").expect("TEST_SSH_PASSWORD not set");
    let remote_dir = get_env_var("REMOTE_DIR").expect("REMOTE_DIR not set");
    let tmp_file = create_temp_file(b"test payload");
    let mut session = ssh::connect_ssh(&host, 22, &user, Some(&password)).expect("SSH connection failed");
    let remote_path = format!("{}/test_remote_payload.tmp", remote_dir);
    ssh::copy_file_to_ssh(&tmp_file, &remote_path, &session).expect("Failed to copy file to SSH host");
    // Clean up local temp file
    std::fs::remove_file(&tmp_file).expect("Failed to remove temp file");
    // The test should be extended to read the remote file back to verify
    // content if the SSH server supports file reading via SFTP.
}
