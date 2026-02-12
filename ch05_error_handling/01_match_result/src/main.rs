use std::num::IntErrorKind;

fn main() {
    let input_str = "42";
    let number_result = input_str.parse::<i32>();

    let number = match number_result {
        Ok(num) => {
            println!("解析成功: {}", num);
            num // 回傳 num
        }
        Err(error) => {
            // error 變數的型別是 std::num::ParseIntError
            panic!("解析字串失敗: {:?}", error);
        }
    };

    println!("結果是： {}", number);

    // 假設這是一個可選的設定值，為空是可接受的
    let input_str = "";
    let number_result = input_str.parse::<i32>();
    let number = match number_result {
        Ok(num) => num, // 成功，直接回傳
        Err(error) => match error.kind() {
            // 失敗, 呼叫 .kind() 檢查錯誤種類
            IntErrorKind::Empty => {
                // 如果是「空字串」
                println!("輸入為空，使用預設值 0。");
                0 // 回傳預設值
            }
            other_kind => {
                // 其他所有錯誤 ( 例如：格式錯誤 "abc", 數字太大)
                panic!("因 {:?} 導致解析字串失敗", other_kind);
            }
        },
    };
    println!("最終數字為: {}", number);
}
