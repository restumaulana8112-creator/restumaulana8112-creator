use tauri::Manager;
use tauri_plugin_positioner::{WindowExt, Position};

#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, WS_EX_TOPMOST, 
    WS_EX_TOOLWINDOW, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, 
    SWP_SHOWWINDOW, SWP_NOACTIVATE
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![])
        .setup(|app| {
            if let Some(window) = app.webview_windows().get("main") {
                let _ = window.set_always_on_top(true);
                let _ = window.move_window(Position::TopCenter);

                #[cfg(target_os = "windows")]
                {
                    if let Ok(hwnd) = window.hwnd() {
                        unsafe {
                            let hwnd_ptr = hwnd.0;
                            
                            // Gunakan GetWindowLongPtrW yang sudah diimpor
                            let mut ex_style = GetWindowLongPtrW(hwnd_ptr as _, GWL_EXSTYLE);
                            ex_style |= (WS_EX_TOPMOST | WS_EX_TOOLWINDOW) as isize;
                            SetWindowLongPtrW(hwnd_ptr as _, GWL_EXSTYLE, ex_style);

                            SetWindowPos(
                                hwnd_ptr,
                                HWND_TOPMOST,
                                0, 0, 0, 0,
                                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE,
                            );
                        }
                    }
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}