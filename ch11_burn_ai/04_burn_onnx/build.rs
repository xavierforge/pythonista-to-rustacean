// build.rs
use burn_import::onnx::ModelGen;

fn main() {
    // 1. 實例化 ONNX 程式碼生成器
    ModelGen::new()
        // 2. 指定輸入的 .onnx 藍圖路徑 (相對於專案根目錄)
        .input("resnet18_Opset18_torch_hub.onnx")
        // 3. 指定生成的 .rs 檔案要放在「輸出目錄」的哪個子資料夾
        .out_dir("onnx_infer/")
        // 4. 執行翻譯！
        .run_from_script();
}
