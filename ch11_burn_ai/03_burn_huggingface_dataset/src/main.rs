use burn::data::dataset::HuggingfaceDatasetLoader;
use burn::data::dataset::SqliteDataset;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct BoolqItem {
    question: String,
    answer: bool,
    passage: String,
}

fn main() {
    let dataset: SqliteDataset<BoolqItem> = HuggingfaceDatasetLoader::new("google/boolq")
        .dataset("train")
        .unwrap();
    println!("{:?}", dataset);
}
