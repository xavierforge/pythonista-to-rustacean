use std::error::Error;
use std::fs::File;
use std::io::{self, Read};

// 範例：從設定檔讀取一個值
fn read_config_value() -> Result<String, io::Error> {
    // 第一步：嘗試開啟檔案
    let file_result = File::open("config.ini");
    let mut file = match file_result {
        Ok(f) => f,
        Err(e) => return Err(e), // Failure: Propagate the error to the caller
    };
    // 第二步：嘗試讀取內容
    let mut content = String::new();
    match file.read_to_string(&mut content) {
        Ok(_) => Ok(content),    // Success: Return Ok(content)
        Err(e) => return Err(e), // Failure: Propagate again
    }
}

// '?' 運算子版本
fn read_config_value_with_q() -> Result<String, io::Error> {
    let mut file = File::open("config.ini")?; // 1. ?
    let mut content = String::new();
    file.read_to_string(&mut content)?; // 2. ?
    Ok(content)
}

// 觀察 main 函式的簽章
fn main() -> Result<(), Box<dyn Error>> {
    // 我們現在可以在 main 裡面使用 '?' 了！
    let config = read_config_value_with_q()?;
    println!("Config value: {}", config);
    // 如果一切順利，我們回傳 Ok(())
    Ok(())
}
