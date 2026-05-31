// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {name}! You've been greeted from Rust!")
}

#[tauri::command]
fn get_temperature(location: &str) -> String {
    let raw_url = format!("http://wttr.in/{location}?format=3");
    let url = reqwest::blocking::get(raw_url).expect("Cannot get wttr.in");
    let result = url.bytes().expect("Cannot read the text from wttr.in");
    String::from_utf8(result.to_vec()).unwrap_or(String::from("Empty Response"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, get_temperature])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
