use std::sync::Arc;
use std::thread;

fn main() {
    // 1. 使用 Arc::new 建立，計數器 = 1
    let data = Arc::new(String::from("跨執行緒共用資料"));
    // 2. 使用 Arc::clone 複製指標，計數器 = 2
    let data_clone = Arc::clone(&data);
    let handle = thread::spawn(move || {
        // 3. data_clone 的所有權被移入新執行緒
        println!("子執行緒看到: {}", data_clone);
        // 4. 執行緒結束，data_clone 離開作用域，計數器 = 1
    });
    // 5. 主執行緒依然擁有 data
    println!("主執行緒看到: {}", data);
    handle.join().unwrap(); // 等待子執行緒結束
    // 6. 主執行緒結束，data 離開作用域，計數器 = 0，資料釋放
}
