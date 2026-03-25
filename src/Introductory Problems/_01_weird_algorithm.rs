use std::io;
fn main() {
  let mut input_string: String = String::new();
  io::stdin().read_line(&mut input_string).expect("Failed to read from stdin");
  let mut input: i64 = input_string.trim().parse().unwrap();
  print!("{} ", input);
  while input != 1 {
    if input % 2 == 0 {
      input /= 2;
    } else {
      input = (input * 3) + 1;
    }
    print!("{} ", input);
  }
}