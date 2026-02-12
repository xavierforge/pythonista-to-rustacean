fn maybe_num() -> Option<i32> {
    // ...
    Some(5) // 假設回傳 Some(5)
}

fn main() {
    let plus_one = match maybe_num() {
        Some(num) => Some(num + 1), // 轉換 Some(5) -> Some(6)
        None => None,               // 保持 None
    };

    // .map() 的閉包只會在 Some(5) 時執行
    let plus_one: Option<i32> = maybe_num().map(|num| num + 1);

    println!("{:?}", plus_one);

    let a = Some(10);
    let b = Some(5);
    // 10 == 10，回傳 true，a 保持 Some(10)
    let a_filtered = a.filter(|num| *num == 10); // 結果是 Some(10)
    // 5 != 10，回傳 false，b 變成 None
    let b_filtered = b.filter(|num| *num == 10); // 結果是 None
    println!("{:?}", a_filtered);
    println!("{:?}", b_filtered);

    let a: Option<i32> = None;
    let b = Some(10);
    // a 是 None，執行閉包，回傳 Some(0)
    let a_with_fallback = a.or_else(|| Some(0)); // 結果是 Some(0)
    // b 是 Some(10)，不執行閉包，直接回傳 Some(10)
    let b_with_fallback = b.or_else(|| Some(0)); // 結果是 Some(10)
    println!("{:?}", a_with_fallback);
    println!("{:?}", b_with_fallback);

    let a: Option<i32> = None;
    let b = Some(10);
    // a 是 None，執行閉包，回傳預設值 0
    let value_a = a.unwrap_or_else(|| 0); // value_a 是 i32 型別的 0
    // b 是 Some(10)，不執行閉包，解開並回傳 10
    let value_b = b.unwrap_or_else(|| 0); // value_b 是 i32 型別的 10
    println!("{:?}", value_a);
    println!("{:?}", value_b);
}
