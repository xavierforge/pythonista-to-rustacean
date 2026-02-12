fn main() {
    // v 現在在 Stack 上
    let a = 1;

    // b 是一個在 Stack 上的指標
    // 它指向的 1 這份資料，現在被移動到了 Heap 上
    let b = Box::new(a);
}
