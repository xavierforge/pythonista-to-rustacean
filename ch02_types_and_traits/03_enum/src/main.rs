enum NightMarketFoodSimple {
    StinkyTofu,    // 臭豆腐
    OysterOmelet,  // 蚵仔煎
    ChickenCutlet, // 雞排
    WheelPie,      // 車輪餅
}

enum SpiceLevel {
    NoSpice,
    Medium,
    ExtraHot,
}

// Enum 變體可以攜帶不同資料
enum NightMarketFood {
    StinkyTofu(u32, SpiceLevel), // 價格 + 辣度
    OysterOmelet(u32, bool),     // 價格 + 是否加蛋
    ChickenCutlet(u32, bool),    // 價格 + 是否切塊
    WheelCake(u32, String),      // 價格 + 口味
}

fn order_food(food: NightMarketFood) {
    match food {
        NightMarketFood::StinkyTofu(price, spice) => {
            println!("臭豆腐 {price} 元！");
            match spice {
                SpiceLevel::NoSpice => println!("不要辣"),
                SpiceLevel::Medium => println!("中辣"),
                SpiceLevel::ExtraHot => println!("變態辣！小心！"),
            }
        }
        NightMarketFood::OysterOmelet(price, add_egg) => {
            if add_egg {
                println!("蚵仔煎加蛋 {price} 元！");
            } else {
                println!("蚵仔煎不加蛋 {price} 元！");
            }
        }
        NightMarketFood::ChickenCutlet(price, cut) => {
            if cut {
                println!("雞排切塊 {price} 元！");
            } else {
                println!("雞排不切 {price} 元！");
            }
        }
        NightMarketFood::WheelCake(price, flavor) => {
            println!("車輪餅 {flavor} 口味 {price} 元！");
        }
    }
}

fn main() {
    /// Enum
    let my_order = NightMarketFood::StinkyTofu(60, SpiceLevel::Medium);
    let friend_order = NightMarketFood::WheelCake(25, String::from("紅豆"));

    order_food(friend_order);

    /// Option
    let table_number: Option<u32> = Some(8);
    // let table_number: Option<u32> = None; // 還在等位子
    match table_number {
        Some(num) => println!("請到 {num} 號桌！"),
        None => println!("請稍等，正在安排座位！"),
    }

    let table_number: Option<u32> = None;
    if let Some(num) = table_number {
        println!("請到 {num} 號桌！");
    } else {
        println!("請稍等，正在安排座位！");
    }
}
