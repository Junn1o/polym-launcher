// Research R4: the UAC manifest goes in as a resource so both the MSVC and the GNU toolchain embed it.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=polym-helper.manifest");
        embed_resource::compile("polym-helper.rc", embed_resource::NONE).manifest_required().unwrap();
    }
}