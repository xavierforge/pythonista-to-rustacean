#[derive(Debug)]
struct SecurePassword {
    value: String,
}

impl SecurePassword {
    // 建構子回傳 Result
    pub fn new(password: &str) -> Result<Self, &'static str> {
        if password.len() < 8 {
            // 驗證失敗，回傳中文 Err
            Err("密碼長度不足，至少需要 8 個字元。")
        } else {
            // 驗證成功
            Ok(Self {
                value: password.to_string(),
            })
        }
    }
}

fn main() {
    let pw_a = SecurePassword::new("a-strong-password");
    let pw_b = SecurePassword::new("12345"); // 嘗試建立一個無效的密碼
                                             // 處理 pw_a
    match pw_a {
        Ok(pw) => println!("成功建立安全密碼：{:?}", pw),
        Err(e) => eprintln!("建立密碼 A 失敗：{}", e), // 注意: eprintln!
    }
    // 處理 pw_b
    match pw_b {
        Ok(pw) => println!("成功建立安全密碼：{:?}", pw),
        Err(e) => eprintln!("建立密碼 B 失敗：{}", e), // 注意: eprintln!
    }
}
