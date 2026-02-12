use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // 1. 建立一個被 Mutex 保護、並被 Arc 共享的 Vec
    // shared_log 的型別是 Arc<Mutex<Vec<String>>>
    let shared_log = Arc::new(Mutex::new(vec![]));
    let mut handles = vec![];
    // 2. 建立 5 個執行緒
    for i in 0..5 {
        // 3. 複製 Arc ( 只增加引用計數，非常快)
        // 我們將這個複製的 Arc「move」到新執行緒中
        let log_clone = Arc::clone(&shared_log);
        let handle = thread::spawn(move || {
            // 4. 鎖定 Mutex，取得 MutexGuard
            // .lock() 會阻擋，直到取得鎖
            let mut log = log_clone.lock().unwrap();
            // 5. 修改資料 (log 是 MutexGuard<Vec<String>>)
            log.push(format!("執行緒 {} 登入", i));
            // 6. 'log' (MutexGuard) 在此離開作用域，鎖自動釋放
        });
        handles.push(handle);
    }
    // 7. 等待所有 5 個執行緒都完成
    for handle in handles {
        handle.join().unwrap();
    }
    // 8. 鎖定並印出最終日誌內容
    println!("--- 最終日誌 ---");
    let log = shared_log.lock().unwrap();
    for entry in log.iter() {
        println!("{}", entry);
    }
    println!("日誌總條數: {}", log.len()); // 應印出 5
}
