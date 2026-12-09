yr YEAR:
    RUSTFLAGS="-C target-cpu=native" cargo run --release --bin=y{{YEAR}} -- data/y{{YEAR}}

dbg YEAR:
    cargo run --bin=y{{YEAR}} -- data/y{{YEAR}}

check:
    cargo clippy

clean:
    cargo clean

update:
    cargo upgrade -i && cargo update
