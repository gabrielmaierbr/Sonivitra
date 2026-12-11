//! Nada a executar: o trabalho é a compilação dos dicionários, feita pelos
//! scripts de compilação das dependências (veja o Cargo.toml).

fn main() {
    println!(
        "{} {}, {} {}",
        lindera_unidic::DICTIONARY_NAME,
        lindera_unidic::get_version(),
        lindera_cc_cedict::DICTIONARY_NAME,
        lindera_cc_cedict::get_version()
    );
}
