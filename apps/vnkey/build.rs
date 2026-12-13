use std::env;

fn main() {
    println!("cargo:rerun-if-changed=assets/vnkey.rc");
    println!("cargo:rerun-if-changed=assets/icons/vnkey.ico");

    // The local Windows GNU toolchain has no windres or rc. CI uses MSVC
    // with the Windows SDK, so only that target compiles PE resources.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }

    let version = env!("CARGO_PKG_VERSION");
    let major = env!("CARGO_PKG_VERSION_MAJOR");
    let minor = env!("CARGO_PKG_VERSION_MINOR");
    let patch = env!("CARGO_PKG_VERSION_PATCH");
    let macros = [
        format!("VERSION_NUMBER={major},{minor},{patch},0"),
        format!("VERSION_STRING=L\"{version}\""),
    ];
    embed_resource::compile_for("assets/vnkey.rc", ["vnkey"], macros)
        .manifest_required()
        .expect("could not embed the VnKeyHT icon and version information");
}
