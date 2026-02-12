// 假設我們有一個函式，回傳 Result
fn try_parse(input: &str) -> Result<i32, String> {
    println!("Try parsing...");
    input.parse::<i32>().map_err(|e| e.to_string())
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_parse_success() {
        // 1. 預期 Ok
        // 如果 try_parse 回傳 Err，.unwrap() 會 panic，測試失敗
        let value = try_parse("123").unwrap();
        assert_eq!(value, 123);
    }
    #[test]
    fn test_parse_failure() {
        // 2. 預期 Err
        // 我們改為檢查 .is_err() 是否為 true
        let result = try_parse("not-a-number");
        assert!(result.is_err());
        // 我們也可以進一步檢查錯誤的內容
        // assert_eq!(result.unwrap_err(), "...");
    }
}
