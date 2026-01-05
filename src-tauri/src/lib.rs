use std::{fs::OpenOptions, io::Write};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(text: &str) -> Option<()> {
    println!("got {}", text);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("moshe.txt")
        .ok()?;
    
    println!("opened file");
    file.write_all(text.as_bytes()).ok()?;
    
    println!("wrote to file");
    Some(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
