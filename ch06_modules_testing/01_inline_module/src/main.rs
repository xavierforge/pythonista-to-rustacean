// 應用程式的主要邏輯
fn main() {
    println!("App running...");
    // 透過 模組名稱:: 函式名稱 來呼叫
    config::load_config();
}

// ------------------------------------
// 定義一個名為 `config` 的內嵌模組
// ------------------------------------
mod config {
    // 標記為 `pub`，`main` 函式才能呼叫它
    pub fn load_config() {
        println!("Loading configuration...");
        // 模組可以有自己的內部輔助函式
        parse_env();
    }
    // 這個函式預設是私有的 (private)，
    // 只能在 `config` 模組內部被呼叫
    fn parse_env() {
        println!("Parsing environment variables...");
    }
}
