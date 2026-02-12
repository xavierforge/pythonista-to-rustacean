fn check_system_ready() -> bool {
    false
}

fn main() {
    /// Loop
    let mut counter = 1;
    loop {
        if counter > 3 {
            break; // 達到條件，跳出迴圈
        }
        println!("Step {counter}");
        counter += 1;
    }

    let mut attempts = 0;
    let max_attempts = 5;

    let status = loop {
        attempts += 1;
        // 假設 check_system_ready() 是某個檢查函式
        if check_system_ready() {
            break "System ready"; // 成功，break 並回傳字串
        }
        if attempts >= max_attempts {
            break "Timeout reached"; // 失敗，break 並回傳另一個字串
        }
        std::thread::sleep(std::time::Duration::from_secs(1)); // 模擬等待
    };
    println!("Final status: {status}");

    /// While Loop
    let mut temperature = 20;
    while temperature < 25 {
        println!("Current temperature: {temperature}˚C");
        temperature += 1;
    }
    println!("It's warm enough!");

    /// For Loop
    let fruits = vec!["apple", "banana", "cherry"];
    // 'fruit' 會依序 " 借用" 'fruits' 中的每個元素
    for fruit in fruits {
        println!("I like {fruit}");
    }

    // (1..=3) 是一個包含 1, 2, 3 的範圍
    // .rev() 則是將範圍反轉
    for countdown in (1..=3).rev() {
        println!("{countdown}...");
    }
    println!("Go!");

    /// Loop Labels
    let matrix = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let mut found = false;
    'outer: for row in matrix {
        'inner: for item in row {
            if item == 5 {
                found = true;
                break 'outer; // 找到了！直接 break 'outer 迴圈
            }
        }
    }
    println!("Found 5: {found}");
}
