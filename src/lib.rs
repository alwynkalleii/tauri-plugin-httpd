use axum::Router;
use std::net::SocketAddr;
use tauri::Manager;
use tauri::{
    Runtime,
    plugin::{Builder as PluginBuilder, TauriPlugin},
};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;
enum ServiceType {
    Dynamic(Router),
    Static(String),
}
struct ServiceConfig {
    port: u16,
    content: ServiceType,
}
pub struct Builder {
    services: Vec<ServiceConfig>,
}

impl Builder {
    pub fn new() -> Self {
        Self {
            services: Vec::new(),
        }
    }

    pub fn listen(mut self, port: u16, router: Router) -> Self {
        self.services.push(ServiceConfig {
            port,
            content: ServiceType::Dynamic(router),
        });
        self
    }

    pub fn listen_static(mut self, port: u16, path: &str) -> Self {
        self.services.push(ServiceConfig {
            port,
            content: ServiceType::Static(path.to_string()),
        });
        self
    }

    pub fn build<R: Runtime>(self) -> TauriPlugin<R> {
        let services = self.services;

        PluginBuilder::new("httpd")
            .setup(move |app, _api| {
                for service in services {
                    let addr = SocketAddr::from(([127, 0, 0, 1], service.port));
                    let app_handle = app.clone();

                    tauri::async_runtime::spawn(async move {
                        let router = match service.content {
                            ServiceType::Dynamic(r) => r,
                            ServiceType::Static(raw_path) => {
                                let physical_path =
                                    app_handle.path().parse(&raw_path).expect("failed to parse path.");
                                
                                // if !physical_path.exists() {
                                //     std::fs::create_dir_all(&physical_path).ok();
                                // }

                                Router::new().fallback_service(ServeDir::new(physical_path))
                            }
                        };

                        let listener = TcpListener::bind(addr).await.unwrap();
                        println!("🚀 server started: http://{}", addr);
                        axum::serve(listener, router).await.unwrap();
                    });
                }
                Ok(())
            })
            .build()
    }
}
