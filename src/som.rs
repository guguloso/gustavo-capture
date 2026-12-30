pub fn agora() -> f64 {
    use windows::Win32::System::Performance::*;
    let (mut f, mut c) = (0i64, 0i64);
    unsafe { let _ = QueryPerformanceFrequency(&mut f); let _ = QueryPerformanceCounter(&mut c); }
    c as f64 / f.max(1) as f64
}

