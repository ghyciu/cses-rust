use std::io;
fn main() {
  // Get the array size N
  let mut array_size_input: String = String::new();
  io::stdin().read_line(&mut array_size_input).expect("");
  let array_size_i32: i32 = array_size_input.trim().parse().unwrap();

  // Get the array of numbers
  let mut array_input: String = String::new();
  io::stdin().read_line(&mut array_input).expect("");
  let array: Vec<i32> = array_input.trim().split_whitespace().map(|x: &str| x.to_string().parse().unwrap()).collect();

  // The sum of 1 to N can be solved using E(N) = N(N+1)/2
  // Get the final value by subtracting the sum of the array with E(N)
  let array_size: i128 = array_size_i32 as i128;
  let expected_sum: i128 = (array_size * (array_size + 1)) / 2;
  let actual_sum: i128 = array.iter().map(|&x| x as i128).sum::<i128>();
  print!("{}",  expected_sum - actual_sum);
}