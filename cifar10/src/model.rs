use burn::{
    nn::{
        Dropout, DropoutConfig, Linear, LinearConfig, Relu,
        conv::{Conv2d, Conv2dConfig},
        pool::{MaxPool2d, MaxPool2dConfig},
    },
    prelude::*,
};

#[derive(Module, Debug)]
pub struct Model<B: Backend> {
    dropout: Dropout,
    activation: Relu,
    conv1: Conv2d<B>,
    conv2: Conv2d<B>,
    pool: MaxPool2d,
    linear1: Linear<B>,
    linear2: Linear<B>,
    linear3: Linear<B>,
}

#[derive(Config, Debug)]
pub struct ModelConfig {
    num_classes: usize,
    #[config(default = "[120, 84]")]
    hidden_size: [usize; 2],
    #[config(default = "0.5")]
    dropout: f64,
}

impl ModelConfig {
    /// Returns the initialized model.
    pub fn init<B: Backend>(&self, device: &B::Device) -> Model<B> {
        Model {
            activation: Relu::new(),
            dropout: DropoutConfig::new(self.dropout).init(),
            // [channels_in, channels_out], kernel_size
            conv1: Conv2dConfig::new([3, 64], [3, 3]).init(device),
            conv2: Conv2dConfig::new([64, 128], [3, 3]).init(device),
            pool: MaxPool2dConfig::new([2, 2]).init(),
            linear1: LinearConfig::new(8 * 8 * 128, self.hidden_size[0]).init(device),
            linear2: LinearConfig::new(self.hidden_size[0], self.hidden_size[1]).init(device),
            linear3: LinearConfig::new(self.hidden_size[1], self.num_classes).init(device),
        }
    }
}

impl<B: Backend> Model<B> {
    /// # Shapes
    ///   - Images [batch_size, height, width]
    ///   - Output [batch_size, num_classes]
    pub fn forward(&self, images: Tensor<B, 3>) -> Tensor<B, 2> {
        let [batch_size, height, width] = images.dims();

        let device = Default::default();
        // Create a tensor with dimensions [2, 3, 4]
        let tensor = Tensor::<B, 3>::ones([2, 3, 4], &device);
        // Reshape it to [2, 12], where 12 is inferred from the number of elements.
        let reshaped = tensor.reshape([2, -1]);

        // Create a channel at the second dimension.
        let x = images.reshape([batch_size, 1, height, width]); // 32 x 32 x 3

        let x = self.conv1.forward(x); // 32 x 32 x 64
        let x = self.activation.forward(x);
        let x = self.pool.forward(x); // 16 x 16 x 64

        let x = self.conv2.forward(x); // 16 x 16 x 128
        let x = self.activation.forward(x);
        let x = self.pool.forward(x); // 8 x 8 x 128

        let x = x.reshape([batch_size, 8 * 8 * 128]); // flatten

        let x = self.linear1.forward(x); // 120
        let x = self.activation.forward(x);
        let x = self.linear2.forward(x); // 84
        let x = self.activation.forward(x);

        self.linear3.forward(x) // [batch_size, num_classes]
    }
}
