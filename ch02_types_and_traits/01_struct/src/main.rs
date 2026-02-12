struct NightMarketOrder {
    food: String,
    quantity: u8,
    price: u32,
}

struct CashPayment;
struct CreditCardPayment;

// 定義一個「付款方式」的能力清單 (Trait)
trait Payment {
    fn process(&self, amount: u32);
}

// 現金付款的實作
impl Payment for CashPayment {
    fn process(&self, amount: u32) {
        println!("💵 收現金 {} 元，找零中...", amount);
    }
}
// 信用卡付款的實作
impl Payment for CreditCardPayment {
    fn process(&self, amount: u32) {
        println!("💳 刷卡 {} 元，請簽名", amount);
    }
}

fn main() {
    let my_order = NightMarketOrder {
        food: String::from("豆花"),
        quantity: 1,
        price: 30,
    };
    println!("我的{}！ {} 塊∼", my_order.food, my_order.price);

    let food = String::from("豆花");
    let quantity = 2;
    // 原本是 food: food, quantity: quantity
    // 簡寫為
    let order = NightMarketOrder {
        food,
        quantity,
        price: 60,
    };

    /// Struct update syntax
    let first_order = NightMarketOrder {
        food: String::from("臭豆腐"),
        quantity: 1,
        price: 60,
    };

    // 使用結構體更新語法，只更新 food 欄位
    let second_order = NightMarketOrder {
        food: String::from("鹽酥雞"),
        ..first_order
    };

    println!(
        "{} x{} = {} 元",
        second_order.food, second_order.quantity, second_order.price
    );
    println!(
        "{} x{} = {} 元",
        first_order.food, first_order.quantity, first_order.price
    );

    /// Tuple struct
    struct TablePosition(u8, u8); // (區域,桌號)
    let my_table = TablePosition(2, 15); //第 2 區 15 號桌
    // 透過索引存取欄位
    println!("我在第 {} 區 {} 號桌", my_table.0, my_table.1);

    /// Unit-like struct
    let cash = CashPayment;
    let card = CreditCardPayment;
    cash.process(65);
    card.process(120);
}
