// 假設我們有一個函式，在輸入 0 時會 panic
fn divide_by(val: i32) {
    if val == 0 {
        panic!("Cannot divide by zero!");
    }
    // ...
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic]
    fn test_divide_by_zero_panics() {
        divide_by(0);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn test_divide_by_zero_panics_with_message() {
        divide_by(0);
    }
}
