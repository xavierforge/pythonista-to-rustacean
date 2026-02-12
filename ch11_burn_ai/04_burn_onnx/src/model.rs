// src/model.rs

pub mod my_resnet {
    // 透過 include! 巨集，將建置時期生成的 .rs 檔案內容
    // 在編譯時「貼上」到這個模組中。
    include!(concat!(
        env!("OUT_DIR"),
        "/onnx_infer/resnet18_Opset18_torch_hub.rs"
    ));
}
