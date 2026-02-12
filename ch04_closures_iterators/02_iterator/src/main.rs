fn main() {
    let numbers = vec![1, 2, 3, 4, 5];
    let mut plus_one = vec![];

    // 透過 `&numbers` 取得不可變參考來遍歷
    for num in &numbers {
        plus_one.push(num + 1);
    }

    // `numbers` 仍然可用
    println!("{:?}", numbers); // [1, 2, 3, 4, 5]

    let numbers = vec![1, 2, 3, 4, 5];
    let plus_one: Vec<_> = numbers.iter().map(|num| num + 1).collect();
    // `numbers` 仍然可用
    println!("{:?}", numbers); // [1, 2, 3, 4, 5]
}
