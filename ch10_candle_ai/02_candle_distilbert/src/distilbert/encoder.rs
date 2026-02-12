use candle_core::{Result, Tensor};
use candle_nn::VarBuilder;

use super::config::DistilBertConfig;
use super::layer::TransformerBlock;

pub struct Transformer {
    pub layers: Vec<TransformerBlock>,
}

impl Transformer {
    pub fn load(vb: VarBuilder, config: &DistilBertConfig) -> Result<Self> {
        let layers = (0..config.n_layers)
            .map(|index| TransformerBlock::load(vb.pp(&format!("layer.{index}")), config))
            .collect::<Result<Vec<_>>>()?;

        Ok(Transformer { layers })
    }

    pub fn forward(&self, hidden_states: &Tensor, attention_mask: &Tensor) -> Result<Tensor> {
        let mut hidden_states = hidden_states.clone();
        for layer_module in self.layers.iter() {
            hidden_states = layer_module.forward(&hidden_states, attention_mask)?;
        }

        Ok(hidden_states)
    }
}
