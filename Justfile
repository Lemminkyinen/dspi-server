develop:
    cd web && deno task build
    RUST_LOG=info cargo run -r
