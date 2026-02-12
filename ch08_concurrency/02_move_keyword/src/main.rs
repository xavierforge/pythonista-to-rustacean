use std::thread;
fn main() {
    let v = vec![10, 20, 30];

    // 在閉包前加上 'move'
    let handle = thread::spawn(move || {
        // 現在閉包「擁有」 v
        println!("子執行緒取得所有權的向量：{:?}", v);
    });

    // 'v' 的所有權已經被轉移到 new thread
    // 下面這行會編譯失敗，因為 v 已不在 main 執行緒的作用域中
    // drop(v);
    handle.join().unwrap();
}
