// Modified for PPim by xiaokelongxia on 2026-11-16: branding and PPToken links; see NOTICE.
fn main() {
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!(
            "cargo:rustc-link-arg-bin=ppim=/MANIFESTINPUT:packaging/windows/ppim.exe.manifest"
        );
        println!("cargo:rustc-link-arg-bin=ppim=/MANIFEST:EMBED");
        println!("cargo:rerun-if-changed=packaging/windows/ppim.rc");
        println!("cargo:rerun-if-changed=packaging/icons/AppIcon.ico");
        embed_resource::compile("packaging/windows/ppim.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
