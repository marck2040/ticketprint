import { invoke } from '@tauri-apps/api/core'

export type Align = 'left' | 'center' | 'right'
export type Ecc = 'L' | 'M' | 'Q' | 'H'

export interface Style {
  sizePt?: number
  bold?: boolean
  align?: Align
  font?: string
}

export interface Col {
  text: string
  width: number
  align?: Align
  bold?: boolean
}

export type Item =
  | { type: 'text'; text: string; style?: Style }
  | { type: 'row'; cols: Col[]; style?: Style }
  | { type: 'separator'; char?: string }
  | { type: 'feed'; mm: number }
  | { type: 'qr'; data: string; sizeMm: number; ecc?: Ecc; align?: Align }
  /** Un bit por punto: filas de ceil(widthPx / 8) bytes, 1 es negro, en base64. */
  | { type: 'image'; widthPx: number; bits: string; widthMm: number; align?: Align }
  | { type: 'cut' }

export interface Ticket {
  /** Ancho del papel en mm. 80 por defecto. */
  paperWidthMm?: number
  font?: string
  items: Item[]
}

export type HeightStrategy = 'auto' | 'dynamic' | 'longPaper' | 'paginate'

export interface PrintOptions {
  jobName?: string
  strategy?: HeightStrategy
  bottomMarginMm?: number
  printableWidthMm?: number | null
  offsetXMm?: number
}

export interface EscPosOptions {
  cols?: number
  dotsPerMm?: number
  codepage?: 'pc850'
  codepageCmd?: number
  feedBeforeCut?: number
}

export interface PrintReport {
  dpi: [number, number]
  widthPx: number
  driverWidthPx: number
  contentHeightPx: number
  contentHeightMm: number
  strategy: HeightStrategy
  pageHeightPx: number
  pages: number
  notes: string[]
}

export interface PaperForm {
  id: number
  name: string
  widthMm: number
  lengthMm: number
}

export interface PrinterInfo {
  name: string
  dpi: [number, number]
  printablePx: [number, number]
  physicalPx: [number, number]
  offsetPx: [number, number]
  paperId: number
  paperMm: [number, number]
  driverVersion: number
  forms: PaperForm[]
}

/** Nombres de las impresoras instaladas. */
export async function listPrinters(): Promise<string[]> {
  return await invoke('plugin:ticketprint|list_printers')
}

/** Impresora predeterminada de Windows, o null si no hay. */
export async function defaultPrinter(): Promise<string | null> {
  return await invoke('plugin:ticketprint|default_printer')
}

/** DPI, área imprimible y tamaños de papel que reporta el driver. */
export async function printerInfo(printer: string): Promise<PrinterInfo> {
  return await invoke('plugin:ticketprint|printer_info', { printer })
}

/** Imprime el ticket con GDI. Los errores llegan como texto en español. */
export async function print(printer: string, ticket: Ticket, options?: PrintOptions): Promise<PrintReport> {
  return await invoke('plugin:ticketprint|print', { printer, ticket, options })
}

/** Imprime el ticket como ESC/POS en un trabajo RAW. */
export async function printEscpos(
  printer: string,
  ticket: Ticket,
  options?: EscPosOptions,
  jobName?: string
): Promise<void> {
  await invoke('plugin:ticketprint|print_escpos', { printer, ticket, options, jobName })
}

/** Manda bytes sin interpretar (necesita el permiso `ticketprint:allow-send-raw`). */
export async function sendRaw(printer: string, bytes: Uint8Array | number[], jobName?: string): Promise<void> {
  await invoke('plugin:ticketprint|send_raw', { printer, bytes: Array.from(bytes), jobName })
}
