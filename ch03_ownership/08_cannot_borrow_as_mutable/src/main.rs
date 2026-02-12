struct Counter {
    value: i32,
}
impl Counter {
    // 回傳一個參考，讓回傳值持續借用 self
    fn report(&self) -> &i32 {
        &self.value
    }
    // 一個可變的方法，用來修改計數
    fn increment(&mut self) {
        self.value += 1;
    }
}
fn main() {
    /// Bad
    let mut counter = Counter { value: 0 };
    // 我們先讀取一次計數，first_report 現在是一個 &i32 參考
    // counter 上的不可變借用會持續到 first_report 被最後一次使用
    let first_report = counter.report();
    // 接著，我們想修改計數器
    // counter.increment(); // 💥 錯誤！
    // first_report 在這裡被使用，所以不可變借用必須持續到此行
    println!("第一次的報告值：{}", first_report);

    /// Fixed
    let mut counter = Counter { value: 0 };
    // 我們先讀取一次，但這次不把參考存起來
    // 而是直接在 println! 中使用它
    println!("第一次的報告值：{}", counter.report());
    // counter.report() 建立的不可變借用，其生命週期只在這一行內，用完即逝
    // 現在 counter 沒有任何借用，可以安全地進行可變操作
    counter.increment(); // OK!
    println!("遞增後的值：{}", counter.report());
}
