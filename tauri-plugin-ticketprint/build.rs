const COMMANDS: &[&str] = &[
    "list_printers",
    "default_printer",
    "printer_info",
    "print",
    "print_escpos",
    "send_raw",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
