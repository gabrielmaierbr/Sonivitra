//! `sonivitra-diag` — ferramenta de diagnóstico do Sonivitra.
//!
//! Verifica, no Windows real, as integrações das quais o aplicativo depende:
//! sessões de mídia, captura de áudio por processo, widgets no desktop e na barra.
//! Útil para reproduzir problemas e para validar novas versões do Windows.

mod audio;
mod desktop;
mod media;
mod probe;
mod report;
mod taskbar;
mod wallpaper;

const USAGE: &str = "\
uso: sonivitra-diag <comando> [argumentos]

comandos:
  media [segundos]                      lista sessões de mídia e o processo associado
  media <play|pause|next|prev> <app>    envia um comando à sessão do aplicativo
  media watch [segundos]                eventos de sessão, faixa, capa e estado
  audio <pid> [segundos]                mostra o nível do áudio de um processo
  desktop <behind|above|owned> [...]    widget de teste no desktop e verificações
                                        (detalhes: sonivitra-diag desktop)
  taskbar [--items]                     posição, estado e espaços livres da barra de tarefas
  taskbar overlay [...]                 widget sobreposto ao espaço livre da barra e verificações
  taskbar pair [--count n]              vários widgets dividindo a barra e verificações
  wallpaper                             papel de parede de cada monitor e a cor tirada dele
  report [--full]                       roda as verificações e grava sonivitra-relatorio-<build>.txt";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or(&[]);
    let result = match args.first().map(String::as_str) {
        Some("media") => media::run(rest),
        Some("audio") => {
            audio::run(rest);
            Ok(())
        }
        Some("desktop") => desktop::run(rest),
        Some("taskbar") => taskbar::run(rest),
        Some("wallpaper") => {
            wallpaper::run(rest);
            Ok(())
        }
        Some("report") => report::run(rest),
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}
