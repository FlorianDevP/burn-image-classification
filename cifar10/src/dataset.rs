use serde::{Deserialize, Serialize};

use burn::data::dataset::{
    Dataset, InMemDataset,
    transform::{Mapper, MapperDataset},
};

const WIDTH: usize = 28;
const HEIGHT: usize = 28;

pub struct CifarTenItem {
    /// Image as a 2D array of floats.
    pub image: [[f32; WIDTH]; HEIGHT],

    /// Label of the image.
    pub label: u8,
}

#[derive(Deserialize, Debug, Clone)]
struct CifarTenItemRaw {
    pub image_bytes: Vec<u8>,
    pub label: u8,
}

struct BytesToImage;

impl Mapper<CifarTenItemRaw, CifarTenItem> for BytesToImage {
    /// Convert a raw MNIST item (image bytes) to a MNIST item (2D array image).
    fn map(&self, item: &CifarTenItemRaw) -> CifarTenItem {
        // Ensure the image dimensions are correct.
        debug_assert_eq!(item.image_bytes.len(), WIDTH * HEIGHT);

        // Convert the image to a 2D array of floats.
        let mut image_array = [[0f32; WIDTH]; HEIGHT];
        for (i, pixel) in item.image_bytes.iter().enumerate() {
            let x = i % WIDTH;
            let y = i / HEIGHT;
            image_array[y][x] = *pixel as f32;
        }

        CifarTenItem {
            image: image_array,
            label: item.label,
        }
    }
}

type MappedDataset = MapperDataset<InMemDataset<CifarTenItemRaw>, BytesToImage, CifarTenItemRaw>;

/// The Cifar10 dataset consists of 60,000 28x28 black-and-white images in 10 classes, with 7,000
/// images per class. There are 50,000 training images and 10,000 test images.
///
/// The data is downloaded from the web from the [University of Toronto mirror](https://www.cs.toronto.edu/~kriz/cifar.html).
pub struct CifarTenDataset {
    dataset: MappedDataset,
}

impl Dataset<CifarTenItem> for CifarTenDataset {
    fn get(&self, index: usize) -> Option<CifarTenItem> {
        self.dataset.get(index)
    }

    fn len(&self) -> usize {
        self.dataset.len()
    }
}

impl CifarTenDataset {
    /// Creates a new train dataset.
    pub fn train() -> Self {
        Self::new("train")
    }

    /// Creates a new test dataset.
    pub fn test() -> Self {
        Self::new("test")
    }

    fn new(split: &str) -> Self {
        burn::data::dataset::HuggingfaceDatasetLoader::new("uoft-cs/cifar10");

        let dataset = InMemDataset::new(items);
        let dataset = MapperDataset::new(dataset, BytesToImage);

        Self { dataset }
    }
}
