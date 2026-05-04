use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Service {
  pub label: String,
  pub port: u16,
}
