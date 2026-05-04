use serde::de::DeserializeOwned;
use tauri::{
  plugin::{PluginApi, PluginHandle},
  AppHandle, Runtime,
};

use crate::models::*;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_httpd);

// initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(_app: &AppHandle<R>, api: PluginApi<R, C>) -> crate::Result<Httpd<R>> {
  #[cfg(target_os = "android")]
  let handle = api.register_android_plugin("", "ExamplePlugin")?;
  #[cfg(target_os = "ios")]
  let handle = api.register_ios_plugin(init_plugin_httpd)?;
  Ok(Httpd { mobile_handle: handle, services: Vec::new() })
}

/// Access to the httpd APIs.
pub struct Httpd<R: Runtime> {
  mobile_handle: PluginHandle<R>,
  services: Vec<ServiceConfig>,
}

impl<R: Runtime> Httpd<R> {
  pub fn ping(&self, payload: PingRequest) -> crate::Result<PingResponse> {
    self.mobile_handle.run_mobile_plugin("ping", payload).map_err(Into::into)
  }
}
