pub fn neuron(inputs: &[f64], weights: &[f64], bias: f64) -> f64 {
    let weighted_sum: f64 = inputs
        .iter()
        .zip(weights.iter())
        .map(|(input, weight)| input * weight)
        .sum();
    activation_function(weighted_sum + bias)
}

pub fn activation_function(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}
