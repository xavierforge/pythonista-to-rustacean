use std::sync::mpsc;
use std::thread;

fn main() {
    // 建立一個通道 (tx = transmitter, rx = receiver)
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("來自子執行緒的訊息");
        println!("子執行緒：準備發送...");
        // (1) .send() 會取得 val 的所有權
        tx.send(val).unwrap();
        // (2) 下面這行無法編譯！
        // println!(" 子執行緒：val is {}", val);
    });

    // (3) .recv() 會阻擋主執行緒，直到有訊息進來
    let received = rx.recv().unwrap();
    println!("主執行緒：收到訊息: {}", received);
}
