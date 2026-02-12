use std::cell::RefCell;
use std::rc::Rc;

// 被共享的狀態
struct Subject {
    value: i32,
}

// 為了方便，使用型別別名
type SharedSubject = Rc<RefCell<Subject>>;

// 觀察者，它「共享」著 Subject
struct Observer {
    id: i32,
    subject: SharedSubject,
}
impl Observer {
    fn read_value(&self) {
        // 使用 .borrow() 進行不可變借用
        println!(
            "Observer {} 看到 value: {}",
            self.id,
            self.subject.borrow().value
        );
    }
}
fn main() {
    // 建立一個可共享、可變動的 Subject
    let subject: SharedSubject = Rc::new(RefCell::new(Subject { value: 0 }));
    // 建立兩個觀察者，它們都共享同一個 subject
    let observer1 = Observer {
        id: 1,
        subject: Rc::clone(&subject),
    };
    let observer2 = Observer {
        id: 2,
        subject: Rc::clone(&subject),
    };
    observer1.read_value(); // 0
    observer2.read_value(); // 0
    // 現在，我們從外部修改這個共享的狀態
    {
        // 使用 .borrow_mut() 取得可變借用
        subject.borrow_mut().value = 10;
    } // RefMut<T> 在這裡離開作用域，釋放借用
    println!("--- 狀態已改變 ---");
    // 兩個觀察者都能讀取到最新的值
    observer1.read_value(); // 10
    observer2.read_value(); // 10
}
