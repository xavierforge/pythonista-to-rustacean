fn main() {
    let command = "left";
    let direction = match command {
        "left" => -1,
        "right" => 1,
        _ => 0, // _ 是一個特殊的萬用 (catch-all) 模式
    };

    println!("Direction offset: {direction}"); // 印出 -1
}
