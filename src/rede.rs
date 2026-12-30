use windows::core::{w, HSTRING, PCWSTR};

pub fn pegar(url: &str, ate: usize, andou: &dyn Fn(usize, usize)) -> Result<Vec<u8>, String> {
    use windows::Win32::Networking::WinHttp::*;
    let sem = |_: windows::core::Error| "sem conexão com esse site".to_string();
    let r = url.strip_prefix("https://").ok_or("só abro links https")?;
    let (casa, resto) = r.split_once('/').unwrap_or((r, ""));
    if casa.contains('@') || casa.contains(':') { return Err("link estranho".into()); }
    struct H(*mut core::ffi::c_void);
    impl Drop for H { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
    unsafe {
        let s = H(WinHttpOpen(w!("GustavoCaptura/1 (Windows)"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0));
        if s.0.is_null() { return Err("sem internet".into()); }
        let _ = WinHttpSetTimeouts(s.0, 10000, 10000, 20000, 30000);
        let c = H(WinHttpConnect(s.0, &HSTRING::from(casa), 443, 0));
        let q = H(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(format!("/{resto}")), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE));
        if q.0.is_null() { return Err("sem internet".into()); }
        let redirecionamento = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        WinHttpSetOption(Some(q.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&redirecionamento.to_le_bytes())).map_err(sem)?;
        WinHttpSendRequest(q.0, None, None, 0, 0, 0).map_err(sem)?;
        WinHttpReceiveResponse(q.0, std::ptr::null_mut()).map_err(sem)?;
        let num = |k: u32| { let (mut v, mut n) = (0u32, 4u32); WinHttpQueryHeaders(q.0, k | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut v as *mut _ as *mut _), &mut n, std::ptr::null_mut()).is_ok().then_some(v) };
        match num(WINHTTP_QUERY_STATUS_CODE) { Some(200) => {} Some(404) => return Err("esse link não existe mais".into()), Some(401 | 403) => return Err("o site não deixou baixar".into()), Some(429) => return Err("o site pediu para esperar um pouco".into()), n => return Err(format!("o site respondeu {}", n.unwrap_or(0))) }
        let total = num(WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as usize;
        if total > ate { return Err("arquivo grande demais".into()); }
        let mut corpo = Vec::with_capacity(total);
        let mut t = vec![0u8; 1 << 16];
        loop {
            let mut l = 0u32;
            WinHttpReadData(q.0, t.as_mut_ptr() as *mut _, t.len() as u32, &mut l).map_err(|_| "a conexão caiu no meio".to_string())?;
            if l == 0 { break; }
            corpo.extend_from_slice(&t[..l as usize]);
            if corpo.len() > ate { return Err("arquivo grande demais".into()); }
            andou(corpo.len(), total);
        }
        if total > 0 && corpo.len() < total { return Err("a conexão caiu no meio".into()); }
        Ok(corpo)
    }
}

