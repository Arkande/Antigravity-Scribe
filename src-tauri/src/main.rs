#![allow(non_snake_case)]
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod commands;
mod error;
mod fs;
mod markdown;
mod project;
mod search;

use std::path::PathBuf;

use log::{debug, info};

// GEN02 : Salue l'utilisateur
#[tauri::command]
fn greet(name: &str) -> String {
    debug!("E>> greet name={}", name);
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// GEN02 : Charge un projet depuis un chemin
#[tauri::command]
async fn loadProject(path: String) -> Result<project::tree::TreeNode, String> {
    debug!("E>> loadProject path={}", path);
    let path_buf = PathBuf::from(path);
    match project::loader::loadProject(&path_buf) {
        Ok(tree) => Ok(tree),
        Err(e) => Err(format!("Failed to load project: {}", e)),
    }
}

fn main() {
    let _ = simplelog::TermLogger::init(
        simplelog::LevelFilter::Debug,
        simplelog::Config::default(),
        simplelog::TerminalMode::Mixed,
        simplelog::ColorChoice::Auto,
    );

    info!("Starting Scribe Tauri Backend v2...");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet, loadProject])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
