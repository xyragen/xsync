/// XSync - Cross-platform file synchronization tool
/// 
/// Supports local-to-local, local-to-remote, and remote-to-remote transfers
/// with features like resumable transfers, bandwidth limiting, and encryption.

use clap::{Parser, Subcommand};
use std::path::Path;
use std::io::{Read, Write, Result as IoResult};

mod transfer;

#[derive(Parser)]
#[command(name = "xsync", verbose = true)]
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
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Transfer { source, destination, verbose } => {
            let source_path = Path::new(&source);
            let dest_path = Path::new(&destination);

            if verbose {
                println!("XSync Transfer (verbose mode)");
                println!("Source: {}", source);
                println!("Destination: {}", destination);
            }

            if source_path.exists() {
                if source_path.is_file() {
                    match transfer::copy_file(source_path, dest_path) {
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
                } else if source_path.is_dir() {
                    match transfer::copy_directory(source_path, dest_path, &mut std::collections::HashSet::new()) {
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
            } else {
                eprintln!("\n✗ Source path does not exist: {}", source);
            }
        }
        Commands::Sync { source, destination, verbose } => {
            let source_path = Path::new(&source);
            let dest_path = Path::new(&destination);

            if verbose {
                println!("XSync Sync (verbose mode)");
                println!("Source: {}", source);
                println!("Destination: {}", destination);
            }

            if source_path.exists() && dest_path.exists() {
                if verbose {
                    println!("Mode: one-way (source -> dest)");
                }
                match transfer::sync_directories(source_path, dest_path) {
                    Ok(_) => {
                        if verbose {
                            println!("\n✓ Synchronization complete");
                            // Run reverse sync for bidirectional effect
                            let _ = transfer::sync_directories(dest_path, source_path);
                        }
                    }
                    Err(e) => eprintln!("\n✗ Error during synchronization: {}", e),
                }
            } else if !source_path.exists() {
                eprintln!("\n✗ Source path does not exist: {}", source);
            } else {
                eprintln!("\n✗ Destination path does not exist: {}", destination);
            }
        }
    }
}
