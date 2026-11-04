//! Builds the vendored Swiss Ephemeris C source into a static library.

fn main() {
    let dir = "vendor/swisseph";
    let sources = ["sweph.c", "swephlib.c", "swedate.c", "swehouse.c", "swejpl.c", "swemmoon.c", "swemplan.c", "swecl.c", "swehel.c"];
    let mut build = cc::Build::new();
    build.include(dir);
    for source in sources {
        build.file(format!("{dir}/{source}"));
    }
    // One shared state for the library. The Rust side guards every call with one lock.
    // Why: with thread-local state, each thread must set the ephemeris path again.
    build.define("TLSOFF", None);
    build.define("_CRT_SECURE_NO_WARNINGS", None);
    // The C source is not ours. Its warnings are not our work to fix.
    build.warnings(false);
    build.compile("swe");
    println!("cargo:rerun-if-changed={dir}");
}
