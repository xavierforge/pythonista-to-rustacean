// 宣告 `client` 子模組
// 編譯器會尋找 `src/networking/client.rs`
// `pub` 使 `client` 模組也能被 `networking` 模組的外部看見
pub mod client;

// 這個檔案的「所有內容」，
// 就被視為 `networking` 模組的內容。
pub fn connect() {
    println!("Networking: Connecting...");
    // 我們可以從這裡呼叫子模組的功能
    client::ping();
}
