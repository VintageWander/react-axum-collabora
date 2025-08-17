use rand::{
    distr::{Alphanumeric, SampleString},
    rng,
};

pub fn generate_token(length: usize) -> String {
    Alphanumeric.sample_string(&mut rng(), length)
}
