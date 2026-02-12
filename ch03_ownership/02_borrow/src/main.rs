enum Sugar {
    Regular,
    TainanStyle,
}

// 此函式 "借用" 一個 Sugar 的不可變參考
fn display_sugar(sugar: &Sugar) {
    match sugar {
        Sugar::Regular => println!("Regular sweet"),
        Sugar::TainanStyle => println!("Tainan sweet"),
    }
} // sugar 參考在此離開作用域，但 my_drink 的所有權不受影響

fn add_a_little_sugar(sweetness: &mut u32) {
    *sweetness += 10;
}

fn main() {
    let my_drink = Sugar::TainanStyle; // my_drink 是擁有者
    display_sugar(&my_drink); // 我們 "借出" my_drink 的參考
    display_sugar(&my_drink); // 成功！所有權未移動，可以再次借出

    let mut sugar_level: u32 = 20; // 擁有者變數必須是 mut
    add_a_little_sugar(&mut sugar_level);
    println!("New sugar level: {}", sugar_level); // 輸出 30

    let mut x = 10;
    let y = &mut x; // -- 可變借用 y 的生命週期開始
    *y += 1;
    println!("y has been used, its value is: {}", y); // -- y 在此處最後一次被使用，其生命週期結束
    // 因為 y 的生命週期已結束，所以我們可以安全地建立新的借用
    let z = &x;
    println!("x is now readable again: {}", z);
}
