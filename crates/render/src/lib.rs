//! Renderização: Direct3D 11 + Direct2D + DirectWrite, apresentada por
//! DirectComposition numa janela com fundo transparente.
//!
//! - [`Graphics`]: dispositivos e fábricas, um por processo.
//! - [`Surface`]: o que é desenhado numa janela (cadeia de troca + alvo).
//! - [`Frame`]: um quadro em andamento; todas as medidas em DIP.
//! - [`Image`] e [`TextStyle`]: recursos reaproveitáveis entre quadros.
//!
//! A janela precisa do estilo `WS_EX_NOREDIRECTIONBITMAP` para que a
//! transparência funcione.

mod text;

pub use text::{Align, FontWeight, TextStyle};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET,
    D2D1_BITMAP_PROPERTIES1, D2D1_DEBUG_LEVEL_NONE, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_GAMMA_2_2, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, D2D1_INTERPOLATION_MODE_LINEAR,
    D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1CreateFactory, ID2D1Bitmap1,
    ID2D1Device, ID2D1DeviceContext, ID2D1Factory1, ID2D1GradientStopCollection, ID2D1RenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020,
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIDevice, IDXGIFactory2, IDXGIOutput6, IDXGISurface,
    IDXGISwapChain1,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGRA, GUID_WICPixelFormat32bppPBGRA,
    IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant,
    WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::core::{Interface, Result};
use windows_numerics::Vector2;

/// Retângulo em DIP.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    fn d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.right(),
            bottom: self.bottom(),
        }
    }
}

/// Cor RGBA (0..1), não pré-multiplicada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0.0);
    pub const WHITE: Color = Color::rgba(255, 255, 255, 1.0);

    pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }
    pub fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }
    fn d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }
}

/// Dispositivos e fábricas compartilhados por todas as superfícies do processo.
///
/// Requer COM inicializado na thread que cria e usa (as fábricas são de thread única).
pub struct Graphics {
    dxgi: IDXGIDevice,
    dxgi_factory: IDXGIFactory2,
    d2d_factory: ID2D1Factory1,
    d2d_device: ID2D1Device,
    dwrite: IDWriteFactory,
    wic: IWICImagingFactory,
    dcomp: IDCompositionDevice,
    /// Contexto só para criar recursos (imagens) compartilhados entre superfícies.
    resources: ID2D1DeviceContext,
    /// Usando o rasterizador por software (sem GPU compatível).
    pub software: bool,
}

/// Há um monitor com HDR ligado agora? Perguntado ao sistema de tempos em
/// tempos (a pergunta custa alguns milissegundos).
pub fn hdr_on() -> bool {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static LAST: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, on)) = *last
        && at.elapsed() < Duration::from_secs(3)
    {
        return on;
    }
    let on = any_hdr().unwrap_or(false);
    *last = Some((Instant::now(), on));
    on
}

fn any_hdr() -> Result<bool> {
    unsafe {
        // Uma fábrica nova: a antiga não vê o que mudou depois dela.
        let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
        let mut a = 0;
        while let Ok(adapter) = factory.EnumAdapters1(a) {
            a += 1;
            let mut o = 0;
            while let Ok(output) = adapter.EnumOutputs(o) {
                o += 1;
                if let Ok(desc) = output.cast::<IDXGIOutput6>().and_then(|o| o.GetDesc1())
                    && desc.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

impl Graphics {
    /// `force_software`: desenha sem a placa de vídeo (WARP), para comparar.
    pub fn new(force_software: bool) -> Result<Self> {
        let hardware = if force_software {
            Err(windows::core::Error::empty())
        } else {
            create_d3d(D3D_DRIVER_TYPE_HARDWARE)
        };
        let (d3d, software) = match hardware {
            Ok(d) => (d, false),
            Err(_) => (create_d3d(D3D_DRIVER_TYPE_WARP)?, true),
        };
        let dxgi: IDXGIDevice = d3d.cast()?;
        unsafe {
            let d2d_factory: ID2D1Factory1 = D2D1CreateFactory(
                D2D1_FACTORY_TYPE_SINGLE_THREADED,
                Some(&D2D1_FACTORY_OPTIONS {
                    debugLevel: D2D1_DEBUG_LEVEL_NONE,
                }),
            )?;
            let d2d_device = d2d_factory.CreateDevice(&dxgi)?;
            let resources = d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            Ok(Self {
                resources,
                dxgi_factory: CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?,
                dcomp: DCompositionCreateDevice(&dxgi)?,
                dwrite: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                wic: CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?,
                d2d_factory,
                d2d_device,
                dxgi,
                software,
            })
        }
    }

    /// Cria a superfície de desenho de uma janela, em pixels físicos, no `dpi` dado.
    pub fn surface(&self, hwnd: HWND, width: u32, height: u32, dpi: f32) -> Result<Surface> {
        unsafe {
            let dc = self
                .d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width.max(1),
                Height: height.max(1),
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                ..Default::default()
            };
            let swapchain = self
                .dxgi_factory
                .CreateSwapChainForComposition(&self.dxgi, &desc, None)?;
            let target = self.dcomp.CreateTargetForHwnd(hwnd, true)?;
            let visual = self.dcomp.CreateVisual()?;
            visual.SetContent(&swapchain)?;
            target.SetRoot(&visual)?;
            self.dcomp.Commit()?;
            let brush = dc.CreateSolidColorBrush(&Color::WHITE.d2d(), None)?;
            let mut surface = Surface {
                swapchain,
                dc,
                brush,
                _target: target,
                _visual: visual,
                width: width.max(1),
                height: height.max(1),
                dpi,
            };
            surface.bind_target()?;
            Ok(surface)
        }
    }

    /// Desenha `draw` numa imagem de `w × h` DIP no `dpi` dado, fora da
    /// tela (num contexto próprio: pode ser chamado no meio de um quadro).
    pub fn snapshot(
        &self,
        w: f32,
        h: f32,
        dpi: f32,
        draw: impl FnOnce(&Frame<'_>),
    ) -> Result<Snapshot> {
        let px = |v: f32| ((v * dpi / 96.0).ceil() as u32).max(1);
        unsafe {
            let dc = self
                .d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: dpi,
                dpiY: dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let size = D2D_SIZE_U {
                width: px(w),
                height: px(h),
            };
            let bitmap = dc.CreateBitmap(size, None, 0, &props)?;
            dc.SetTarget(&bitmap);
            dc.SetDpi(dpi, dpi);
            let brush = dc.CreateSolidColorBrush(&Color::WHITE.d2d(), None)?;
            dc.BeginDraw();
            dc.Clear(Some(&Color::TRANSPARENT.d2d()));
            draw(&Frame {
                dc: &dc,
                brush: &brush,
                factory: &self.d2d_factory,
                swapchain: None,
            });
            dc.EndDraw(None, None)?;
            dc.SetTarget(None);
            // Em DIP, o tamanho exato da imagem (pixels inteiros): copiada
            // sem reescalar.
            let k = dpi / 96.0;
            Ok(Snapshot {
                bitmap,
                w: size.width as f32 / k,
                h: size.height as f32 / k,
            })
        }
    }

    /// Decodifica PNG, JPEG ou outro formato suportado pelo Windows.
    pub fn image(&self, bytes: &[u8]) -> Result<Image> {
        unsafe {
            let stream = self.wic.CreateStream()?;
            stream.InitializeFromMemory(bytes)?;
            let decoder = self.wic.CreateDecoderFromStream(
                &stream,
                std::ptr::null(),
                WICDecodeMetadataCacheOnDemand,
            )?;
            let frame = decoder.GetFrame(0)?;
            let converter = self.wic.CreateFormatConverter()?;
            converter.Initialize(
                &frame,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeMedianCut,
            )?;
            let bitmap = self.resources.CreateBitmapFromWicBitmap(&converter, None)?;
            let size = bitmap.GetPixelSize();
            Ok(Image {
                bitmap,
                width: size.width,
                height: size.height,
            })
        }
    }

    /// Imagem já decodificada: `px` em BGRA com o alfa pré-multiplicado.
    pub fn pixels(&self, width: u32, height: u32, px: &[u8]) -> Result<Image> {
        unsafe {
            let bitmap = self.wic.CreateBitmapFromMemory(
                width,
                height,
                &GUID_WICPixelFormat32bppPBGRA,
                width * 4,
                px,
            )?;
            Ok(Image {
                bitmap: self.resources.CreateBitmapFromWicBitmap(&bitmap, None)?,
                width,
                height,
            })
        }
    }

    /// Imagem do disco do usuário: estática (PNG, JPEG, WebP…) ou GIF
    /// animado, com os quadros já compostos e o tempo de cada um.
    pub fn animation(&self, bytes: &[u8]) -> Result<Animation> {
        use windows::Win32::Graphics::Imaging::IWICMetadataQueryReader;
        use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
        // Número inteiro (UI1/UI2/UI4) de um metadado, se houver.
        let read = |q: &IWICMetadataQueryReader, name: &str| -> Option<u32> {
            let name = windows::core::HSTRING::from(name);
            let mut v = PROPVARIANT::default();
            unsafe {
                q.GetMetadataByName(&name, &mut v).ok()?;
                let inner = &v.Anonymous.Anonymous;
                let n = match inner.vt.0 {
                    17 => Some(inner.Anonymous.bVal as u32),
                    18 => Some(inner.Anonymous.uiVal as u32),
                    19 => Some(inner.Anonymous.ulVal),
                    _ => None,
                };
                let _ = PropVariantClear(&mut v);
                n
            }
        };
        unsafe {
            let stream = self.wic.CreateStream()?;
            stream.InitializeFromMemory(bytes)?;
            let decoder = self.wic.CreateDecoderFromStream(
                &stream,
                std::ptr::null(),
                WICDecodeMetadataCacheOnDemand,
            )?;
            let count = decoder.GetFrameCount()?;
            if count <= 1 {
                let image = self.image(bytes)?;
                let (width, height) = (image.width, image.height);
                return Ok(Animation {
                    frames: vec![(image, 0)],
                    width,
                    height,
                });
            }
            let first = decoder.GetFrame(0)?;
            let (mut w, mut h) = (0u32, 0u32);
            first.GetSize(&mut w, &mut h)?;
            if let Ok(q) = decoder.GetMetadataQueryReader() {
                w = read(&q, "/logscrdesc/Width").unwrap_or(w);
                h = read(&q, "/logscrdesc/Height").unwrap_or(h);
            }
            let (w, h) = (w.clamp(1, 4096), h.clamp(1, 4096));
            // Até ~256 MB de quadros: GIFs enormes ficam com o começo.
            let budget = (256 * 1024 * 1024 / (w as usize * h as usize * 4)).max(1);
            let mut canvas = vec![0u8; w as usize * h as usize * 4];
            let mut frames = Vec::new();
            for i in 0..count.min(budget as u32).min(1000) {
                let frame = decoder.GetFrame(i)?;
                let q = frame.GetMetadataQueryReader().ok();
                let get = |n: &str| q.as_ref().and_then(|q| read(q, n));
                let (left, top) = (
                    get("/imgdesc/Left").unwrap_or(0),
                    get("/imgdesc/Top").unwrap_or(0),
                );
                let delay = get("/grctlext/Delay").unwrap_or(10) * 10;
                let disposal = get("/grctlext/Disposal").unwrap_or(0);
                let (mut fw, mut fh) = (0u32, 0u32);
                frame.GetSize(&mut fw, &mut fh)?;
                let converter = self.wic.CreateFormatConverter()?;
                converter.Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeMedianCut,
                )?;
                let mut px = vec![0u8; fw as usize * fh as usize * 4];
                converter.CopyPixels(std::ptr::null(), fw * 4, &mut px)?;
                let saved = (disposal == 3).then(|| canvas.clone());
                // Por cima do que já está (alfa pré-multiplicado).
                let fits = |x: u32, y: u32| left + x < w && top + y < h;
                for y in 0..fh {
                    for x in 0..fw {
                        if !fits(x, y) {
                            continue;
                        }
                        let s = ((y * fw + x) * 4) as usize;
                        let d = (((top + y) * w + left + x) * 4) as usize;
                        let a = px[s + 3] as u32;
                        if a == 0 {
                            continue;
                        }
                        for c in 0..4 {
                            let under = canvas[d + c] as u32 * (255 - a) / 255;
                            canvas[d + c] = (px[s + c] as u32 + under).min(255) as u8;
                        }
                    }
                }
                let bitmap = self.wic.CreateBitmapFromMemory(
                    w,
                    h,
                    &GUID_WICPixelFormat32bppPBGRA,
                    w * 4,
                    &canvas,
                )?;
                let d2d = self.resources.CreateBitmapFromWicBitmap(&bitmap, None)?;
                // Atraso zero ou quase: os navegadores usam 100 ms.
                let ms = if delay < 20 { 100 } else { delay };
                frames.push((
                    Image {
                        bitmap: d2d,
                        width: w,
                        height: h,
                    },
                    ms,
                ));
                match disposal {
                    2 => {
                        for y in 0..fh {
                            for x in 0..fw {
                                if fits(x, y) {
                                    let d = (((top + y) * w + left + x) * 4) as usize;
                                    canvas[d..d + 4].fill(0);
                                }
                            }
                        }
                    }
                    3 => {
                        if let Some(s) = saved {
                            canvas = s;
                        }
                    }
                    _ => {}
                }
            }
            Ok(Animation {
                frames,
                width: w,
                height: h,
            })
        }
    }

    /// Pixels RGB de uma miniatura `side`×`side` da imagem (para tirar cores).
    /// Pixels quase transparentes ficam de fora.
    pub fn thumbnail_pixels(&self, bytes: &[u8], side: u32) -> Result<Vec<(u8, u8, u8)>> {
        small(&self.wic, bytes, side)
    }

    /// Refaz a imagem em PNG, com o lado maior de até `side` pixels.
    pub fn save_png(&self, bytes: &[u8], side: u32, path: &std::path::Path) -> Result<()> {
        use windows::Win32::Foundation::GENERIC_WRITE;
        use windows::Win32::Graphics::Imaging::{GUID_ContainerFormatPng, WICBitmapEncoderNoCache};
        unsafe {
            let stream = self.wic.CreateStream()?;
            stream.InitializeFromMemory(bytes)?;
            let decoder = self.wic.CreateDecoderFromStream(
                &stream,
                std::ptr::null(),
                WICDecodeMetadataCacheOnDemand,
            )?;
            let source = decoder.GetFrame(0)?;
            let (mut w, mut h) = (0, 0);
            source.GetSize(&mut w, &mut h)?;
            let k = (side as f32 / w.max(h).max(1) as f32).min(1.0);
            let fit = |v: u32| ((v as f32 * k).round() as u32).max(1);
            let scaler = self.wic.CreateBitmapScaler()?;
            scaler.Initialize(&source, fit(w), fit(h), WICBitmapInterpolationModeFant)?;
            let converter = self.wic.CreateFormatConverter()?;
            converter.Initialize(
                &scaler,
                &GUID_WICPixelFormat32bppBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeMedianCut,
            )?;
            let out = self.wic.CreateStream()?;
            out.InitializeFromFilename(
                &windows::core::HSTRING::from(path.as_os_str()),
                GENERIC_WRITE.0,
            )?;
            let encoder = self
                .wic
                .CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            encoder.Initialize(&out, WICBitmapEncoderNoCache)?;
            let (mut frame, mut options) = (None, None);
            encoder.CreateNewFrame(&mut frame, &mut options)?;
            let frame = frame.ok_or_else(windows::core::Error::empty)?;
            frame.Initialize(options.as_ref())?;
            frame.WriteSource(&converter, std::ptr::null())?;
            frame.Commit()?;
            encoder.Commit()
        }
    }

    /// Estilo de texto com reticências quando não couber numa linha.
    pub fn text_style(&self, family: &str, weight: FontWeight, size_dip: f32) -> Result<TextStyle> {
        TextStyle::new(
            &self.dwrite,
            family,
            weight,
            size_dip,
            Align::Leading,
            false,
        )
    }

    /// A família está instalada? (Ex.: Segoe Fluent Icons só existe no
    /// Windows 11; no 10 há a Segoe MDL2 Assets, com os mesmos códigos.)
    pub fn has_font(&self, family: &str) -> bool {
        unsafe {
            let mut collection = None;
            if self
                .dwrite
                .GetSystemFontCollection(&mut collection, false)
                .is_err()
            {
                return false;
            }
            let Some(collection) = collection else {
                return false;
            };
            let (mut index, mut exists) = (0u32, windows::core::BOOL(0));
            collection
                .FindFamilyName(
                    &windows::core::HSTRING::from(family),
                    &mut index,
                    &mut exists,
                )
                .is_ok()
                && exists.as_bool()
        }
    }

    /// Famílias de fonte instaladas, em ordem alfabética (nomes no idioma
    /// do sistema quando houver, senão em inglês).
    pub fn font_families(&self) -> Vec<String> {
        let mut out = Vec::new();
        unsafe {
            let mut collection = None;
            if self
                .dwrite
                .GetSystemFontCollection(&mut collection, false)
                .is_err()
            {
                return out;
            }
            let Some(collection) = collection else {
                return out;
            };
            let locale: Vec<u16> = {
                let mut buf = [0u16; 85];
                let n = windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf);
                buf[..(n.max(1) as usize - 1)].to_vec()
            };
            for i in 0..collection.GetFontFamilyCount() {
                let Ok(family) = collection.GetFontFamily(i) else {
                    continue;
                };
                let Ok(names) = family.GetFamilyNames() else {
                    continue;
                };
                let mut index = 0u32;
                let mut exists = windows::core::BOOL(0);
                let mut found = false;
                for loc in [&locale[..], &"en-us".encode_utf16().collect::<Vec<_>>()[..]] {
                    let name: Vec<u16> = loc.iter().copied().chain(std::iter::once(0)).collect();
                    if names
                        .FindLocaleName(
                            windows::core::PCWSTR(name.as_ptr()),
                            &mut index,
                            &mut exists,
                        )
                        .is_ok()
                        && exists.as_bool()
                    {
                        found = true;
                        break;
                    }
                }
                if !found {
                    index = 0;
                }
                let Ok(len) = names.GetStringLength(index) else {
                    continue;
                };
                let mut buf = vec![0u16; len as usize + 1];
                if names.GetString(index, &mut buf).is_ok() {
                    out.push(String::from_utf16_lossy(&buf[..len as usize]));
                }
            }
        }
        out.sort_by_key(|n| n.to_lowercase());
        out.dedup();
        out
    }

    /// Estilo de texto com alinhamento e, se `wrap`, quebra de linha.
    pub fn text_style_with(
        &self,
        family: &str,
        weight: FontWeight,
        size_dip: f32,
        align: Align,
        wrap: bool,
    ) -> Result<TextStyle> {
        TextStyle::new(&self.dwrite, family, weight, size_dip, align, wrap)
    }
}

/// Pixels RGB de uma miniatura `side`×`side` da imagem (para tirar cores).
/// Pixels quase transparentes ficam de fora.
fn small(wic: &IWICImagingFactory, bytes: &[u8], side: u32) -> Result<Vec<(u8, u8, u8)>> {
    unsafe {
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder =
            wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        let frame = decoder.GetFrame(0)?;
        let scaler = wic.CreateBitmapScaler()?;
        scaler.Initialize(&frame, side, side, WICBitmapInterpolationModeFant)?;
        let converter = wic.CreateFormatConverter()?;
        converter.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )?;
        let mut buf = vec![0u8; (side * side * 4) as usize];
        converter.CopyPixels(std::ptr::null(), side * 4, &mut buf)?;
        Ok(buf
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 128)
            .map(|p| (p[2], p[1], p[0]))
            .collect())
    }
}

/// Como [`Graphics::thumbnail_pixels`], de qualquer linha de execução, sem
/// placa de vídeo.
pub fn thumbnail_pixels(bytes: &[u8], side: u32) -> Result<Vec<(u8, u8, u8)>> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        small(&wic, bytes, side)
    }
}

fn create_d3d(kind: D3D_DRIVER_TYPE) -> Result<ID3D11Device> {
    let mut device = None;
    unsafe {
        D3D11CreateDevice(
            None,
            kind,
            windows::Win32::Foundation::HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )?;
    }
    device.ok_or_else(|| windows::core::Error::from_hresult(windows::core::HRESULT(-1)))
}

/// Imagem decodificada. Pode ser desenhada em qualquer superfície do mesmo
/// [`Graphics`]; clonar só incrementa a referência.
#[derive(Clone)]
pub struct Image {
    bitmap: ID2D1Bitmap1,
    pub width: u32,
    pub height: u32,
}

/// Desenho guardado numa imagem (desenhado uma vez, copiado depois): para
/// prévias paradas que custam caro a cada quadro.
pub struct Snapshot {
    bitmap: ID2D1Bitmap1,
    /// Tamanho em DIP.
    pub w: f32,
    pub h: f32,
}

/// Imagem com um ou mais quadros e quanto cada um fica na tela (ms; 0 =
/// estática).
pub struct Animation {
    pub frames: Vec<(Image, u32)>,
    pub width: u32,
    pub height: u32,
}

impl Animation {
    /// Duração de uma volta inteira, em ms (0 = estática).
    pub fn cycle_ms(&self) -> u64 {
        self.frames.iter().map(|f| f.1 as u64).sum()
    }

    /// Quadro a mostrar `elapsed_ms` depois do início (repete sem parar).
    pub fn frame_at(&self, elapsed_ms: u64) -> Option<&Image> {
        let cycle = self.cycle_ms();
        if cycle == 0 {
            return self.frames.first().map(|f| &f.0);
        }
        let mut t = elapsed_ms % cycle;
        for (image, ms) in &self.frames {
            if t < *ms as u64 {
                return Some(image);
            }
            t -= *ms as u64;
        }
        self.frames.last().map(|f| &f.0)
    }
}

/// O que é desenhado numa janela.
pub struct Surface {
    swapchain: IDXGISwapChain1,
    dc: ID2D1DeviceContext,
    brush: ID2D1SolidColorBrush,
    // Mantêm a composição viva enquanto a superfície existir.
    _target: IDCompositionTarget,
    _visual: IDCompositionVisual,
    width: u32,
    height: u32,
    dpi: f32,
}

impl Surface {
    /// Tamanho em pixels físicos.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn dpi(&self) -> f32 {
        self.dpi
    }

    /// Ajusta ao novo tamanho da janela (px) e DPI.
    pub fn resize(&mut self, width: u32, height: u32, dpi: f32) -> Result<()> {
        let (width, height) = (width.max(1), height.max(1));
        if (width, height, dpi) == (self.width, self.height, self.dpi) {
            return Ok(());
        }
        unsafe {
            self.dc.SetTarget(None);
            self.swapchain.ResizeBuffers(
                0,
                width,
                height,
                DXGI_FORMAT_UNKNOWN,
                DXGI_SWAP_CHAIN_FLAG(0),
            )?;
        }
        self.width = width;
        self.height = height;
        self.dpi = dpi;
        self.bind_target()
    }

    fn bind_target(&mut self) -> Result<()> {
        unsafe {
            let buffer: IDXGISurface = self.swapchain.GetBuffer(0)?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: self.dpi,
                dpiY: self.dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let bitmap = self.dc.CreateBitmapFromDxgiSurface(&buffer, Some(&props))?;
            self.dc.SetTarget(&bitmap);
            self.dc.SetDpi(self.dpi, self.dpi);
        }
        Ok(())
    }

    /// Começa um quadro, limpo com `clear`.
    pub fn begin<'a>(&'a mut self, graphics: &'a Graphics, clear: Color) -> Frame<'a> {
        unsafe {
            self.dc.BeginDraw();
            self.dc.Clear(Some(&clear.d2d()));
        }
        Frame {
            dc: &self.dc,
            brush: &self.brush,
            factory: &graphics.d2d_factory,
            swapchain: Some(&self.swapchain),
        }
    }
}

/// Um quadro em andamento. Termine com [`Frame::present`].
pub struct Frame<'a> {
    dc: &'a ID2D1DeviceContext,
    brush: &'a ID2D1SolidColorBrush,
    factory: &'a ID2D1Factory1,
    /// `None` no desenho de uma [`Snapshot`] (não vai para a tela).
    swapchain: Option<&'a IDXGISwapChain1>,
}

impl Frame<'_> {
    pub fn fill_rect(&self, rect: Rect, color: Color) {
        unsafe {
            self.brush.SetColor(&color.d2d());
            self.dc.FillRectangle(&rect.d2d(), self.brush);
        }
    }

    pub fn fill_round_rect(&self, rect: Rect, radius: f32, color: Color) {
        unsafe {
            self.brush.SetColor(&color.d2d());
            self.dc
                .FillRoundedRectangle(&rounded(rect, radius), self.brush);
        }
    }

    /// Círculo preenchido com centro `(cx, cy)`.
    pub fn fill_circle(&self, cx: f32, cy: f32, radius: f32, color: Color) {
        let ellipse = D2D1_ELLIPSE {
            point: Vector2 { x: cx, y: cy },
            radiusX: radius,
            radiusY: radius,
        };
        unsafe {
            self.brush.SetColor(&color.d2d());
            self.dc.FillEllipse(&ellipse, self.brush);
        }
    }

    /// Caminho fechado pelos pontos.
    fn polygon(
        &self,
        points: &[(f32, f32)],
    ) -> Option<windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1> {
        let (&first, rest) = points.split_first()?;
        let point = |(x, y): (f32, f32)| Vector2 { x, y };
        unsafe {
            let path = self.factory.CreatePathGeometry().ok()?;
            let sink = path.Open().ok()?;
            sink.BeginFigure(point(first), D2D1_FIGURE_BEGIN_FILLED);
            let rest: Vec<Vector2> = rest.iter().copied().map(point).collect();
            sink.AddLines(&rest);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close().ok()?;
            Some(path)
        }
    }

    /// Polígono convexo ou não, preenchido (ícones simples como triângulos).
    pub fn fill_polygon(&self, points: &[(f32, f32)], color: Color) {
        if let Some(path) = self.polygon(points) {
            unsafe {
                self.brush.SetColor(&color.d2d());
                self.dc.FillGeometry(&path, self.brush, None);
            }
        }
    }

    /// Contorno do polígono, com a linha centrada na borda.
    pub fn stroke_polygon(&self, points: &[(f32, f32)], width: f32, color: Color) {
        if let Some(path) = self.polygon(points) {
            unsafe {
                self.brush.SetColor(&color.d2d());
                self.dc.DrawGeometry(&path, self.brush, width, None);
            }
        }
    }

    /// Brilho em volta do contorno `points`: segue o formato e apaga aos
    /// poucos até sumir a `spread` dele. Também entra um tanto por dentro:
    /// desenhar antes do que o contorno cerca.
    pub fn glow(&self, points: &[(f32, f32)], spread: f32, color: Color) {
        use windows::Win32::Graphics::Direct2D::{
            D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES1, ID2D1StrokeStyle,
        };
        let Some(path) = self.polygon(points).filter(|_| spread > 0.5) else {
            return;
        };
        let round = D2D1_STROKE_STYLE_PROPERTIES1 {
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 1.0,
            ..Default::default()
        };
        unsafe {
            let style = self
                .factory
                .CreateStrokeStyle(&round, None)
                .and_then(|s| s.cast::<ID2D1StrokeStyle>())
                .ok();
            // Uma faixa por DIP, mais ou menos: não dá para ver os degraus.
            let steps = spread.ceil().clamp(6.0, 20.0) as usize;
            let mut outer = 0.0;
            // De fora para dentro, cada traço soma o que falta para a faixa.
            for i in (0..steps).rev() {
                let d = (i as f32 + 0.5) / steps as f32;
                let level = color.a * (1.0 - d) * (1.0 - d);
                let add = 1.0 - (1.0 - level) / (1.0 - outer);
                outer = level;
                let width = 2.0 * spread * (i + 1) as f32 / steps as f32;
                self.brush.SetColor(&color.with_alpha(add).d2d());
                self.dc
                    .DrawGeometry(&path, self.brush, width, style.as_ref());
            }
        }
    }

    /// Daqui até [`Frame::pop_shape_clip`], só o que cair dentro do polígono
    /// aparece (com borda suave). Devolve se o recorte foi aplicado.
    pub fn push_shape_clip(&self, points: &[(f32, f32)]) -> bool {
        use std::mem::ManuallyDrop;
        use windows::Win32::Graphics::Direct2D::{
            D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, ID2D1Geometry, ID2D1Layer,
        };
        let Some(path) = self.polygon(points) else {
            return false;
        };
        let Ok(geometry) = path.cast::<ID2D1Geometry>() else {
            return false;
        };
        let params = D2D1_LAYER_PARAMETERS1 {
            contentBounds: D2D_RECT_F {
                left: f32::MIN,
                top: f32::MIN,
                right: f32::MAX,
                bottom: f32::MAX,
            },
            geometricMask: ManuallyDrop::new(Some(geometry)),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: windows_numerics::Matrix3x2::identity(),
            opacity: 1.0,
            opacityBrush: ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            self.dc.PushLayer(&params, None::<&ID2D1Layer>);
        }
        // A camada guarda a própria referência à geometria.
        drop(ManuallyDrop::into_inner(params.geometricMask));
        true
    }

    /// Tudo o que for desenhado até [`Frame::pop_fade`] aparece com esta
    /// opacidade (transições).
    pub fn push_fade(&self, opacity: f32) {
        let params = D2D1_LAYER_PARAMETERS1 {
            contentBounds: D2D_RECT_F {
                left: f32::MIN,
                top: f32::MIN,
                right: f32::MAX,
                bottom: f32::MAX,
            },
            geometricMask: std::mem::ManuallyDrop::new(None),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: windows_numerics::Matrix3x2::identity(),
            opacity: opacity.clamp(0.0, 1.0),
            opacityBrush: std::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            self.dc.PushLayer(&params, None);
        }
    }

    pub fn pop_fade(&self) {
        unsafe {
            self.dc.PopLayer();
        }
    }

    pub fn pop_shape_clip(&self) {
        unsafe {
            self.dc.PopLayer();
        }
    }

    /// Desenha a imagem cobrindo `rect` (corta o excesso, sem distorcer) com cantos arredondados.
    pub fn image(&self, image: &Image, rect: Rect, radius: f32, opacity: f32) {
        let (iw, ih) = (image.width as f32, image.height as f32);
        let scale = (rect.w / iw).max(rect.h / ih);
        let (sw, sh) = (rect.w / scale, rect.h / scale);
        let source = D2D_RECT_F {
            left: (iw - sw) / 2.0,
            top: (ih - sh) / 2.0,
            right: (iw + sw) / 2.0,
            bottom: (ih + sh) / 2.0,
        };
        unsafe {
            let mask = self
                .factory
                .CreateRoundedRectangleGeometry(&rounded(rect, radius))
                .ok();
            if let Some(mask) = &mask {
                let mut params = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: rect.d2d(),
                    geometricMask: std::mem::ManuallyDrop::new(mask.cast().ok()),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: windows_numerics::Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                self.dc.PushLayer(&params, None);
                // O Direct2D guarda a própria referência; liberamos a nossa.
                std::mem::ManuallyDrop::drop(&mut params.geometricMask);
            }
            self.dc.DrawBitmap(
                &image.bitmap,
                Some(&rect.d2d()),
                opacity,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                Some(&source),
                None,
            );
            if mask.is_some() {
                self.dc.PopLayer();
            }
        }
    }

    /// Contorno de retângulo arredondado; a linha fica centrada na borda de `rect`.
    pub fn stroke_round_rect(&self, rect: Rect, radius: f32, width: f32, color: Color) {
        unsafe {
            self.brush.SetColor(&color.d2d());
            self.dc
                .DrawRoundedRectangle(&rounded(rect, radius), self.brush, width, None);
        }
    }

    /// Retângulo arredondado em degradê linear de `from` a `to`; `stops` são
    /// pares (posição de 0 a 1, cor).
    pub fn fill_linear(
        &self,
        rect: Rect,
        radius: f32,
        from: (f32, f32),
        to: (f32, f32),
        stops: &[(f32, Color)],
    ) {
        let Some(stops) = self.stops(stops) else {
            return;
        };
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 {
                x: from.0,
                y: from.1,
            },
            endPoint: Vector2 { x: to.0, y: to.1 },
        };
        unsafe {
            if let Ok(brush) = self.dc.CreateLinearGradientBrush(&props, None, &stops) {
                self.dc.FillRoundedRectangle(&rounded(rect, radius), &brush);
            }
        }
    }

    /// Retângulo preenchido com um brilho elíptico centrado em `center`, de
    /// raios `radii`; `stops` vão do centro (0) à borda (1).
    pub fn fill_radial(
        &self,
        rect: Rect,
        center: (f32, f32),
        radii: (f32, f32),
        stops: &[(f32, Color)],
    ) {
        let Some(stops) = self.stops(stops) else {
            return;
        };
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: Vector2 {
                x: center.0,
                y: center.1,
            },
            gradientOriginOffset: Vector2 { x: 0.0, y: 0.0 },
            radiusX: radii.0,
            radiusY: radii.1,
        };
        unsafe {
            if let Ok(brush) = self.dc.CreateRadialGradientBrush(&props, None, &stops) {
                self.dc.FillRectangle(&rect.d2d(), &brush);
            }
        }
    }

    fn stops(&self, stops: &[(f32, Color)]) -> Option<ID2D1GradientStopCollection> {
        let stops: Vec<D2D1_GRADIENT_STOP> = stops
            .iter()
            .map(|&(position, color)| D2D1_GRADIENT_STOP {
                position,
                color: color.d2d(),
            })
            .collect();
        // A versão simples (do alvo de desenho), não a de espaço de cor.
        let target: &ID2D1RenderTarget = self.dc;
        unsafe {
            target
                .CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
                .ok()
        }
    }

    /// Segmento de reta.
    pub fn line(&self, from: (f32, f32), to: (f32, f32), width: f32, color: Color) {
        unsafe {
            self.brush.SetColor(&color.d2d());
            self.dc.DrawLine(
                Vector2 {
                    x: from.0,
                    y: from.1,
                },
                Vector2 { x: to.0, y: to.1 },
                self.brush,
                width,
                None,
            );
        }
    }

    /// Escala e desloca tudo o que for desenhado depois (prévias em miniatura):
    /// um ponto `(x, y)` vai para `(dx + x·scale, dy + y·scale)`.
    pub fn set_transform(&self, scale: f32, dx: f32, dy: f32) {
        unsafe {
            self.dc.SetTransform(&windows_numerics::Matrix3x2 {
                m11: scale,
                m12: 0.0,
                m21: 0.0,
                m22: scale,
                m31: dx,
                m32: dy,
            });
        }
    }

    /// Aplica uma escala `k` em volta de `(cx, cy)` por cima da
    /// transformação atual; devolve a anterior para [`Frame::restore`].
    pub fn push_scale(&self, k: f32, cx: f32, cy: f32) -> windows_numerics::Matrix3x2 {
        unsafe {
            let mut before = windows_numerics::Matrix3x2::identity();
            self.dc.GetTransform(&mut before);
            let m = windows_numerics::Matrix3x2 {
                m11: k,
                m12: 0.0,
                m21: 0.0,
                m22: k,
                m31: cx - k * cx,
                m32: cy - k * cy,
            };
            self.dc.SetTransform(&(m * before));
            before
        }
    }

    pub fn restore(&self, transform: windows_numerics::Matrix3x2) {
        unsafe {
            self.dc.SetTransform(&transform);
        }
    }

    /// Desenha o que `draw` fizer girado `degrees` em torno de `(cx, cy)`,
    /// por cima da transformação atual (escala das prévias).
    pub fn rotated(&self, degrees: f32, cx: f32, cy: f32, draw: impl FnOnce()) {
        unsafe {
            let mut before = windows_numerics::Matrix3x2::identity();
            self.dc.GetTransform(&mut before);
            // Os quartos de volta são exatos: o texto em pé fica nítido.
            let (s, c) = match degrees {
                90.0 => (1.0, 0.0),
                -90.0 => (-1.0, 0.0),
                _ => degrees.to_radians().sin_cos(),
            };
            // Gira em volta do centro: leva o centro à origem, gira, volta.
            let rot = windows_numerics::Matrix3x2 {
                m11: c,
                m12: s,
                m21: -s,
                m22: c,
                m31: cx - c * cx + s * cy,
                m32: cy - s * cx - c * cy,
            };
            self.dc.SetTransform(&(rot * before));
            draw();
            self.dc.SetTransform(&before);
        }
    }

    /// Volta ao desenho sem escala nem deslocamento.
    pub fn reset_transform(&self) {
        unsafe {
            self.dc
                .SetTransform(&windows_numerics::Matrix3x2::identity());
        }
    }

    /// Daqui até [`Frame::pop_clip`], só o que cair em `rect` aparece.
    pub fn push_clip(&self, rect: Rect) {
        unsafe {
            self.dc
                .PushAxisAlignedClip(&rect.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }

    pub fn pop_clip(&self) {
        unsafe {
            self.dc.PopAxisAlignedClip();
        }
    }

    /// Texto dentro de `rect`, conforme o estilo (uma linha com reticências ou
    /// com quebra).
    pub fn text(&self, text: &str, style: &TextStyle, rect: Rect, color: Color) {
        unsafe {
            self.brush.SetColor(&color.d2d());
        }
        style.draw(self.dc, self.brush, text, rect.d2d());
    }

    /// Copia uma [`Snapshot`] com o canto em (`x`, `y`).
    pub fn snapshot(&self, s: &Snapshot, x: f32, y: f32) {
        // No pixel inteiro da tela: a imagem fica tão nítida quanto o
        // desenho direto.
        let k = self.dpi() / 96.0;
        let (x, y) = ((x * k).round() / k, (y * k).round() / k);
        unsafe {
            self.dc.DrawBitmap(
                &s.bitmap,
                Some(&Rect::new(x, y, s.w, s.h).d2d()),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
        }
    }

    /// DPI do desenho (para guardar uma [`Snapshot`] na mesma nitidez).
    pub fn dpi(&self) -> f32 {
        let (mut x, mut y) = (0.0, 0.0);
        unsafe { self.dc.GetDpi(&mut x, &mut y) };
        x
    }

    /// Termina o quadro e apresenta, esperando a próxima atualização da tela.
    pub fn present(self) -> Result<()> {
        unsafe {
            self.dc.EndDraw(None, None)?;
            match self.swapchain {
                Some(swapchain) => swapchain.Present(1, DXGI_PRESENT(0)).ok(),
                None => Ok(()),
            }
        }
    }
}

fn rounded(rect: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: rect.d2d(),
        radiusX: radius,
        radiusY: radius,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imagem_refeita_menor_em_png() {
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        // Sem placa de vídeo nem renderizador por software: nada a testar.
        let Ok(graphics) = Graphics::new(true) else {
            return;
        };
        let source = include_bytes!("../../../assets/water.png");
        let path = std::env::temp_dir().join(format!("sonivitra-teste-{}.png", std::process::id()));
        graphics.save_png(source, 100, &path).unwrap();
        let png = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(png.starts_with(b"\x89PNG"));
        let image = graphics.image(&png).unwrap();
        assert_eq!((image.width, image.height), (100, 50));
    }
}
