fn main() {
    // 建立一個空字串
    let mut s = String::new();
    // 從字串字面值 (literal, 型別為 &str) 轉換
    let s1 = "hello".to_string();
    let s2 = String::from("world");

    let mut s = String::from("foo");
    s.push_str("bar"); // s 現在是 "foobar"
    s.push('!'); // s 現在是 "foobar!"

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    // s1 在這裡被「移動」了，s1 的所有權轉移給了 s3
    let s3 = s1 + &s2;
    // println!("{}", s1); // <-- 這行程式碼會編譯失敗！
    println!("{}", s2); // s2 只是被借用，依然有效
    println!("{}", s3); // s3 是新的擁有者

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    // s1, s2, s3 在這裡都只是被借用，之後仍然可用
    let s = format!("{}-{}-{}", s1, s2, s3);
    
}
