$ErrorActionPreference = "Stop"

Set-Location $PSScriptRoot\..

cargo test
cargo run -- --input "我想把上周买的那双运动鞋退了"

