# tauri-plugin-httpd

A Tauri plugin that provides multi-instance HTTP server support. Built on **Axum**, it allows you to run multiple dynamic API routers and static file servers on different ports simultaneously, with native support for Tauri's path variables (e.g., `$APPDATA`).

## Features

- **Multi-port Listening**: Spin up multiple HTTP instances in one plugin instance.

- **Hybrid Modes**: Host an Axum Router on one port and static assets on another.

- **Path Resolution**: Native support for $APPDATA, $RESOURCE, and other Tauri's path variables.

- **Async Performance**: Powered by the Tauri async runtime; won't block your main thread.

## Installation

1. Add the dependency to your `src-tauri/Cargo.toml`:

```toml
[dependencies]
tauri-plugin-httpd = { git = "https://github.com/alwynkalleii/tauri-plugin-httpd", branch = "v2" }
```

2. Add `axum` to your dependencies (required to define custom routers):

```sh
cargo add axum
```

## Usage

**1. Define your router**

Configure and register the plugin in your `main.rs` or `lib.rs`:

```rust
use axum::{routing::get, Router};

fn main() {
    let api_router = Router::new()
        .route("/", get(|| async { "Hello!" }))
        .route("/test", get(|| async { "Success" }));

    tauri::Builder::default()
        .plugin(
            tauri_plugin_httpd::Builder::new()
                // Listen on port 3000 for API services
                .listen(3000, api_router)
                .build(),
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**2. Static Path Resolution**

The listen_static method supports the following path formats:

```rust
fn main() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_httpd::Builder::new()
                // Listen on port 8080 for Static services
                .listen_static(8080, "$APPDATA/www")
                .build(),
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**Supported Formats:**

- **Absolute Paths**: e.g., `C:\Users\Name\Documents` (Windows) or `/var/www` (Linux).

- **Tauri Variables**: Supports all [Tauri Path Variables](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/path/mod.rs#L183-L200) such as `$APPDATA`, `$RESOURCE`, `$DOCUMENT`, etc.

## License

MIT