use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
	let input_path = &args[1];
    println!("Solving for {}", input_path);

	if let Ok(lines) = read_lines(input_path) {
		let mut list1 = Vec::new();
		let mut list2 = Vec::new();

		for line in lines.flatten() {
			let clean_line = line.replace('\n', "");
			if let Some((first, second)) = clean_line.split_once(" ") {
				println!("{} {}", first, second);
				let first_int = first.parse::<i32>().unwrap();
				let second_int = second.trim().parse::<i32>().unwrap();

				list1.push(first_int);
				list2.push(second_int);
			}
        }
		
		let res = solve(list1, list2);

		println!("res:{res}");
	}
}

fn solve(mut list1: Vec<i32>, mut list2: Vec<i32>) -> i32 {
	// Sort both inputs
	list1.sort();
	list2.sort();

	println!("{:?}", list1);
	println!("{:?}", list2);

	// Substract element-wise
	let sub: Vec<i32> = list1
	.iter()
	.zip(list2)
	.map(|(a, b)| i32::abs(a - b))
	.collect();

	// Sum it
	let res: i32 = sub.iter().sum();
	return res;
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

#[cfg(test)]
mod tests {
	use super::*;
    
	#[test]
    fn test_solve() {
        assert_eq!(solve([3,4,2,1,3,3].to_vec(), [4,3,5,3,9,3].to_vec()), 11);
    }
}