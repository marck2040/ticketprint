# tauri-plugin-ticketprint

Plugin de Tauri 2 para imprimir tickets en Windows con [`ticketprint`](https://crates.io/crates/ticketprint):
GDI con alto de página dinámico (los tickets largos no se cortan) o ESC/POS en un trabajo RAW.
La impresión corre en un hilo aparte, así que la ventana no se congela.

> *English:* Tauri 2 plugin to print receipts on Windows thermal printers (80/58 mm) with GDI or
> ESC/POS, through the `ticketprint` crate. On macOS and Linux it compiles and the commands return
> an "unsupported" error.

## Instalación

En `src-tauri/Cargo.toml`:

```toml
[dependencies]
tauri-plugin-ticketprint = "0.1"
```

En `src-tauri/src/lib.rs`:

```rust,ignore
tauri::Builder::default()
    .plugin(tauri_plugin_ticketprint::init())
```

En `src-tauri/capabilities/default.json`, dentro de `permissions`:

```json
"ticketprint:default"
```

`ticketprint:default` permite listar impresoras, leer sus datos, `print` y `print_escpos`. Para
mandar bytes sin revisar con `send_raw` hay que agregar también `"ticketprint:allow-send-raw"`.

Para el frontend, con tipos de TypeScript:

```sh
npm install tauri-plugin-ticketprint-api
```

## Uso desde JavaScript

```ts
import { print, listPrinters, type Ticket } from 'tauri-plugin-ticketprint-api'

const ticket: Ticket = {
  items: [
    { type: 'text', text: 'MI TIENDA', style: { sizePt: 12, bold: true, align: 'center' } },
    { type: 'separator' },
    { type: 'row', cols: [ { text: '2 x Café', width: 0.7 }, { text: '$3.00', width: 0.3, align: 'right' } ] },
    { type: 'qr', data: 'https://ejemplo.com/consulta', sizeMm: 30 },
    { type: 'cut' },
  ],
}

const reporte = await print('POSPrinter POS-80C', ticket, { jobName: 'Venta 123' })
console.log(`${reporte.contentHeightMm} mm en ${reporte.pages} página(s)`)
```

Sin el paquete de npm también funciona con `invoke`:

```ts
import { invoke } from '@tauri-apps/api/core'
await invoke('plugin:ticketprint|print', { printer: 'POSPrinter POS-80C', ticket })
```

## Comandos

| Comando | Argumentos | Devuelve |
|---|---|---|
| `list_printers` | | `string[]` |
| `default_printer` | | `string \| null` |
| `printer_info` | `printer` | DPI, área imprimible y papeles del driver |
| `print` | `printer`, `ticket`, `options?` | reporte de impresión |
| `print_escpos` | `printer`, `ticket`, `options?`, `jobName?` | nada |
| `send_raw` | `printer`, `bytes`, `jobName?` | nada |

Los errores llegan como texto en español, listo para mostrar al usuario.

## Licencia

MIT o Apache-2.0, a elección.
