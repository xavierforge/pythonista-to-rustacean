struct Config {
    value: String,
}

fn main() {
    let config_ref: &Config; // 宣告一個設定檔參考，生命週期始於此

    /// Bad
    {
        // 在一個臨時的作用域中，我們建立了一個臨時設定
        let temp_config = Config {
            value: String::from("臨時設定"),
        };
        // config_ref = &temp_config; // 💥 錯誤！
    } // `temp_config` 在此被銷毀

    // 當我們想使用時，它指向的資料早已消失
    // println!(" 使用的設定是: {}", config_ref.value);

    /// Fixed
    // 將主要設定檔移到與參考相同或更長的作用域
    let main_config = Config {
        value: String::from("主要設定"),
    };
    let config_ref = &main_config; // OK! `main_config` 的生命週期涵蓋了 `config_ref`
    println!("使用的設定是: {}", config_ref.value);
}
