use std::rc::Rc;

fn main() {
    // 建立一個新的 Rc，計數器 = 1
    let data = Rc::new(String::from("共用資料"));
    println!("計數器: {}", Rc::strong_count(&data)); // 印出: 1
    {
        // 複製 Rc，計數器 = 2
        let data_clone_1 = Rc::clone(&data);
        println!("計數器: {}", Rc::strong_count(&data)); // 印出: 2
    } // data_clone_1 離開作用域，計數器 = 1
    println!("計數器: {}", Rc::strong_count(&data)); // 印出: 1
}
