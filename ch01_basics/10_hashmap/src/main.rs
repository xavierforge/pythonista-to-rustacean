use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    // 插入鍵值對
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // 讀取值
    // .get() 會回傳一個 Option<&V>
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);

    match score {
        Some(s) => println!("Score for Blue: {}", s),
        None => println!("Team Blue not found."),
    }

    // 迭代
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        // 這一行是精華
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{:?}", map); // {"world": 2, "hello": 1, "wonderful": 1}
}
