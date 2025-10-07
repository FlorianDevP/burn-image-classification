fn main() {
    // fix duckdb related linker issues on windows: https://github.com/duckdb/duckdb-rs/issues/544
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-link-search=native=C:\\Windows\\System32");
        println!("cargo:rustc-link-lib=Rstrtmgr");
    }
}