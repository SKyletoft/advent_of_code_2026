use std::{
	collections::{BTreeSet, HashSet, VecDeque},
	hash::Hash,
	ops::Index,
	str::FromStr,
};

use wide::i32x16;

fn main() {
	let input = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))
		.split("\n\n")
		.map(Maze::from_str)
		.collect::<Result<Vec<Maze>, _>>()
		.unwrap();
	let p1 = input
		.iter()
		.map(|maze| maze.regions().map(|r| r.solve()).sum::<i64>())
		.product::<i64>();
	let p2 = input
		.iter()
		.map(|maze| maze.broadcast_solve())
		.product::<i64>();

	println!("{p1}\n{p2}");
}

struct Maze {
	grid: Box<[bool]>,
	width: i64,
	height: i64,
	starting_points: u8,
	starting_x: i32x16,
	starting_y: i32x16,
	ending_points: u8,
	ending_x: i32x16,
	ending_y: i32x16,
}

#[derive(Eq, PartialEq, Debug)]
#[allow(non_camel_case_types)]
struct i32x32(i32x16, i32x16);

impl Hash for i32x32 {
	fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
		self.0.to_array().hash(state);
		self.1.to_array().hash(state);
	}
}

impl Maze {
	fn regions<'a>(&'a self) -> impl Iterator<Item = StartingPoint<'a>> {
		self.starting_points()
			.map(|(x, y)| StartingPoint { x, y, maze: self })
	}

	fn starting_points(&self) -> impl Iterator<Item = (i32, i32)> {
		std::iter::zip(
			self.starting_x.as_array().iter().copied(),
			self.starting_y.as_array().iter().copied(),
		)
		.take(self.starting_points as usize)
	}

	fn ending_points(&self) -> impl Iterator<Item = (i32, i32)> {
		std::iter::zip(
			self.ending_x.as_array().iter().copied(),
			self.ending_y.as_array().iter().copied(),
		)
		.take(self.ending_points as usize)
	}

	fn broadcast_solve(&self) -> i64 {
		let mut visited_forwards = HashSet::new();
		let mut queue_forwards = VecDeque::new();

		let valid = i32x16::new(std::array::from_fn::<i32, 16, _>(|i| {
			if i < self.starting_points as _ {
				0xFF
			} else {
				0
			}
		}));
		queue_forwards.push_back((self.starting_x, self.starting_y, 0));

		while let Some((xs, ys, steps)) = queue_forwards.pop_front() {
			let x_eq = xs.simd_eq(self.ending_x);
			let y_eq = ys.simd_eq(self.ending_y);
			let all_lanes = (1 << self.starting_points) - 1;
			if ((x_eq & y_eq).to_bitmask() & all_lanes) == all_lanes {
				return steps as i64;
			}
			for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter() {
				let mut xs2 = xs + i32x16::from(dx);
				let mut ys2 = ys + i32x16::from(dy);
				let paths = self.simd_get((xs2, ys2));

				xs2 = paths.select(xs2, xs);
				ys2 = paths.select(ys2, ys);

				xs2 &= valid;
				ys2 &= valid;

				if !visited_forwards.contains(&i32x32(xs2, ys2)) {
					visited_forwards.insert(i32x32(xs2, ys2));
					queue_forwards.push_back((xs2, ys2, steps + 1));
				}
			}
		}

		println!("{visited_forwards:?}");
		panic!("Maze can't be solved!")
	}
}

impl Index<(i32, i32)> for Maze {
	type Output = bool;

	fn index(&self, (x, y): (i32, i32)) -> &Self::Output {
		assert!(self.width > x as i64);
		assert!(self.height > y as i64);
		&self.grid[x as usize + y as usize * self.width as usize]
	}
}

impl Maze {
	fn simd_get(&self, (xs, ys): (i32x16, i32x16)) -> i32x16 {
		for &x in xs.as_array().iter() {
			debug_assert!(self.width > x as i64);
		}
		for &y in ys.as_array().iter() {
			debug_assert!(self.height > y as i64);
		}
		let index = xs + ys * i32x16::from(self.width as i32);
		let mut ret = [0; 16];
		for (ret, index) in ret
			.iter_mut()
			.zip(index.as_array().iter())
			.take(self.starting_points as usize)
		{
			*ret = if self.grid[*index as usize] { 0xFF } else { 0 };
		}
		i32x16::from(ret)
	}
}

impl FromStr for Maze {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let mut width = 0i64;
		let mut height = 0i64;
		let mut grid = Vec::new();
		let mut starting_x = [0; _];
		let mut starting_y = [0; _];
		let mut starting_points = 0;
		let mut ending_x = [0; _];
		let mut ending_y = [0; _];
		let mut ending_points = 0;
		for (y, line) in s.trim().lines().enumerate() {
			height += 1;
			width = width.max(line.len() as i64);
			for (x, c) in line.bytes().enumerate() {
				match c {
					b'@' => {
						starting_x[starting_points as usize] = x as i32;
						starting_y[starting_points as usize] = y as i32;
						starting_points += 1;
						grid.push(true);
					}
					b'S' => {
						ending_x[ending_points as usize] = x as i32;
						ending_y[ending_points as usize] = y as i32;
						ending_points += 1;
						grid.push(true);
					}
					b'#' => grid.push(false),
					b'.' => grid.push(true),
					_ => return Err(()),
				}
			}
		}

		let starting_x = i32x16::new(starting_x);
		let starting_y = i32x16::new(starting_y);
		let ending_x = i32x16::new(ending_x);
		let ending_y = i32x16::new(ending_y);

		Ok(Maze {
			grid: grid.into_boxed_slice(),
			width,
			height,
			starting_points,
			starting_x,
			starting_y,
			ending_points,
			ending_x,
			ending_y,
		})
	}
}

struct StartingPoint<'a> {
	x: i32,
	y: i32,
	maze: &'a Maze,
}

impl StartingPoint<'_> {
	fn solve(&self) -> i64 {
		let mut visited = BTreeSet::new();
		let mut queue = VecDeque::new();

		queue.push_back((self.x, self.y, 0));

		while let Some((x, y, steps)) = queue.pop_front() {
			if self.maze.ending_points().any(|p| p == (x, y)) {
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
	.map(|maze| maze.regions().map(|r| r.solve()).sum::<i64>())
	.product::<i64>();

	assert_eq!(result, 48384);
}

#[test]
fn broadcast_first_region() {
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
	assert_eq!(input.broadcast_solve(), 21);
}

#[test]
fn broadcast_second_region() {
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
	assert_eq!(input.broadcast_solve(), 16);
}

#[test]
fn broadcast_third_region() {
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
	assert_eq!(input.broadcast_solve(), 34);
}

#[test]
fn broadcast_all() {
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
	.map(|maze| maze.broadcast_solve())
	.product::<i64>();

	assert_eq!(result, 11424);
}
