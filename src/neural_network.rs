pub fn neuron(inputs: &[f64], weights: &[f64], bias: f64) -> f64 {
    let weighted_sum: f64 = inputs
        .iter()
        .zip(weights.iter())
        .map(|(input, weight)| input * weight)
        .sum();
    weighted_sum + bias
}
