//! GET por HTTPS com o WinHTTP do Windows (sem bibliotecas de rede extras).
//! Usa o proxy configurado no sistema.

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

/// Até este tamanho de resposta (letras são pequenas).
const MAX_BODY: usize = 2 * 1024 * 1024;

/// `GET https://{host}{path}`; `path` já codificado.
pub fn get(user_agent: &str, host: &str, path: &str) -> windows::core::Result<Response> {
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
        let headers: Vec<u16> = "Accept: application/json\r\n".encode_utf16().collect();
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

        let mut body = Vec::new();
        loop {
            let mut available = 0u32;
            WinHttpQueryDataAvailable(request.0, &mut available)?;
            if available == 0 {
                break;
            }
            let start = body.len();
            body.resize(start + available as usize, 0);
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                body[start..].as_mut_ptr() as *mut c_void,
                available,
                &mut read,
            )?;
            body.truncate(start + read as usize);
            if body.len() > MAX_BODY {
                return Err(windows::core::Error::new(
                    windows::core::HRESULT(-1),
                    "resposta grande demais",
                ));
            }
        }
        Ok(Response {
            status,
            body,
            retry_after,
        })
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
