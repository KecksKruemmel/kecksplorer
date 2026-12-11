use std::path::Path;

fn main() {
    let exe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/release/kecksplorer.exe");
    println!("cargo:rerun-if-changed={}", exe.display());
    println!("cargo:rerun-if-changed=../assets/setup.rc");
    if !exe.exists() {
        panic!("Erst `cargo build --release -p kecksplorer` ausführen, der Installer bettet die fertige App ein.");
    }
    println!("cargo:rustc-env=KECKSPLORER_EXE={}", exe.canonicalize().unwrap().display());
    embed_resource::compile("../assets/setup.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
