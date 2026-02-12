// 如果沒有 #[derive(Debug)]，下一行的 println! 會編譯失敗
#[derive(Debug)]
struct NightMarketOrder {
    food: String,
    quantity: u8,
}

// 像 u8, u32, bool 這種簡單型別都內建了 Copy
// 但我們的自訂型別需要手動加上
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TablePosition(u8, u8);

fn main() {
    let order = NightMarketOrder {
        food: String::from("豆花"),
        quantity: 1,
    };

    // {:#?} 則是更美觀的 "pretty-print"
    println!("{:#?}", order);

    let table1 = TablePosition(1, 5);
    let table2 = table1; // 這裡是「複製」，不是「搬移」
                         // 因為 TablePosition 有 Copy，table1 依然可用
    println!("{:?}", table1); // 印出: TablePosition(1, 5)
    println!("{:?}", table2); // 印出: TablePosition(1, 5)

    let table1 = TablePosition(1, 5);
    let table2 = TablePosition(1, 5);
    let table3 = TablePosition(2, 1);
    // 如果沒有 #[derive(PartialEq)]，底下會編譯失敗
    println!("table1 == table2: {}", table1 == table2); // true
    println!("table1 != table3: {}", table1 != table3); // true
}
