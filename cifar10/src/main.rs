#![recursion_limit = "256"]
mod data;
mod dataset;
mod inference;
mod model;
mod training;

use crate::{model::ModelConfig, training::TrainingConfig};
use burn::{
    backend::{Autodiff, Wgpu},
    optim::AdamConfig,
};

fn main() {
    type Backend = Wgpu<f32, i32>;

    let device = burn::backend::wgpu::WgpuDevice::default();
    let artifact_dir = format!(".{}cifar10", std::path::MAIN_SEPARATOR_STR);

    type AutodiffBackend = Autodiff<Backend>;
    crate::training::train::<AutodiffBackend>(
        &artifact_dir,
        TrainingConfig::new(ModelConfig::new(10), AdamConfig::new()),
        device.clone(),
    );

    // Infer the model
    use burn::data::dataset::Dataset;
    inference::infer::<Backend>(
        &artifact_dir,
        device,
        burn::data::dataset::vision::MnistDataset::test()
            .get(42)
            .unwrap(),
    );
}
