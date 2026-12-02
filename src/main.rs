use rusty_brain::neural_network;

fn main() {
    let x: f64 = neural_network::neuron(&[0.5, 0.2], &[0.4, 0.6], 0.1);
    println!("{x}");
}
