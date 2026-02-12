fn calculate_mean(data: &Vec<f64>) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    data.iter().sum::<f64>() / (data.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_mean_basic() {
        // 1. 準備 (Arrange)
        let numbers = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        // 2. 執行 (Act)
        let result = calculate_mean(&numbers);
        // 3. 驗證 (Assert)
        assert_eq!(result, 3.0);
    }

    #[test]
    fn test_calculate_mean_empty() {
        // 1. 準備
        let empty_vec = vec![];
        // 2. 執行
        let result = calculate_mean(&empty_vec);
        // 3. 驗證
        assert_eq!(result, 0.0);
    }
}
