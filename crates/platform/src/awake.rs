//! Tela sempre acesa: enquanto ligado, o Windows não apaga a tela nem põe o
//! computador para dormir por falta de uso.

use windows::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};

/// Liga ou desliga. O pedido é da thread que chama e acaba com ela: ao
/// fechar o programa, tudo volta ao normal. `false` = o Windows recusou.
pub fn keep(on: bool) -> bool {
    let flags = if on {
        ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    unsafe { SetThreadExecutionState(flags).0 != 0 }
}
