use tauri::{
  plugin::{Builder, TauriPlugin},
  Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Httpd;
#[cfg(mobile)]
use mobile::Httpd;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the httpd APIs.
pub trait HttpdExt<R: Runtime> {
  fn httpd(&self) -> &Httpd<R>;
}

impl<R: Runtime, T: Manager<R>> crate::HttpdExt<R> for T {
  fn httpd(&self) -> &Httpd<R> {
    self.state::<Httpd<R>>().inner()
  }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
  Builder::new("httpd")
    .invoke_handler(tauri::generate_handler![commands::get_services, commands::stop_service, commands::listen_static])
    .setup(|app, api| {
      #[cfg(mobile)]
      let httpd = mobile::init(app, api)?;
      #[cfg(desktop)]
      let httpd = desktop::init(app, api)?;
      app.manage(httpd);
      Ok(())
    })
    .build()
}
