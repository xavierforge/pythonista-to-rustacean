use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HiddenAct {
    Gelu,
    Relu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PositionEmbeddingType {
    #[default]
    Absolute,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DistilBertConfig {
    pub activation: HiddenAct,
    pub dim: usize,
    pub hidden_dim: usize,
    pub initializer_range: f64,
    pub max_position_embeddings: usize,
    pub model_type: Option<String>,
    pub n_heads: usize,
    pub n_layers: usize,
    pub pad_token_id: usize,
    pub vocab_size: usize,
    #[serde(default)]
    pub position_embedding_type: PositionEmbeddingType,
    #[serde(default)]
    pub use_cache: bool,
}

impl Default for DistilBertConfig {
    fn default() -> Self {
        Self {
            activation: HiddenAct::Gelu,
            dim: 768,
            hidden_dim: 3072, // 4 * 768
            initializer_range: 0.02,
            max_position_embeddings: 512,
            model_type: Some("distilbert".to_string()),
            n_heads: 12,
            // PyTorch 用 6，但 candle_transformers 用 12
            // 這裡先放 6，晚點改 12 看看差別
            n_layers: 6,
            pad_token_id: 0,
            vocab_size: 30522,
            // 以下是 Rust 專有的
            position_embedding_type: PositionEmbeddingType::Absolute,
            use_cache: true,
        }
    }
}
