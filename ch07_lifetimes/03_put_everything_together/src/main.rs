use std::fmt::Display;
// 綜合：比較筆記並顯示購買的第幾個課程
fn longest_note_with_purchase_count<'a, T>(
    note1: &'a str,
    note2: &'a str,
    total_courses: T, // 購物車裡的課程數量
) -> &'a str
where
    T: Display, // T 必須實作 Display Trait
{
    println!("已購買但未完成的課程數：{}", total_courses);
    if note1.len() > note2.len() {
        note1
    } else {
        note2
    }
}

fn main() {
    println!("Hello, world!");
}
