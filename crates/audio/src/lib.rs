//! WASAPI Process Loopback: análise local por processo e processos filhos.
//!
//! Privacidade: o áudio nunca é gravado em disco nem enviado; é analisado só em memória.

pub mod volume;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIOCLIENT_ACTIVATION_PARAMS,
    AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
    AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync,
    IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
    IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVEFORMATEX,
};
use windows::Win32::Media::KernelStreaming::WAVE_FORMAT_EXTENSIBLE;
use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{Interface, Ref, implement};

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;

/// Bloco de áudio entregue ao consumidor: amostras float intercaladas (estéreo).
pub struct AudioBlock<'a> {
    pub samples: &'a [f32],
    /// `true` quando o Windows sinalizou silêncio (AUDCLNT_BUFFERFLAGS_SILENT).
    pub silent: bool,
}

// `#[implement]` já responde a IAgileObject (exigido pelo ActivateAudioInterfaceAsync).
#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Completion(mpsc::Sender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Completion_Impl {
    fn ActivateCompleted(
        &self,
        _op: Ref<IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

/// Cliente de captura ativo de um processo.
struct Session {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    event: HANDLE,
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.event);
        }
    }
}

/// Ativa a captura por processo (o processo e seus filhos) e inicia o fluxo.
fn open(pid: u32) -> windows::core::Result<Session> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

        let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: pid,
                    ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                },
            },
        };
        // ManuallyDrop: o blob aponta para `params` na pilha; o Drop do PROPVARIANT
        // chamaria PropVariantClear e tentaria liberá-lo (corrupção de heap, 0xC0000374).
        let prop = std::mem::ManuallyDrop::new(PROPVARIANT {
            Anonymous: PROPVARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                    vt: VT_BLOB,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: PROPVARIANT_0_0_0 {
                        blob: BLOB {
                            cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                            pBlobData: &mut params as *mut _ as *mut u8,
                        },
                    },
                }),
            },
        });

        let (tx, rx) = mpsc::channel();
        let handler: IActivateAudioInterfaceCompletionHandler = Completion(tx).into();
        let op = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&*prop as *const PROPVARIANT),
            &handler,
        )?;
        rx.recv_timeout(Duration::from_secs(5)).map_err(|_| {
            windows::core::Error::new(
                windows::core::HRESULT(0x8000_000Eu32 as i32),
                "timeout na ativação",
            )
        })?;
        let mut hr = windows::core::HRESULT(0);
        let mut unk = None;
        op.GetActivateResult(&mut hr, &mut unk)?;
        hr.ok()?;
        let client: IAudioClient = unk.unwrap().cast()?;

        // Process loopback não oferece GetMixFormat: pedimos float 48 kHz estéreo.
        let block_align = CHANNELS * 4;
        let fmt = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
            nChannels: CHANNELS,
            nSamplesPerSec: SAMPLE_RATE,
            nAvgBytesPerSec: SAMPLE_RATE * block_align as u32,
            nBlockAlign: block_align,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        let _ = WAVE_FORMAT_EXTENSIBLE; // reservado para formatos futuros
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK
                | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
            200_000, // 20 ms
            0,
            &fmt,
            None,
        )?;
        let event: HANDLE = CreateEventW(None, false, false, None)?;
        client.SetEventHandle(event)?;
        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        Ok(Session {
            client,
            capture,
            event,
        })
    }
}

/// Lê pacotes enquanto `keep_going()` for verdadeiro, chamando `on_block` a cada um.
/// Sem pacotes por 100 ms (o processo não está emitindo som), entrega um bloco vazio.
fn pump(
    session: &Session,
    mut keep_going: impl FnMut() -> bool,
    on_block: &mut dyn FnMut(AudioBlock<'_>),
) -> windows::core::Result<()> {
    let mut scratch: Vec<f32> = Vec::with_capacity(4096);
    while keep_going() {
        unsafe {
            if WaitForSingleObject(session.event, 100) != WAIT_OBJECT_0 {
                on_block(AudioBlock {
                    samples: &[],
                    silent: true,
                });
                continue;
            }
            loop {
                let next = session.capture.GetNextPacketSize()?;
                if next == 0 {
                    break;
                }
                let mut data = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                session
                    .capture
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let n = frames as usize * CHANNELS as usize;
                let silent = flags & 0x2 != 0; // AUDCLNT_BUFFERFLAGS_SILENT
                scratch.clear();
                if silent || data.is_null() {
                    scratch.resize(n, 0.0);
                } else {
                    scratch.extend_from_slice(std::slice::from_raw_parts(data as *const f32, n));
                }
                session.capture.ReleaseBuffer(frames)?;
                on_block(AudioBlock {
                    samples: &scratch,
                    silent,
                });
            }
        }
    }
    Ok(())
}

/// Captura o áudio de `pid` e de seus processos filhos por `duration`,
/// chamando `on_block` a cada pacote. Não grava nada.
pub fn capture_process<F>(
    pid: u32,
    duration: Duration,
    mut on_block: F,
) -> windows::core::Result<()>
where
    F: FnMut(AudioBlock<'_>),
{
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let session = open(pid)?;
    let end = Instant::now() + duration;
    pump(&session, || Instant::now() < end, &mut on_block)
}

/// Captura contínua em uma thread própria, até [`Capture::stop`] ou o `Drop`.
///
/// Para trocar de processo, pare a captura atual e inicie outra.
pub struct Capture {
    pid: u32,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<windows::core::Result<()>>>,
}

impl Capture {
    /// Inicia a captura de `pid`. Retorna depois que o Windows aceitou a ativação
    /// (ou com o erro dela); `on_block` roda na thread de captura.
    pub fn start<F>(pid: u32, mut on_block: F) -> windows::core::Result<Self>
    where
        F: FnMut(AudioBlock<'_>) + Send + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let (ready_tx, ready_rx) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name(format!("captura-{pid}"))
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                let session = match open(pid) {
                    Ok(s) => {
                        let _ = ready_tx.send(Ok(()));
                        s
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.clone()));
                        return Err(e);
                    }
                };
                pump(&session, || !flag.load(Ordering::Relaxed), &mut on_block)
            })
            .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
        match ready_rx.recv_timeout(Duration::from_secs(6)) {
            Ok(Ok(())) => Ok(Self {
                pid,
                stop,
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                stop.store(true, Ordering::Relaxed);
                Err(windows::core::Error::new(
                    windows::core::HRESULT(0x8000_000Eu32 as i32),
                    "timeout na ativação",
                ))
            }
        }
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// A thread de captura ainda está rodando (falso se terminou por erro).
    pub fn is_running(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }

    /// Para a captura e devolve o erro que a encerrou, se houve.
    pub fn stop(mut self) -> windows::core::Result<()> {
        self.finish()
    }

    fn finish(&mut self) -> windows::core::Result<()> {
        self.stop.store(true, Ordering::Relaxed);
        match self.thread.take() {
            Some(t) => t.join().unwrap_or(Ok(())),
            None => Ok(()),
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}
