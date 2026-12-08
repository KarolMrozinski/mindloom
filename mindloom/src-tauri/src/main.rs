// src-tauri/src/main.rs

#![cfg_attr(miri, feature(strict_provenance))]
use std::sync::Arc;
use tauri::{Manager, SystemTray, CustomMenuItem, MenuItem, Submenu, Menu, MenuEntry, NativeWindow};
use tauri::menu::{MenuBuilder, SubmenuBuilder};

mod config;
mod db;
mod privacy;
mod capture;
mod ocr;
mod llm;
mod obsidian;

#[cfg(target_os = "windows")]
use winapi::um::winuser::{RegisterHotKey, UnregisterHotKey, MOD_ALT, VK_SPACE};

fn main() {
    let config = Arc::new(config::Config::load().unwrap());
    
    // Initialize database
    db::init_db(&db::establish_connection().unwrap()).unwrap();
    
    // Setup system tray and menu
    let quit_item = MenuItem::new("quit").text("Quit");
    let settings_item = MenuItem::new("settings").text("Settings");
    
    let submenu = SubmenuBuilder::new()
        .item(settings_item)
        .build();

    let menu = MenuBuilder::new()
        .system_tray_menu(
            tauri::menu::SystemTrayMenu::new()
                .add_item(quit_item)
                .add_native_item(tauri::menu::NativeMenuItem::Separator)
                .add_item(MenuItem::new("about").text("About"))
                .add_item(MenuItem::new("toggle").text("Toggle Window"))
        )
        .build();

    let system_tray = SystemTray::new()
        .with_menu(menu);

    tauri::Builder::default()
        .setup(move |app| {
            // Setup hotkey for global shortcut Alt+Space
            #[cfg(target_os = "windows")]
            {
                let window = app.get_window("main").unwrap();
                unsafe { 
                    RegisterHotKey(
                        window.hwnd().unwrap() as *mut winapi::c_void,
                        1, // ID
                        MOD_ALT,
                        VK_SPACE
                    );
                }
            }

            Ok(())
        })
        .on_system_tray_event(|app, event| {
            match event {
                tauri::SystemTrayEvent::MenuItemClick { id } => {
                    match id.as_str() {
                        "quit" => app.exit(0),
                        "about" => {
                            // Show about dialog
                            if let Some(window) = app.get_window("main") {
                                window.show().unwrap();
                            }
                        },
                        _ => {}
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            // Add your invoke handlers here  
        ])
        .system_tray(system_tray)
        .build(tauri::generate_context!())
        .expect("error while building tauri app")
        .run(|_app_handle, event| {
            match event {
                #[cfg(target_os = "windows")]
                tauri::RunEvent::GlobalShortcutPressed(id) => {
                    if id == 1 { // Alt+Space
                        // Show the command palette
                        if let Some(window) = _app_handle.get_window("main") {
                            window.show().unwrap();
                        }
                    }
                }
                _ => {}
            }
        })
}