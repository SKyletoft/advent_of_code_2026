use std::{
	collections::{BTreeSet, VecDeque},
	ops::Index,
	str::FromStr,
};

fn main() {
	let result = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))
		.split("\n\n")
		.map(Maze::from_str)
		.collect::<Result<Vec<Maze>, _>>()
		.unwrap()
		.into_iter()
		.map(|maze| maze.regions().map(|r| r.solve() as i64).sum::<i64>())
		.product::<i64>();

	println!("{result}");
}

struct Maze {
	grid: Box<[bool]>,
	width: i64,
	height: i64,
	starting_points: Box<[(i64, i64)]>,
	ending_points: Box<[(i64, i64)]>,
}

impl Maze {
	fn regions<'a>(&'a self) -> impl Iterator<Item = StartingPoint<'a>> {
		self.starting_points
			.iter()
			.copied()
			.map(|(x, y)| StartingPoint { x, y, maze: self })
	}
}

impl Index<(i64, i64)> for Maze {
	type Output = bool;

	fn index(&self, (x, y): (i64, i64)) -> &Self::Output {
		&self.grid[(x + y * self.width) as usize]
	}
}

impl FromStr for Maze {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let mut width = 0i64;
		let mut height = 0i64;
		let mut grid = Vec::new();
		let mut starting_points = Vec::new();
		let mut ending_points = Vec::new();
		for (y, line) in s.trim().lines().enumerate() {
			height += 1;
			width = width.max(line.len() as i64);
			for (x, c) in line.bytes().enumerate() {
				match c {
					b'@' => {
						starting_points.push((x as i64, y as i64));
						grid.push(true);
					}
					b'S' => {
						ending_points.push((x as i64, y as i64));
						grid.push(true);
					}
					b'#' => grid.push(false),
					b'.' => grid.push(true),
					_ => return Err(()),
				}
			}
		}

		Ok(Maze {
			grid: grid.into_boxed_slice(),
			width,
			height,
			starting_points: starting_points.into_boxed_slice(),
			ending_points: ending_points.into_boxed_slice(),
		})
	}
}

struct StartingPoint<'a> {
	x: i64,
	y: i64,
	maze: &'a Maze,
}

impl StartingPoint<'_> {
	fn solve(&self) -> i64 {
		let mut visited = BTreeSet::new();
		let mut queue = VecDeque::new();

		queue.push_back((self.x, self.y, 0));

		while let Some((x, y, steps)) = queue.pop_front() {
			if self.maze.ending_points.contains(&(x, y)) {
				return steps;
			}
			for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter() {
				let x_ = x + dx;
				let y_ = y + dy;
				if self.maze[(x_, y_)] && !visited.contains(&(x_, y_)) {
					visited.insert((x_, y_));
					queue.push_back((x_, y_, steps + 1));
				}
			}
		}

		panic!("Maze can't be solved!")
	}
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
	let prod = input
		.regions()
		.map(|region| dbg!(region.solve()))
		.sum::<i64>();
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
	let prod = input.regions().map(|region| region.solve()).sum::<i64>();
	assert_eq!(prod, expected);
}

#[test]
fn all() {
	let result = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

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
	.split("\n\n")
	.map(Maze::from_str)
	.collect::<Result<Vec<Maze>, _>>()
	.unwrap()
	.into_iter()
	.map(|maze| maze.regions().map(|r| r.solve() as i64).sum::<i64>())
	.product::<i64>();

	assert_eq!(result, 48384);
}
