# Cambios

## 0.1.0 (sin publicar)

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

## tauri-plugin-ticketprint 0.1.0 (sin publicar)

- Plugin de Tauri 2 con los comandos `list_printers`, `default_printer`, `printer_info`, `print`,
  `print_escpos` y `send_raw`, que corren en un hilo aparte.
- Permiso `ticketprint:default` (todo menos `send_raw`).
- Paquete de npm `tauri-plugin-ticketprint-api` con funciones y tipos de TypeScript.
