use crossbeam_channel::unbounded;
use std::thread;
fn main() {
    // 1. 建立一個 MPMC 通道
    let (tx1, rx1) = unbounded();

    // 2. 複製發送端 (Multiple Producer)
    let tx2 = tx1.clone();

    // 3. 複製接收端 (Multiple Consumer)
    let rx2 = rx1.clone();

    // 4. 建立多個發送者
    thread::spawn(move || {
        tx1.send("來自發送者 1").unwrap();
    });
    thread::spawn(move || {
        tx2.send("來自發送者 2").unwrap();
    });
    // 5. 建立多個接收者
    let handle1 = thread::spawn(move || {
        // rx1 和 rx2 會競爭訊息
        println!("接收者 1 收到: {}", rx1.recv().unwrap());
    });
    let handle2 = thread::spawn(move || {
        println!("接收者 2 收到: {}", rx2.recv().unwrap());
    });
    handle1.join().unwrap();
    handle2.join().unwrap();
}
