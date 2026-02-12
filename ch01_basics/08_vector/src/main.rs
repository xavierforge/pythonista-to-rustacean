fn main() {
    let mut numbers: Vec<i32> = Vec::new(); // 必須宣告為 mut 才能修改
    numbers.push(1);
    numbers.push(2);
    numbers.push(3);

    // Rust 會自動推導型別為 Vec<i32>
    let numbers = vec![1, 2, 3];

    let v = vec![10, 20, 30, 40, 50];
    // 方法一：使用索引 [] ( 不推薦)
    // 如果索引越界 ( 例如 v[99])，程式會立刻 panic ( 崩潰)
    let third: &i32 = &v[2];
    println!("The third element is {}", third);
    // 方法二：使用 .get() ( 推薦)
    // .get() 不會 panic，而是回傳一個 Option 型別
    let third: Option<&i32> = v.get(2);
    match third {
        Some(value) => println!("The third element is {}", value),
        None => println!("There is no third element."),
    }
    // 嘗試存取不存在的索引
    let ninety_ninth: Option<&i32> = v.get(99); // 會回傳 None
    match ninety_ninth {
        Some(value) => println!("The 99th element is {}", value),
        None => println!("There is no 99th element."), // 程式會安全地印出這行
    }
}
