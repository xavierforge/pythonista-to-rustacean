fn main() {
    /// Mutability
    let x = 5;
    // x = 6; // 編譯錯誤！

    let mut counter = 0;
    counter += 1; // OK，因為 counter 是可變的

    /// Shadowing
    let x = 5;

    // 第一次的 x (值為 5) 被「遮蔽」，現在 x 是一個全新的變數
    let x = x + 1;
    {
        // 在這個內部區塊中，x (值為 6) 又被遮蔽了
        let x = x * 2;
        println!("x in inner scope: {}", x); // 印出 12
    }

    // 內部區塊結束，x = 12 的遮蔽失效
    println!("x outside: {}", x); // 印出 6

    let spaces = " "; // spaces 是一個字串
    let spaces = spaces.len(); // spaces 被遮蔽，現在是一個數字

    let mut buffer = String::new();
    buffer.push_str("hello");
    // ... 完成了對 buffer 的修改 ...

    let buffer = buffer;
    // buffer.push_str("world"); // 編譯錯誤！ buffer 現在不可變了

    /// Constant
    const MAX_USERS: u32 = 1000;
}
