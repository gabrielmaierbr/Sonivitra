//! Incorpora o ícone ao executável.

fn main() {
    println!("cargo:rerun-if-changed=sonivitra.rc");
    println!("cargo:rerun-if-changed=../assets/Sonivitra.ico");
    embed_resource::compile("sonivitra.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("falha ao compilar os recursos do Windows");
}
