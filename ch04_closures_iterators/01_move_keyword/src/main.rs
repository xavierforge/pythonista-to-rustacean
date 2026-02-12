use std::thread;

fn main() {
    let list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", list);
    // 建立一個新執行緒
    thread::spawn(move || println!("From thread: {:?}", list))
        .join()
        .unwrap();
}
