# xsync CLI Usage Guide

`xsync` is a lightweight command‑line tool for synchronising files across local
directories, network mounts, and SSH‑backed servers. The project ships with a
feature‑gated implementation that relies on the `ssh2` crate for SFTP
operations when the `ssh` feature is enabled.

## Building the project locally

```bash
$ cargo build --release --features ssh
```

The binary will be available in `target/release/xsync`.

## Docker image

A pre‑built Docker image is available as part of the repository. The Dockerfile
uses the official Rust image, installs the required OpenSSL and libssh2
development libraries, and builds the release binary with SSH support.

```bash
$ docker build -t xsync:latest .
$ docker run --rm -it xsync:latest --help
```

## Usage examples

### 1. Local file copy

```bash
$ xsync --local /src/file.txt /dst/file.txt
```

Copies a single local file to a destination path.  If the destination path
points to a directory, the file is copied inside that directory with the
original file name.

### 2. Directory sync

```bash
$ xsync --sync /src/dir /dst/dir
```

Synchronises the contents of the source directory to the target directory.
Both directories are created if they don't already exist.

### 3. SSH‑based transfer

```bash
$ xsync --ssh host.example.com:22 user --password "secret" --remote /remote/dir
$ xsync --ssh host.example.com:22 user --source /local/file.txt --remote /remote/file.txt
```

The first command creates an SSH connection to the remote host and ensures the
remote directory exists.  The second command uploads a local file to the
remote SSH server using SFTP.

> **NOTE**: The SSH functionality is optional; compile the binary with the
> `ssh` feature (`--features ssh`) for full support.

## Environment variables

The binary reads the following environment variables if provided:

| Variable | Description |
|----------|------------|
| `XSYNC_LOG` | Sets the global log level for `env‑logger` (e.g., `debug`). |

## Extending the CLI

The source code is intentionally modular:

* `src/lib.rs` – Public API surface.
* `src/local.rs` – Local file/directory operations.
* `src/remote.rs` – SSH/SFTP operations (feature gated).
* `src/transfer.rs` – Copy logic with progress tracking.

Adding new commands is a matter of adding a new sub‑module and hooking it
into `src/main.rs`.

---

Generated with ❤️ by the xsync developers.