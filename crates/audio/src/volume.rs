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

/// Processos com som saindo agora (sessão ativa no mixer) em qualquer
/// saída de áudio ligada. Serve para achar quem toca de fato a música.
pub fn active_audio_pids() -> Vec<u32> {
    use windows::Win32::Media::Audio::{AudioSessionStateActive, DEVICE_STATE_ACTIVE};
    let mut out = Vec::new();
    unsafe {
        let Ok(devices) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return out;
        };
        let Ok(list) = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return out;
        };
        for d in 0..list.GetCount().unwrap_or(0) {
            let Ok(device) = list.Item(d) else {
                continue;
            };
            let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let Ok(sessions) = manager.GetSessionEnumerator() else {
                continue;
            };
            for i in 0..sessions.GetCount().unwrap_or(0) {
                let Ok(control) = sessions.GetSession(i) else {
                    continue;
                };
                if control.GetState().ok() != Some(AudioSessionStateActive) {
                    continue;
                }
                let Ok(control) = control.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                // Sons do sistema (PID 0) não são de aplicativo nenhum.
                if let Ok(pid) = control.GetProcessId()
                    && pid != 0
                    && !out.contains(&pid)
                {
                    out.push(pid);
                }
            }
        }
    }
    out
}
