struct DataPipeline {
    data: Vec<f64>,
}
impl DataPipeline {
    // &self：唯讀借用，像儀器的「顯示螢幕」，安全地讀取狀態而不改變它。
    // 返回 Option 是因為平均值可能在資料為空時不存在，這是穩健的 API 設計。
    fn get_mean(&self) -> Option<f64> {
        if self.data.is_empty() {
            None
        } else {
            Some(self.data.iter().sum::<f64>() / self.data.len() as f64)
        }
    }
    // &mut self：可變借用，像儀器的「校準旋鈕」，獨佔地修改內部資料。
    // 注意，此方法會直接改變 data 欄位的內容。
    fn normalize_mut(&mut self) {
        if let Some(mean) = self.get_mean() {
            for value in &mut self.data {
                *value -= mean;
            }
        }
    }
    // self：取得所有權，像儀器的「產出報告」功能，消耗物件以產生最終結果。
    // 方法名中的 "into_" 是一個常見慣例，暗示此方法會進行所有權轉移。
    fn into_report(self) -> String {
        let mean = self.get_mean().unwrap_or(0.0);
        format!("Final dataset mean: {:.2}", mean)
    }
}

fn main() {
    let mut pipeline = DataPipeline {
        data: vec![1.0, 2.0, 3.0],
    };

    let mean = pipeline.get_mean().unwrap();
    println!("{}", mean);

    pipeline.normalize_mut();
    println!("{:?}", pipeline.data);

    let report = pipeline.into_report();
    println!("{}", report);
}
