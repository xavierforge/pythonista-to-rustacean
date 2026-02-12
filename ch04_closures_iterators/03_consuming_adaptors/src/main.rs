fn main() {
    let numbers = vec![1, 2, 3, 4, 5];
    // numbers.iter() 建立一個迭代器
    // .sum() 會取得該迭代器的所有權，並消耗它
    let total: i32 = numbers.iter().sum(); // .sum() 內部會不斷呼叫 .next() 並加總
    println!("Total: {}", total); // Total: 15 ( 註：1+2+3+4+5 = 15)
    // 此時 .iter() 產生的那個迭代器已經被 .sum() 消耗掉了
}
