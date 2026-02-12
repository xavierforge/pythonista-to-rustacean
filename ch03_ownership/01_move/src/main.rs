// 定義飲料甜度
enum Sugar {
    Regular,
    TainanStyle, // 台南甜度 ( 帶著在地人情味的甜)
}

// 此函式會取得傳入參數的所有權
fn display_sugar(sugar: Sugar) {
    match sugar {
        Sugar::Regular => println!("Regular sweet"),
        Sugar::TainanStyle => println!("Tainan sweet"),
    }
} // sugar 在此離開作用域，其擁有的值被 drop

fn main() {
    let my_drink = Sugar::TainanStyle; // my_drink 成為擁有者
    // 第一次呼叫：
    display_sugar(my_drink); // 所有權從 my_drink「移動」至 sugar，my_drink 失效
    // 第二次呼叫：
    // display_sugar(my_drink); // 錯誤：嘗試使用一個已失效的值
}
