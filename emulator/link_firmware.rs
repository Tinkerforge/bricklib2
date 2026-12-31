fn main() {
    let firmware = std::env::var("FIRMWARE_OBJECT").expect("Use build.py to build this part");

    println!("cargo:rerun-if-env-changed=FIRMWARE_OBJECT");
    println!("cargo:rerun-if-changed={firmware}");
    println!("cargo:rustc-link-arg={firmware}");
}
