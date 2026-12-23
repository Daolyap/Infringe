//! Windows: put the icon (assets/icon/infringe.ico, made by `infringe --icon assets/icon`) into
//! the exe, so Explorer, the taskbar and Steam show it. Nothing to do elsewhere.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/infringe.rc");
    println!("cargo:rerun-if-changed=assets/icon/infringe.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // A missing resource compiler only costs the icon, never the build.
        if let Err(e) = embed_resource::compile("assets/icon/infringe.rc", embed_resource::NONE).manifest_optional() {
            println!("cargo:warning=the exe icon was not embedded: {}", e);
        }
    }
}
