use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("子執行緒：計數 {} ！ ", i);
            thread::sleep(Duration::from_millis(5));
        }
    });

    // handle.join().unwrap(); // 立刻阻擋，等同於序列執行

    // 在這裡，main 執行緒會繼續往下跑
    println!("主執行緒的訊息。");

    // 主執行緒也可以做自己的工作
    for i in 'a'..='b' {
        println!("主執行緒：字母 {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    // 呼叫 .join() 來等待子執行緒結束
    // .unwrap() 是用於處理 join 可能回傳的 Err ( 如果子執行緒 panic)
    handle.join().unwrap();
    println!("主執行緒：子執行緒已結束。");
}
