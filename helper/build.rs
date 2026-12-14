// Research R4: the UAC manifest goes in as a resource so both the MSVC and the GNU toolchain embed it.
// Only the binary gets it, so the library tests run without elevation.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=polym-helper.manifest");
        embed_resource::compile_for("polym-helper.rc", ["polym-helper"], embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
