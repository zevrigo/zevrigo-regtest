//! Program aplikasi Zevrigo Node — mode VPS. Isi aplikasi ada di pustaka `zevrigo_node_vps_remote_lib`.

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match zevrigo_node_vps_remote_lib::try_run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zevrigo-node-vps-remote: {error}");
            ExitCode::FAILURE
        }
    }
}
