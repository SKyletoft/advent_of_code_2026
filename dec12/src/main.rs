use std::{
	collections::{BTreeSet, VecDeque},
	str::FromStr,
};

use smallvec::SmallVec;

fn main() {
	println!("Hello, world!");
}

struct Room {
	name: char,
	side: i8,
	recursive: Box<[char]>,
	mundane: Box<[bool]>,

	top_bottom: Option<i8>,
	top_left: Option<i8>,
	top_right: Option<i8>,
	bottom_left: Option<i8>,
	bottom_right: Option<i8>,
	left_right: Option<i8>,
}

impl FromStr for Room {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let s = s.trim();

		let blocks = s.split("\n\n").collect::<SmallVec<[&str; 3]>>();
		let name = blocks[0].as_bytes()[6] as char;
		let mut recursive = Vec::new();
		let mut mundane = Vec::new();

		for c in blocks[1].chars().filter(|c| !c.is_whitespace()) {
			recursive.push(c);
		}
		let recursive_side = (recursive.len() as f64).sqrt() as i8;
		for b in blocks[2]
			.bytes()
			.filter(|c| !c.is_ascii_whitespace())
			.map(|c| c == b'.')
		{
			mundane.push(b);
		}
		let mundane_side = (mundane.len() as f64).sqrt() as i8;

		if (recursive_side as usize).pow(2) != recursive.len()
			|| (mundane_side as usize).pow(2) != mundane.len()
			|| recursive_side != mundane_side
		{
			return Err(());
		}
		let side = mundane_side;

		let recursive = recursive.into_boxed_slice();
		let mundane = mundane.into_boxed_slice();

		let [
			top_bottom,
			top_left,
			top_right,
			bottom_left,
			bottom_right,
			left_right,
		] = djikstra(&mundane, side);

		Ok(Room {
			name,
			side,
			recursive,
			mundane,

			top_bottom,
			top_left,
			top_right,
			bottom_left,
			bottom_right,
			left_right,
		})
	}
}

fn djikstra(grid: &[bool], side: i8) -> [Option<i8>; 6] {
	let mut ret = [None; _];
	let entries = [
		(side / 2 + 1, 0),
		(side / 2 + 1, side - 1),
		(0, side / 2 + 1),
		(side - 1, side / 2 + 1),
	];

	for (x, y) in entries.iter().copied() {
		assert!(grid[x as usize + y as usize * side as usize]);
	}

	let search = |start: (i8, i8), end: (i8, i8)| -> Option<i8> {
		let mut queue = VecDeque::new();
		queue.push_back((start, 0));
		let mut visited = BTreeSet::new();
		visited.insert(start);

		while let Some(((x, y), dist)) = queue.pop_front() {
			if (x, y) == end {
				return Some(dist);
			}
			for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter() {
				let x_ = x + dx;
				let y_ = y + dy;
				visited.insert((x, y));
				if grid[x_ as usize + y_ as usize * side as usize] && !visited.contains(&(x_, y_)) {
					queue.push_back(((x_, y_), dist + 1));
				}
			}
		}

		None
	};

	let mut idx = 0;
	for (s_idx, start) in entries.iter().enumerate() {
		for end in entries.iter().skip(s_idx + 1) {
			let out = &mut ret[idx];
			*out = search(*start, *end);
			idx += 1;
		}
	}

	ret
}
