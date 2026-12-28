# Cambios

## 0.2.0 (sin publicar)

- Nuevo elemento `Item::Image` (`{ "type": "image" }` en JSON): imagen de un bit por punto, por ejemplo un logo,
  en GDI y en ESC/POS (`GS v 0`). El crate no abre PNG ni JPG: recibe los bits ya convertidos.
- `tauri-plugin-ticketprint` 0.2.0 usa esta versión y agrega el tipo `image` en TypeScript.

## 0.1.0 (2026-12-04)

Primera versión.

- Documento declarativo (`Ticket`, `Item`, `Style`, `Col`) con builder y JSON (serde).
- Backend GDI: mide el ticket con la fuente y el DPI reales y pide una página del alto exacto
  (`DMPAPER_USER`), con alternativas de papel largo y paginación sin partir líneas ni el QR.
- Ancho imprimible limitado al cabezal (papel menos 8 mm por defecto) y corrimiento horizontal.
- QR generado con `qrcodegen` y dibujado con módulos de puntos enteros.
- Backend ESC/POS en trabajo RAW: PC850, filas por columnas, QR nativo, corte.
- `list_printers`, `default_printer`, `printer_info`, `send_raw`.
- `PrintOptions`, `EscPosOptions`, `PrintReport` y `PrinterInfo` se leen y escriben como JSON
  (camelCase), para usarlos desde Tauri.
- Probado en SAT Q22 (80 mm, 203 DPI).

## tauri-plugin-ticketprint 0.1.1

- Corrige la compilación de la documentación en docs.rs: ya no se pasa `--cfg docsrs` a `rustc`
  para todas las dependencias (rompía `web-time`, una dependencia de Tauri).

## tauri-plugin-ticketprint 0.1.0 (2026-12-04)

- Plugin de Tauri 2 con los comandos `list_printers`, `default_printer`, `printer_info`, `print`,
  `print_escpos` y `send_raw`, que corren en un hilo aparte.
- Permiso `ticketprint:default` (todo menos `send_raw`).
- Paquete de npm `tauri-plugin-ticketprint-api` con funciones y tipos de TypeScript.
