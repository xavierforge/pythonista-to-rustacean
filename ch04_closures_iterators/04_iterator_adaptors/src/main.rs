fn main() {
    let v = vec![1, 2, 3, 4];
    // 範例 a: 先 filter 再 map
    let a: Vec<_> = v
        .iter()
        .filter(|x| *x % 2 == 0) // (1) x 的型別是 &&i32
        .map(|x| x * 2) // (2) x 的型別是 &i32
        .collect();
    // 範例 b: 先 map 再 filter
    let b: Vec<_> = v
        .iter()
        .map(|x| x * 2) // (3) x 的型別是 &i32
        .filter(|x| x % 2 == 0) // (4) x 的型別是 &i32
        .collect();
    println!("a: {:?}, b: {:?}", a, b);
    // a: [4, 8]
    // b: [2, 4, 6, 8]
}
