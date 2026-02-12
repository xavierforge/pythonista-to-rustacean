fn main() {
    /// Bad
    let tasks = [
        String::from("打開冰箱"),
        String::from("放進大象"),
        String::from("關上冰箱"),
    ];
    println!("開始處理任務...");
    // `tasks` 陣列的所有權被移動到 for 迴圈中。
    // 迴圈會開始迭代陣列中的每一個元素。
    for task in tasks {
        // 在每一次迭代中：
        // 1. `tasks` 陣列中的一個 String 元素的所有權，被移動到 `task` 變數中。
        println!("- {}", task);
        // 2. 當 `task` 變數離開這個迭代的作用域時，
        // 它所擁有的 String 就會在這裡被丟棄 (drop)，其記憶體會被釋放。
    } // <-- `task` 在此被 drop
      // 此時，不僅 `tasks` 陣列本身的所有權已經被消耗，
      // 其內部的三個 String 元素也都在上面的迴圈中被依序 drop 完畢了。
      // 迴圈結束後，想再次使用 tasks
      // println!(" 總共有 {} 個任務。", tasks.len()); // 💥 錯誤！ `tasks` 已失效

    /// Fixed
    let tasks = [
        String::from("打開冰箱"),
        String::from("放進大象"),
        String::from("關上冰箱"),
    ];
    println!("開始處理任務...");
    // 透過 & 借用 tasks，觸發 .iter() 模式
    for task in &tasks {
        println!("- {}", task);
    }
    // `tasks` 依然有效，因為我們只借用了它
    println!("總共有 {} 個任務。", tasks.len()); // OK!
}
