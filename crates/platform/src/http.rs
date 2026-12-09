//! GET por HTTPS com o WinHTTP do Windows (sem bibliotecas de rede extras).
//! Usa o proxy configurado no sistema e segue redirecionamentos HTTPS.

use std::ffi::c_void;

use windows::Win32::Networking::WinHttp::*;
use windows::core::PCWSTR;

pub struct Response {
    pub status: u32,
    pub body: Vec<u8>,
    /// `Retry-After` em segundos, quando o servidor pede para esperar.
    pub retry_after: Option<u64>,
}

/// Fecha o identificador do WinHTTP ao sair do escopo.
struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn check(h: *mut c_void) -> windows::core::Result<Handle> {
    if h.is_null() {
        Err(windows::core::Error::from_thread())
    } else {
        Ok(Handle(h))
    }
}

/// Até este tamanho de resposta em [`get`] (respostas JSON pequenas).
const MAX_BODY: usize = 2 * 1024 * 1024;

fn too_big() -> windows::core::Error {
    windows::core::Error::new(windows::core::HRESULT(-1), "resposta grande demais")
}

/// `GET https://{host}{path}`; `path` já codificado.
pub fn get(user_agent: &str, host: &str, path: &str) -> windows::core::Result<Response> {
    let mut body = Vec::new();
    let (status, retry_after) =
        request(user_agent, host, path, "application/json", &mut |chunk| {
            body.extend_from_slice(chunk);
            if body.len() > MAX_BODY {
                Err(too_big())
            } else {
                Ok(())
            }
        })?;
    Ok(Response {
        status,
        body,
        retry_after,
    })
}

/// Baixa `url` (`https://host/caminho`) para `file`, até `max` bytes,
/// chamando `progress(baixado, total)` a cada pedaço. Devolve o status HTTP;
/// o arquivo só é válido com 200.
pub fn download(
    user_agent: &str,
    url: &str,
    file: &std::path::Path,
    max: u64,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> windows::core::Result<u32> {
    use std::io::Write;
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| windows::core::Error::new(windows::core::HRESULT(-1), "só HTTPS"))?;
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let path = if path.is_empty() { "/" } else { path };
    let mut out = std::fs::File::create(file)
        .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
    let mut done = 0u64;
    let total = std::cell::Cell::new(None);
    let (status, _) = request_with(
        user_agent,
        host,
        path,
        "application/octet-stream",
        &mut |len| total.set(len),
        &mut |chunk| {
            done += chunk.len() as u64;
            if done > max {
                return Err(too_big());
            }
            out.write_all(chunk).map_err(|e| {
                windows::core::Error::new(windows::core::HRESULT(-1), e.to_string())
            })?;
            progress(done, total.get());
            Ok(())
        },
    )?;
    Ok(status)
}

fn request(
    user_agent: &str,
    host: &str,
    path: &str,
    accept: &str,
    sink: &mut dyn FnMut(&[u8]) -> windows::core::Result<()>,
) -> windows::core::Result<(u32, Option<u64>)> {
    request_with(user_agent, host, path, accept, &mut |_| {}, sink)
}

fn request_with(
    user_agent: &str,
    host: &str,
    path: &str,
    accept: &str,
    length: &mut dyn FnMut(Option<u64>),
    sink: &mut dyn FnMut(&[u8]) -> windows::core::Result<()>,
) -> windows::core::Result<(u32, Option<u64>)> {
    unsafe {
        let agent = wide(user_agent);
        let session = check(WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        // Resolver, conectar, enviar, receber (ms).
        WinHttpSetTimeouts(session.0, 5000, 5000, 8000, 8000)?;
        let host = wide(host);
        let connection = check(WinHttpConnect(
            session.0,
            PCWSTR(host.as_ptr()),
            INTERNET_DEFAULT_HTTPS_PORT,
            0,
        ))?;
        let verb = wide("GET");
        let object = wide(path);
        let request = check(WinHttpOpenRequest(
            connection.0,
            PCWSTR(verb.as_ptr()),
            PCWSTR(object.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let headers: Vec<u16> = format!("Accept: {accept}\r\n").encode_utf16().collect();
        WinHttpSendRequest(request.0, Some(&headers), None, 0, 0, 0)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;

        let mut status = 0u32;
        let mut len = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )?;
        let mut retry = 0u32;
        let mut len = size_of::<u32>() as u32;
        let retry_after = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_RETRY_AFTER | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut retry as *mut u32 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
        .ok()
        .map(|_| retry as u64);

        let mut content_length = 0u64;
        let mut len = size_of::<u64>() as u32;
        let known = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
            PCWSTR::null(),
            Some(&mut content_length as *mut u64 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
        .is_ok();
        length(known.then_some(content_length));

        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut read,
            )?;
            if read == 0 {
                break;
            }
            sink(&buf[..read as usize])?;
        }
        Ok((status, retry_after))
    }
}

/// Codifica um valor para a parte de consulta da URL (RFC 3986).
pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
