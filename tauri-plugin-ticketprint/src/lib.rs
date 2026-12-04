//! # tauri-plugin-ticketprint
//!
//! Plugin de Tauri 2 para imprimir tickets en Windows con [`ticketprint`]: GDI con alto de página
//! dinámico (los tickets largos no se cortan) o ESC/POS en un trabajo RAW. El ticket llega del
//! frontend como JSON y la impresión corre en un hilo aparte, así que la ventana no se congela.
//!
//! ```ignore
//! fn main() {
//!     tauri::Builder::default()
//!         .plugin(tauri_plugin_ticketprint::init())
//!         .run(tauri::generate_context!())
//!         .expect("error al iniciar la app");
//! }
//! ```
//!
//! En `src-tauri/capabilities/default.json` se agrega el permiso `"ticketprint:default"`. Desde
//! JavaScript:
//!
//! ```js
//! import { invoke } from '@tauri-apps/api/core';
//! const reporte = await invoke('plugin:ticketprint|print', { printer: 'POSPrinter POS-80C', ticket });
//! ```
//!
//! En macOS y Linux el plugin compila y los comandos responden con el error
//! [`ticketprint::Error::Unsupported`].

#![warn(missing_docs)]

use serde::{Serialize, Serializer};
use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime,
};
use ticketprint::{EscPosOptions, PrintOptions, PrintReport, PrinterInfo, Ticket};

pub use ticketprint;

/// Error que devuelven los comandos. En JavaScript llega como texto en español, listo para mostrar.
#[derive(Debug)]
pub enum Error {
    /// Error de impresión.
    Print(ticketprint::Error),
    /// El hilo de impresión terminó mal.
    Task(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Print(e) => e.fmt(f),
            Error::Task(m) => write!(f, "La tarea de impresión falló: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<ticketprint::Error> for Error {
    fn from(e: ticketprint::Error) -> Self {
        Error::Print(e)
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

/// Resultado de los comandos del plugin.
pub type Result<T> = std::result::Result<T, Error>;

/// Corre una llamada de impresión (que bloquea) fuera del hilo de la interfaz.
async fn blocking<T, F>(f: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> ticketprint::Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| Error::Task(e.to_string()))?
        .map_err(Error::from)
}

mod commands {
    use super::*;

    #[tauri::command]
    pub async fn list_printers() -> Result<Vec<String>> {
        blocking(ticketprint::list_printers).await
    }

    #[tauri::command]
    pub async fn default_printer() -> Result<Option<String>> {
        blocking(ticketprint::default_printer).await
    }

    #[tauri::command]
    pub async fn printer_info(printer: String) -> Result<PrinterInfo> {
        blocking(move || ticketprint::printer_info(&printer)).await
    }

    #[tauri::command]
    pub async fn print(printer: String, ticket: Ticket, options: Option<PrintOptions>) -> Result<PrintReport> {
        let options = options.unwrap_or_default();
        blocking(move || ticketprint::print(&printer, &ticket, &options)).await
    }

    #[tauri::command]
    pub async fn print_escpos(printer: String, ticket: Ticket, options: Option<EscPosOptions>, job_name: Option<String>) -> Result<()> {
        let options = options.unwrap_or_default();
        let job = job_name.unwrap_or_else(|| "Ticket".into());
        blocking(move || ticketprint::print_escpos(&printer, &ticket, &options, &job)).await
    }

    #[tauri::command]
    pub async fn send_raw(printer: String, bytes: Vec<u8>, job_name: Option<String>) -> Result<()> {
        let job = job_name.unwrap_or_else(|| "RAW".into());
        blocking(move || ticketprint::send_raw(&printer, &job, &bytes)).await
    }
}

/// Crea el plugin. Se registra con `tauri::Builder::default().plugin(tauri_plugin_ticketprint::init())`.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("ticketprint")
        .invoke_handler(tauri::generate_handler![
            commands::list_printers,
            commands::default_printer,
            commands::printer_info,
            commands::print,
            commands::print_escpos,
            commands::send_raw,
        ])
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_se_serializa_como_texto() {
        let e = Error::from(ticketprint::Error::PrinterNotFound("X".into()));
        assert_eq!(serde_json::to_string(&e).unwrap(), r#""No se encontró la impresora «X».""#);
    }
}
