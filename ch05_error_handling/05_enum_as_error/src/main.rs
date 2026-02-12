// 1. 定義一個具體的錯誤 enum
#[derive(Debug)] // 加上 Debug 以便印出或除錯
enum PasswordError {
    TooShort,
    MissingNumber,
}

#[derive(Debug)]
struct SecurePassword {
    value: String,
}

impl SecurePassword {
    // 2. 將回傳型別從 &str 改為我们自訂的 enum
    pub fn new(password: &str) -> Result<Self, PasswordError> {
        if password.len() < 8 {
            // 3. 回傳具體的 enum 變體
            Err(PasswordError::TooShort)
        } else if !password.chars().any(char::is_numeric) {
            // 3. 回傳具體的 enum 變體
            Err(PasswordError::MissingNumber)
        } else {
            Ok(Self {
                value: password.to_string(),
            })
        }
    }
}

fn main() {
    // 嘗試建立一個長度足夠，但沒有數字的密碼
    let pw_b = SecurePassword::new("abcdefghi");
    // 呼叫者現在可以精確地 match 錯誤了
    match pw_b {
        Ok(pw) => println!("成功建立安全密碼：{:?}", pw),
        Err(e) => match e {
            // 針對 PasswordError 進行巢狀 match
            PasswordError::TooShort => eprintln!("錯誤：密碼長度不足。"),
            PasswordError::MissingNumber => eprintln!("錯誤：密碼必須包含至少一個數字。"),
        },
    }
}
