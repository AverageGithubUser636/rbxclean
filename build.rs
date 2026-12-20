fn main() {
    // rustc embeds the default Windows app manifest on MSVC; embedding rbxclean.manifest
    // through the .rc as well would duplicate MANIFEST resource 1 and fail the link.
    println!("cargo:rerun-if-changed=rbxclean.rc");
    println!("cargo:rerun-if-changed=rbxclean.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("rbxclean.rc", embed_resource::NONE)
            .manifest_required()
            .expect(
                "failed to compile Windows resources (rc.exe from the Windows SDK is required)",
            );
    }
}
