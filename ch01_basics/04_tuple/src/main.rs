fn main() {
    let data = ("Rust", 2025, true);

    // 方法一：透過句號 . 加索引值取得
    println!("Language: {}", data.0); // Rust
    println!("Year: {}", data.1); // 2025
    println!("Is awesome: {}", data.2); // true
    // 方法二：使用模式配對 (pattern matching) 進行解構
    let (lang, year, is_awesome) = data;
    println!("Language: {}", lang);
    println!("Year: {}", year);
    println!("Is awesome: {}", is_awesome);
}
