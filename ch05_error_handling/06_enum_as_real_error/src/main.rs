use std::error::Error;
use std::fmt; // 引入 Error 特徵

// 1. 實作 Debug ( 之前已做過)
#[derive(Debug)]
enum PasswordError {
    TooShort(usize), // <-- 變更：讓 enum 攜帶錯誤的長度
    MissingNumber,
}

// 2. 實作 Display (給使用者看)
impl fmt::Display for PasswordError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // 根據不同的錯誤變體，撰寫友善的錯誤訊息
        match self {
            PasswordError::TooShort(len) => {
                write!(f, "密碼長度 ({}) 太短，至少需要 8 個字元。", len)
            }
            PasswordError::MissingNumber => write!(f, "密碼必須包含至少一個數字。"),
        }
    }
}
// 3. 實作 Error (給 Rust 生態系用)
// 對於簡單的 enum，內容通常是空的
impl Error for PasswordError {}

// --- 更新 SecurePassword 的實作 ---
#[derive(Debug)]
struct SecurePassword {
    value: String,
}

impl SecurePassword {
    pub fn new(password: &str) -> Result<Self, PasswordError> {
        if password.len() < 8 {
            // <-- 變更：傳入當前不正確的長度
            Err(PasswordError::TooShort(password.len()))
        } else if !password.chars().any(char::is_numeric) {
            Err(PasswordError::MissingNumber)
        } else {
            Ok(Self {
                value: password.to_string(),
            })
        }
    }
}

// --- 更新 main 函式 ---
fn main() {
    let pw_b = SecurePassword::new("12345"); // 這個會觸發 TooShort 錯誤
    match pw_b {
        Ok(pw) => println!("成功建立安全密碼：{:?}", pw),
        Err(e) => {
            // 現在 e 可以直接用 {} 印出了
            eprintln!("操作失敗：{}", e);
        }
    }
}
