// Remote transfer utilities (SSH/SFTP).
// This module is optional and only compiled when the `ssh` feature is enabled.

#[cfg(feature = "ssh")]
pub mod ssh {
    use std::fs::File;
    use std::io::{self, Read, Write};
    use std::net::TcpStream;
    use std::path::Path;
    use std::time::Duration;

    /// Establish an SSH session to the specified host.
    ///
    /// `host`: hostname or IP of the remote server.
    /// `port`: SSH port, typically 22.
    /// `user`: username for authentication.
    /// `password`: optional password; if omitted, authentication will fail.
    ///
    /// Returns a connected `ssh2::Session`.
    pub fn connect_ssh(
        host: &str,
        port: u16,
        user: &str,
        password: Option<&str>,
    ) -> Result<ssh2::Session, ssh2::Error> {
        let address = format!("{}:{}", host, port);
        let stream = TcpStream::connect(address)?;
        // Set a short timeout for demonstration purposes.
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;

        let mut session = ssh2::Session::new().unwrap();
        session.set_tcp_stream(stream);
        session.handshake()?;

        if let Some(pwd) = password {
            session.userauth_password(user, pwd)?;
        } else {
            return Err(ssh2::Error::from_msg(ssh2::ErrorKind::Session, "SSH authentication requires a password"));
        }

        if session.authenticated() {
            Ok(session)
        } else {
            Err(ssh2::Error::from_msg(ssh2::ErrorKind::Session, "SSH authentication failed"))
        }
    }

    /// Copy a local file to a remote file via SFTP.
    pub fn copy_file_to_ssh(local: &Path, remote: &str, ssh: &ssh2::Session) -> Result<(), ssh2::Error> {
        let sftp = ssh.sftp()?;
        let mut local_file = File::open(local)?;
        let mut remote_file = sftp.create(remote)?;
        let mut buffer = [0u8; 8192];
        loop {
            let n = local_file.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            remote_file.write_all(&buffer[..n])?;
        }
        Ok(())
    }

    /// Copy a remote file to a local file via SFTP.
    pub fn copy_file_from_ssh(local: &Path, remote: &str, ssh: &ssh2::Session) -> Result<(), ssh2::Error> {
        let sftp = ssh.sftp()?;
        let mut remote_file = sftp.open(remote)?;
        let mut local_file = File::create(local)?;
        let mut buffer = [0u8; 8192];
        loop {
            let n = remote_file.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            local_file.write_all(&buffer[..n])?;
        }
        Ok(())
    }
}