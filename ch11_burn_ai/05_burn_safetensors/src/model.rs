use burn::{
    nn::{Linear, LinearConfig},
    prelude::*,
};

#[derive(Module, Debug)]
pub struct FCN<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
}

impl<B: Backend> FCN<B> {
    /// 建立一個「空」的模型實例
    /// 結構必須與 PyTorch 版本匹配
    pub fn init(device: &B::Device) -> Self {
        // 匹配 PyTorch: self.fc1 = nn.Linear(10, 50)
        // (預設有 bias)
        let fc1 = LinearConfig::new(10, 50).init(device);

        // 匹配 PyTorch: self.fc2 = nn.Linear(50, 20, bias=False)
        // 必須明確指定 .with_bias(false)！
        let fc2 = LinearConfig::new(50, 20)
            .with_bias(false) // <--- 必須精確匹配 PyTorch 的設定
            .init(device);

        // 匹配 PyTorch: self.fc3 = nn.Linear(20, 5)
        // (預設有 bias)
        let fc3 = LinearConfig::new(20, 5).init(device);

        Self { fc1, fc2, fc3 }
    }

    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.fc1.forward(x);
        let x = self.fc2.forward(x);
        self.fc3.forward(x)
    }
}
