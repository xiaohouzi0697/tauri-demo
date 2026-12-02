use tauri_plugin_dialog::DialogExt;

#[tauri::command]
fn hello_world(app: tauri::AppHandle) {
    app.dialog()
        .message("HelloWorld!")
        .title("HelloWorld")
        .show(|_| {});
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![hello_world])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
