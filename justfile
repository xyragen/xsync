# justfile for XSync

default: help

help:
    @just --list

# Setup commands
setup:
    @cargo build

# Test commands
test:
    @cargo test

# Build commands
build:
    @cargo build --release

# Run commands
run:
    @cargo run
