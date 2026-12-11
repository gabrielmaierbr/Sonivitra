//! Volume de um aplicativo no mixer do Windows (o mesmo controle do
//! "Mixer de volume"): muda o som do aplicativo inteiro, não o do sistema.

use windows::Win32::Media::Audio::{
    IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume,
    MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::Interface;

/// Soma `delta` (de -1 a 1) ao volume das sessões de áudio destes processos
/// no dispositivo de saída padrão. Devolve o volume novo (0 a 1), ou `None`
/// se nenhum deles tem som aberto.
pub fn change_app_volume(pids: &[u32], delta: f32) -> Option<f32> {
    unsafe {
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None).ok()?;
        let sessions = manager.GetSessionEnumerator().ok()?;
        let mut result = None;
        for i in 0..sessions.GetCount().ok()? {
            let Ok(control) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(control) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = control.GetProcessId() else {
                continue;
            };
            if !pids.contains(&pid) {
                continue;
            }
            let Ok(volume) = control.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let Ok(now) = volume.GetMasterVolume() else {
                continue;
            };
            // O mesmo valor em todas as sessões do aplicativo: a primeira manda.
            let level = *result.get_or_insert((now + delta).clamp(0.0, 1.0));
            let _ = volume.SetMasterVolume(level, std::ptr::null());
            if level > 0.0 {
                let _ = volume.SetMute(false, std::ptr::null());
            }
        }
        result
    }
}
