fn main() {
    let chars: [char; 6] = ['a', 'b', 'c', 'd', 'e', 'f'];

    // 切出索引 1 到 5 ( 不含 5)，得到 ['b', 'c', 'd', 'e']
    let slice: &[char] = &chars[1..5];

    // 從切片中再切出子切片，索引 1 到 3 ( 不含 3)，得到 ['c', 'd']
    let sub_slice: &[char] = &slice[1..3];
    println!("{:?}", slice);
    println!("{:?}", sub_slice);
}
