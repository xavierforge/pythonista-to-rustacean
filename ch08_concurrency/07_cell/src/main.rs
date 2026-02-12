use std::cell::Cell;
// 一個應用程式的設定
struct Config {
    use_experimental_feature: Cell<bool>,
}
impl Config {
    // 一個在不可變參考 &self 上的方法
    fn enable_feature(&self) {
        // 即使 &self 是不可變的，Cell 允許我們修改內部值
        self.use_experimental_feature.set(true);
    }
    fn is_feature_enabled(&self) -> bool {
        // .get() 會複製一份 bool 值出來
        self.use_experimental_feature.get()
    }
}
fn main() {
    // config 是一個不可變綁定
    let config = Config {
        use_experimental_feature: Cell::new(false),
    };
    println!("Feature enabled: {}", config.is_feature_enabled()); // false
    config.enable_feature(); // 呼叫 &self 的方法
    println!("Feature enabled: {}", config.is_feature_enabled()); // true
}
