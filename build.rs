const COMMANDS: &[&str] = &["get_services", "stop_service", "listen_static"];

fn main() {
  tauri_plugin::Builder::new(COMMANDS).android_path("android").ios_path("ios").build();
}
