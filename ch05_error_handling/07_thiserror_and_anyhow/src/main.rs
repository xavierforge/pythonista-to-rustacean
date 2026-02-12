// 1. 引入 thiserror::Error
use thiserror::Error;

// 2. 加上 #[derive(Error, Debug)]
#[derive(Error, Debug)]

enum PasswordError {
    // 3. 使用 #[error("...")] 來定義 Display 實作
    #[error("密碼長度 ({0}) 太短，至少需要 8 個字元。")]
    TooShort(usize),
    #[error("密碼必須包含至少一個數字。")]
    MissingNumber,
}

#[derive(Debug)]
struct SecurePassword {
    value: String,
}
impl SecurePassword {
    pub fn new(password: &str) -> Result<Self, PasswordError> {
        if password.len() < 8 {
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

#[derive(Error, Debug)]
enum RegistrationError {
    // #[from] 會自動產生 From<PasswordError>
    // 這使得 ? 運算子可以自動轉換錯誤
    #[error("提供的密碼無效：{0}")]
    InvalidPassword(#[from] PasswordError),
    // 同樣地，自動從 std::io::Error 轉換
    #[error("無法讀取使用者條款檔案：{0}")]
    TermsReadError(#[from] std::io::Error),
    // 一個不包含 #[from] 的自訂變體
    #[error("使用者名稱 '{username}' 已被使用")]
    UsernameTaken { username: String },
}

#[derive(Debug)]
struct User {
    username: String,
    password: SecurePassword,
}

// 我們的函式現在可以回傳 RegistrationError
fn register_user(username: &str, pw_str: &str) -> Result<User, RegistrationError> {
    // 1. 呼叫 read_to_string，它回傳 Result<String, io::Error>
    // 如果失敗，? 會自動將 io::Error 轉換為 RegistrationError::TermsReadError
    let _terms = std::fs::read_to_string("terms.txt")?;
    // 2. 呼叫 SecurePassword::new，它回傳 Result<Self, PasswordError>
    // 如果失敗，? 會自動將 PasswordError 轉換為 RegistrationError::InvalidPassword
    let password = SecurePassword::new(pw_str)?;
    // 3. 檢查資料庫 ( 假設 "admin" 已被佔用)
    if username == "admin" {
        return Err(RegistrationError::UsernameTaken {
            username: username.to_string(),
        });
    }
    Ok(User {
        username: username.to_string(),
        password,
    })
}

fn main() {
    let pw_b = SecurePassword::new("12345"); // 這個會觸發 TooShort 錯誤
    match pw_b {
        Ok(pw) => println!("成功建立安全密碼：{:?}", pw),
        Err(e) => {
            eprintln!("操作失敗：{}", e);
        }
    }

    let user = register_user("", "");
    match user {
        Ok(user) => println!("{:?}", user),
        Err(e) => {
            eprint!("失敗啦：{}", e)
        }
    }
}
