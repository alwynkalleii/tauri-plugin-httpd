// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use axum::{Router, routing::get};

fn main() {
    let api_router = Router::new()
        .route(
            "/",
            get(|| async { "Axum Server is running in Tauri Plugin!" }),
        )
        .route("/test", get(|| async { "Success" }));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_httpd::Builder::new()
                .listen(3000, api_router)
                .listen_static(8080, "$APPDATA/")
                .build(),
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
