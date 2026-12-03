// Im fertigen Programm kein zusätzliches Konsolenfenster anzeigen.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    fotothek_lib::run()
}
