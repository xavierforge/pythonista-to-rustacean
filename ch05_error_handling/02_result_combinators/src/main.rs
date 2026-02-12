use std::num::IntErrorKind;

use regex::Regex;

fn main() {
    let input_str = "";
    let number = input_str.parse::<i32>().unwrap_or_else(|error| {
        // 這個閉包只會在 .parse() 回傳 Err 時執行
        // 'error' 參數就是 Err 裡面的 std::num::ParseIntError
        match error.kind() {
            IntErrorKind::Empty => {
                println!("輸入為空，使用預設值 0。");
                0 // 回傳這個 0 作為 'number' 變數的值
            }
            other_kind => {
                // 其他錯誤，依然 panic!
                panic!("因 {:?} 導致解析字串失敗", other_kind);
            }
        }
    });
    println!("最終數字為: {}", number);

    // 範例 1: 使用 unwrap ( 較不推薦)
    // 假設我們在測試一個固定會成功的函式
    fn get_hardcoded_answer() -> Result<i32, String> {
        Ok(42)
    }
    let answer = get_hardcoded_answer().unwrap(); // 快速取出 42

    // 範例 2: 使用 expect ( 強烈推薦)
    // 我們 100% 確定這個寫死的正則表達式是有效的
    // 如果它無效 ( 例如打錯字)，這代表程式設計師的錯誤，應立即 panic!
    let date_regex = Regex::new(r"^\d{4}-\d{2}-\d{2}$")
        .expect("Hardcoded regex pattern is guaranteed to be valid");
    println!("Regex compiled successfully: {:?}", date_regex);
}
