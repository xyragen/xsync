use clap::{Parser, Subcommand};
use std::path::Path;

use xsync::transfer;
#[cfg(feature = "ssh")]
use xsync::remote::ssh;

/// Command Line Interface for xsync
#[derive(Parser)]
#[command(name = "xsync")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start a file transfer
    Transfer {
        /// Source file or directory
        source: String,
        /// Destination file or directory
        destination: String,
        /// Verbose mode
        #[arg(short, long)]
        verbose: bool,
    },
    /// Synchronize directories
    Sync {
        /// Source directory
        source: String,
        /// Destination directory
        destination: String,
        /// Verbose mode
        #[arg(short, long)]
        verbose: bool,
    },
    /// Transfer a single file over SSH/SFTP
    #[cfg(feature = "ssh")]
    TransferRemote {
        /// Source file
        source: String,
        /// Destination file
        destination: String,
        /// SSH host
        #[arg(long)]
        ssh_host: String,
        /// SSH user
        #[arg(long)]
        ssh_user: String,
        /// SSH port (default: 22)
        #[arg(long, default_value_t = 22)]
        ssh_port: u16,
        /// SSH password (optional)
        #[arg(long)]
        ssh_password: Option<String>,
        /// Verbose mode
        #[arg(short, long)]
        verbose: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Transfer { source, destination, verbose } => {
            let src_path = Path::new(&source);
            let dest_path = Path::new(&destination);

            if verbose {
                println!("XSync Transfer (verbose mode)");
                println!("Source: {}", source);
                println!("Destination: {}", destination);
            }

            if !src_path.exists() {
                eprintln!("\n✗ Source path does not exist: {}", source);
                return;
            }

            if src_path.is_file() {
                match transfer::copy_file(src_path, dest_path) {
                    Ok(_) => {
                        if verbose {
                            println!("\n✓ File transferred successfully");
                        }
                    }
                    Err(e) => {
                        if verbose {
                            eprintln!("\n✗ Error transferring file: {}", e);
                        } else {
                            eprintln!("\nError: {}", e);
                        }
                    }
                }
            } else if src_path.is_dir() {
                match transfer::copy_directory(src_path, dest_path, &mut std::collections::HashSet::new()) {
                    Ok(_) => {
                        if verbose {
                            println!("\n✓ Directory transferred successfully");
                        }
                    }
                    Err(e) => {
                        if verbose {
                            eprintln!("\n✗ Error transferring directory: {}", e);
                        }
                    }
                }
            }
        }
        Commands::Sync { source, destination, verbose } => {
            let src_path = Path::new(&source);
            let dest_path = Path::new(&destination);

            if verbose {
                println!("XSync Sync (verbose mode)");
                println!("Source: {}", source);
                println!("Destination: {}", destination);
            }

            if !src_path.exists() {
                eprintln!("\n✗ Source path does not exist: {}", source);
                return;
            }
            if !dest_path.exists() {
                eprintln!("\n✗ Destination path does not exist: {}", destination);
                return;
            }

            if verbose {
                println!("Mode: one-way (source -> dest)");
            }
            match transfer::sync_directories(src_path, dest_path) {
                Ok(_) => {
                    if verbose {
                        println!("\n✓ Synchronization complete");
                        // Reverse sync for bidirectional effect
                        let _ = transfer::sync_directories(dest_path, src_path);
                    }
                }
                Err(e) => eprintln!("\n✗ Error during synchronization: {}", e),
            }
        }
        #[cfg(feature = "ssh")]
        Commands::TransferRemote {
            source,
            destination,
            ssh_host,
            ssh_user,
            ssh_port,
            ssh_password,
            verbose,
        } => {
            let src_path = Path::new(&source);
            let dest_path = Path::new(&destination);

            if verbose {
                println!("XSync Remote Transfer (verbose mode)");
                println!("Source: {}", source);
                println!("Destination: {}", destination);
                println!("SSH Host: {}", ssh_host);
                println!("SSH User: {}", ssh_user);
            }

            if !src_path.exists() {
                eprintln!("\n✗ Source path does not exist: {}", source);
                return;
            }
            if !src_path.is_file() {
                eprintln!("\n✗ Source path is not a file: {}", source);
                return;
            }

            #[cfg(feature = "ssh")]
            {
                let pwd = ssh_password.as_deref();
                match ssh::connect_ssh(&ssh_host, ssh_port, &ssh_user, pwd) {
                    Ok(session) => {
                        if verbose {
                            println!("Remote SSH connection established");
                        }
                        let remote_path = dest_path
                            .to_str()
                            .expect("Invalid destination path");
                        match ssh::copy_file_to_ssh(src_path, remote_path, &session) {
                            Ok(_) => {
                                if verbose {
                                    println!("\n✓ File transferred successfully to remote");
                                }
                            }
                            Err(e) => {
                                if verbose {
                                    eprintln!("\n✗ Error copying file to remote: {}", e);
                                } else {
                                    eprintln!("\nError: {}", e);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        if verbose {
                            eprintln!("\n✗ Error connecting via SSH: {}", e);
                        } else {
                            eprintln!("\nError: {}", e);
                        }
                    }
                }
            }
        }
    }
}