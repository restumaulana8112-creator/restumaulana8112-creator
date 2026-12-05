use tauri::Manager;
use tauri_plugin_positioner::{WindowExt, Position};
use std::time::Duration;
use std::thread;

#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GetWindow, 
    GWL_EXSTYLE, WS_EX_TOPMOST, WS_EX_TOOLWINDOW, HWND_TOPMOST, SWP_NOMOVE, 
    SWP_NOSIZE, SWP_SHOWWINDOW, SWP_NOACTIVATE, GW_HWNDPREV,
    SetClassLongPtrW, GetClassLongPtrW, GCL_STYLE, CS_DROPSHADOW
};

#[tauri::command]
fn resize_window(app: tauri::AppHandle, expanded: bool) {
    if let Some(window) = app.webview_windows().get("main") {
        let _ = if expanded {
            // Ukuran saat notch membesar (lebar 550, tinggi 180)
            window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(550.0, 180.0)))
        } else {
            // Ukuran saat notch kecil (lebar 232, tinggi 50 - sudah dilebihkan untuk kuping)
            window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(232.0, 50.0)))
        };
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![resize_window])
        .setup(|app| {
            let app_handle = app.handle().clone();

            if let Some(window) = app.webview_windows().get("main") {
                let _ = window.set_always_on_top(true);
                let _ = window.move_window(Position::TopCenter);

                #[cfg(target_os = "windows")]
                {
                    if let Ok(hwnd) = window.hwnd() {
                        unsafe {
                            let hwnd_ptr = hwnd.0;
                            
                            // 1. Terapkan Extended Styles agar menembus layer dock
                            let mut ex_style = GetWindowLongPtrW(hwnd_ptr as _, GWL_EXSTYLE);
                            ex_style |= (WS_EX_TOPMOST | WS_EX_TOOLWINDOW) as isize;
                            SetWindowLongPtrW(hwnd_ptr as _, GWL_EXSTYLE, ex_style);

                            // 2. Matikan efek bayangan/border luar jendela (drop shadow)
                            let mut class_style = GetClassLongPtrW(hwnd_ptr as _, GCL_STYLE);
                            class_style &= !(CS_DROPSHADOW as usize);
                            SetClassLongPtrW(hwnd_ptr as _, GCL_STYLE, class_style as _);

                            // 3. Posisikan ke Z-Order teratas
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

            // 4. SMART POLLING: Menjaga posisi Z-Order secara efisien di latar belakang
            #[cfg(target_os = "windows")]
            {
                std::thread::spawn(move || {
                    loop {
                        thread::sleep(Duration::from_millis(500));
                        
                        if let Some(window) = app_handle.webview_windows().get("main") {
                            if let Ok(hwnd) = window.hwnd() {
                                unsafe {
                                    let hwnd_ptr = hwnd.0;
                                    
                                    // Cek apakah ada jendela lain yang menindih di atasnya
                                    let hwnd_above = GetWindow(hwnd_ptr, GW_HWNDPREV);
                                    
                                    if !hwnd_above.is_null() {
                                        SetWindowPos(
                                            hwnd_ptr,
                                            HWND_TOPMOST,
                                            0, 0, 0, 0,
                                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                                        );
                                    }
                                }
                            }
                        }
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}