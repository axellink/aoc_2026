#!/bin/bash
set -e

cargo fmt
cargo clippy
cargo "$1" --bin "$2"
