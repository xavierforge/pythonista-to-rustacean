// 宣告一個名為 `networking` 的模組。
// Rust 編譯器會自動去尋找 `src/networking.rs` 檔案。
// `pub` 表示這個模組本身也是 Crate 公開 API 的一部分。
pub mod networking;

// 宣告一個名為 `database` 的模組。
// Rust 編譯器會自動去尋找 `src/database.rs` 檔案。
pub mod database;
// 這個 Crate 的公開 API 可以組合來自不同模組的功能
pub fn initialize_app() {
    println!("Initializing application...");
    networking::connect();
    database::migrate();
}
