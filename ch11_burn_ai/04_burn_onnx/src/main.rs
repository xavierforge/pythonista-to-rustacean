// src/main.rs

// 1. 宣告我們剛剛建立的 `model.rs` 檔案為一個模組
pub mod model;

use burn::backend::Wgpu;
use burn::tensor::Tensor;

// 2. 引入由 burn-import 自動生成的 `Model` 結構體
//    路徑是： `檔案模組::自訂模組::Model`
use model::my_resnet::Model;

// 由於我們只是推論，不需要自動微分，
// 這裡使用 Wgpu<f32> 而非 Autodiff<Wgpu<f32>>
type MyBackend = Wgpu<f32>;

fn main() {
    // 3. 建立 WGPU 裝置
    let device = Default::default();

    // 4. 實例化模型。
    //    ::default() 是一個輔助函數，它會自動
    //    從 OUT_DIR 中尋找由 build.rs 生成的權重檔 (.mpk) 並載入。
    let model: Model<MyBackend> = Model::default();

    // 5. 建立符合 ResNet-18 的輸入張量
    //    格式為 NCHW = [batch, channel, height, width]
    //    這裡用全 0 當示範，實務上請放入前處理後的影像資料
    let input = Tensor::<MyBackend, 4>::zeros([1, 3, 224, 224], &device);

    // 6. 執行推論！
    let output = model.forward(input);

    // 7. 印出輸出張量的形狀
    println!("模型成功執行，輸出 shape: {:?}", output.shape());
}
