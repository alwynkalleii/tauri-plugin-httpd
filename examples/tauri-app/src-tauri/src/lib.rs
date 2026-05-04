use axum::{routing::get, Router};
use tauri_plugin_httpd::HttpdExt;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_httpd::init())
    .setup(|app| {
      let app_handle = app.handle().clone();

      tauri::async_runtime::block_on(async move {
        let router = Router::new().route("/", get(|| async { "Hello!" })).route("/test", get(|| async { "Success" }));

        app_handle.httpd().listen("static_service", 12345, router).await.expect("Failed to start static service");

        let services = app_handle.httpd().get_services();
        println!("Services: {:#?}", services);
        // Services: Ok(
        //     [
        //         Service {
        //             label: "static_service",
        //             port: 12345,
        //         },
        //     ],
        // )

        // app_handle.httpd().stop_service("static_service").expect("Failed to stop service;");
      });

      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
