use pyo3::prelude::*;

#[pymodule]
mod inheritance_example {
    use super::*;

    // 1. 在父類別 Food 加上 subclass 屬性，
    //    告訴 PyO3 它未來可能會被繼承。
    #[pyclass(subclass)]
    struct Food {
        name: String,
    }

    #[pymethods]
    impl Food {
        #[new]
        fn new(name: String) -> Self {
            Food { name }
        }

        fn consume(&self) {
            println!("Eating {}!", self.name)
        }
    }

    // 2. 在子類別 Pizza 使用 extends=Food 宣告繼承關係
    #[pyclass(subclass, extends=Food)]
    struct Pizza {
        size: String,
    }

    #[pymethods]
    impl Pizza {
        // 3. 子類別的建構子，回傳 PyClassInitializer 這份「說明書」
        #[new]
        fn new(name: String, size: String) -> PyClassInitializer<Self> {
            // 先備好父類別這個零件
            let food = Food::new(name);
            // 再備好子類別自己的零件
            let pizza = Pizza { size };
            // 用 PyClassInitializer 將零件打包回傳，交給 PyO3 組裝
            PyClassInitializer::from(food).add_subclass(pizza)
        }

        fn description(self_: PyRef<'_, Self>) -> String {
            // 透過 as_super() 取得父類別的參考
            let food_part = self_.as_super();
            // 現在，我們既可以存取父類別的 name，也可以存取子類別自己的 size
            format!("This is a {}-inch {} pizza!", self_.size, food_part.name)
        }

        // 在子類別中，定義同名方法來「覆寫」
        fn consume(self_: PyRef<'_, Self>) {
            // 這是子類別自己新增的邏輯
            println!("Let's get a drink before eating...");

            // 透過 as_super() 呼叫父類別的 consume
            self_.as_super().consume();
        }
    }

    // 定義另一個子類別 Pizza2，展示另一種寫法
    #[pyclass(extends=Food)]
    struct Pizza2 {
        size: String,
    }

    #[pymethods]
    impl Pizza2 {
        // Pizza2 的建構子（方法二）
        // PyO3 為 (子類別, 父類別) 元組實作了 Into<PyClassInitializer>
        // 所以可以直接回傳元組，會自動轉換為 PyClassInitializer
        #[new]
        fn new(name: String, size: String) -> (Self, Food) {
            // 回傳 (子類別實例, 父類別實例) 元組
            // PyO3 會自動將此元組轉換為正確的繼承結構
            (Self { size }, Food::new(name))
        }
    }

    #[pyclass(extends=Pizza)]
    struct MargheritaPizza {
        has_basil: bool,
    }

    #[pymethods]
    impl MargheritaPizza {
        #[new]
        fn new(name: String, size: String, has_basil: bool) -> PyClassInitializer<Self> {
            // 1. 先建立上一層的「誕生說明書」（Pizza，它內部會處理好 Food）
            let pizza = Pizza::new(name, size);
            // 2. 再建立自己的物件
            let margherita = Self { has_basil };
            // 3. 把自己加到繼承鏈的頂端，形成一份更完整的說明書
            PyClassInitializer::from(pizza).add_subclass(margherita)
        }
    }
}
