//! Program aplikasi Zevrigo Node — mode desktop. Isi aplikasi ada di pustaka `zevrigo_node_desktop_lib`.

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match zevrigo_node_desktop_lib::try_run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zevrigo-node-desktop: {error}");
            ExitCode::FAILURE
        }
    }
}
