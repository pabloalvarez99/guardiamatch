fn main() {
    // SQLx embeds migrations at compile time; new files must invalidate the binary.
    println!("cargo:rerun-if-changed=migrations");
}
