// 結構體：教學地獄生存指南
struct CourseProgress<'a> {
    excuse: &'a str,    // 為什麼還沒完成專案的理由
    framework: &'a str, // 這週正在學的第三個框架
}

// 同樣地，如果 enum 需要持有參考，也必須標註：
enum OnboardingStep<'a> {
    WelcomeMessage(&'a str),
    TutorialVideo(&'a str),
}

// 必須宣告 <'a> 以匹配 CourseProgress<'a> 的型別定義，
// 無論內部的方法是否實際使用了該生命週期參數。
impl<'a> CourseProgress<'a> {
    // 省略規則自動處理了生命週期：
    // 編譯器會隱式地將回傳值 &str 的生命週期與 &self 綁定。
    fn procrastination(&self) -> &str {
        self.excuse
    }

    // 即便此方法不需要回傳參考，也未直接使用 'a，
    // 它依然必須定義在宣告了生命週期的 impl 區塊中。
    fn current_framework_count(&self) -> u32 {
        // 假設 'framework' 欄位是一個用逗號分隔的字串
        if self.framework.is_empty() {
            0
        } else {
            self.framework.split(',').count() as u32
        }
    }
}
fn main() {
    println!("Hello, world!");
}
