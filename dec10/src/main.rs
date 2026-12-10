fn main() {
	println!("Hello, world!");
}

#[test]
fn first_maze() {
	let input: Maze = "
#######
#@#...#
#.#.#.#
#...#.#
#.#####
#....S#
#######
"
	.parse()
	.unwrap();
	let region = input.regions().nth(0).unwrap();
	let expected = 8;
	assert_eq!(region.solve(), expected);
}

#[test]
fn second_maze() {
	let input: Maze = "
#######
#@....#
#.###.#
#.#.#.#
#.#.#.#
#...#S#
#######
"
	.parse()
	.unwrap();
	let region = input.regions().nth(0).unwrap();
	let expected = 8;
	assert_eq!(region.solve(), expected);
}

#[test]
fn third_maze() {
	let input: Maze = "
#######
#@....#
#.#####
#.#...#
#.#.#.#
#...#S#
#######
"
	.parse()
	.unwrap();
	let region = input.regions().nth(0).unwrap();
	let expected = 12;
	assert_eq!(region.solve(), expected);
}

#[test]
fn first_region() {
	let input: Maze = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"
	.parse()
	.unwrap();
	let expected = [8, 8, 12];
	for (region, expected) in input.regions().zip(expected) {
		assert_eq!(region.solve(), expected);
	}
}

#[test]
fn second_region() {
	let input: Maze = "
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
"
	.parse()
	.unwrap();
	let expected = 36;
	let prod = input.regions().map(|region| region.solve()).product();
	assert_eq!(prod, expected);
}

#[test]
fn third_region() {
	let input: Maze = "
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"
	.parse()
	.unwrap();
	let expected = 48;
	let prod = input.regions().map(|region| region.solve()).product();
	assert_eq!(prod, expected);
}
