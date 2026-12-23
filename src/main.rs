#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// A crash writes `crash.log` beside the saves (with the version, where it happened and a
/// backtrace) and, on Windows, says so in a message box instead of vanishing.
fn crash_reports() {
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        let report = format!("Infringe {} crashed ({} UTC, unix {}) on thread {}\n{}\n\n{}\n", env!("CARGO_PKG_VERSION"), infringe::sim::deep::date_of((secs / 86_400) as i64), secs, thread, info, bt);
        let dir = infringe::sim::profile::Profile::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("crash.log");
        let _ = std::fs::write(&path, &report);
        eprintln!("{}", report);
        // Only the main thread going down ends the game; a helper thread's panic is just logged.
        #[cfg(windows)]
        if thread == "main" {
            use std::os::windows::ffi::OsStrExt;
            let msg = format!("Infringe has crashed. Sorry.\n\nA report was saved to:\n{}\n\nPlease send it with your bug report.", path.display());
            let w = |s: &str| std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect::<Vec<u16>>();
            unsafe {
                winapi::um::winuser::MessageBoxW(std::ptr::null_mut(), w(&msg).as_ptr(), w("Infringe").as_ptr(), winapi::um::winuser::MB_OK | winapi::um::winuser::MB_ICONERROR);
            }
        }
    }));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| a == "--shot" || a == "--bench" || a == "--balance") {
        crash_reports();
    }
    if args.iter().any(|a| a == "--crash-test") {
        panic!("a test crash (--crash-test)");
    }
    let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    if let Some(name) = arg("--shot") {
        let ticks = arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(60);
        let out = arg("--out").unwrap_or_else(|| format!("build/shots/{}.png", name));
        let scale = arg("--scale").and_then(|s| s.parse().ok()).unwrap_or(2);
        infringe::shots::run(&name, ticks, &out, scale);
        return;
    }
    if let Some(dir) = arg("--papers") {
        infringe::shots::papers(&dir);
        return;
    }
    if let Some(dir) = arg("--icon") {
        // The icon: PNGs at each size and the Windows .ico (see build.rs).
        let _ = std::fs::create_dir_all(&dir);
        for n in [16u32, 32, 48, 64, 128, 256, 512] {
            let path = format!("{}/icon_{}.png", dir, n);
            image::save_buffer(&path, &infringe::render::icon::rgba(n), n, n, image::ExtendedColorType::Rgba8).expect("png");
        }
        std::fs::write(format!("{}/infringe.ico", dir), infringe::render::icon::ico(&[16, 24, 32, 48, 64, 256])).expect("ico");
        println!("icon written to {}", dir);
        return;
    }
    if args.iter().any(|a| a == "--balance") {
        infringe::shots::balance(arg("--secs").and_then(|s| s.parse().ok()).unwrap_or(120));
        return;
    }
    if let Some(name) = arg("--bench") {
        let ticks = arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(600);
        infringe::shots::bench(&name, ticks);
        return;
    }
    macroquad::Window::from_config(infringe::app::conf(), infringe::app::main());
}
