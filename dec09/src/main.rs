use std::{
	fmt::Display,
	ops::{Index, IndexMut},
	str::FromStr,
};

macro_rules! grid {
	(
		$a:tt $b:tt $c:tt
		$d:tt $e:tt $f:tt
		$g:tt $h:tt $i:tt
	) => {
		[
			grid!(@c $a), grid!(@c $b), grid!(@c $c),
			grid!(@c $d), grid!(@c $e), grid!(@c $f),
			grid!(@c $g), grid!(@c $h), grid!(@c $i),
		]
	};
	(@c _) => { _ };
	(@c .) => { b'.' };
	(@c #) => { b'#' };
	(@c |) => { b'|' };
	(@c -) => { b'-' };
	(@c v) => { b'|' | b'F' | b'7' };
	(@c ^) => { b'|' | b'L' | b'J' };
	(@c <) => { b'-' | b'J' | b'7' };
	(@c >) => { b'-' | b'F' | b'L' };
	(@c w) => { b'-' | b'J' | b'L' | b'#' };
	(@c a) => { b'|' | b'7' | b'J' | b'#' };
	(@c s) => { b'-' | b'F' | b'7' | b'#' };
	(@c d) => { b'|' | b'F' | b'L' | b'#' };
}

fn main() {
	let input = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"));
	let mut grid: Grid = input.parse().unwrap();
	grid.deduce();
	println!("{grid}");
	println!("{}", grid.score());
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Grid {
	side: usize,
	buf: Box<[u8]>,
}

impl FromStr for Grid {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let mut lines = s.lines().peekable();
		let side = lines.peek().unwrap().len();
		let mut buf = Vec::with_capacity(side * side);

		for byte in s.bytes().filter(|c| *c != b'\n') {
			assert!(
				matches!(byte, b'.' | b'|' | b'-' | b'L' | b'J' | b'7' | b'F' | b'#'),
				"{} ({})",
				byte,
				byte as char
			);
			buf.push(byte);
		}

		let buf = buf.into_boxed_slice();

		Ok(Grid { side, buf })
	}
}

impl IndexMut<(usize, usize)> for Grid {
	fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
		assert!(x < self.side);
		assert!(y < self.side);

		&mut self.buf[y * self.side + x]
	}
}

impl Index<(usize, usize)> for Grid {
	type Output = u8;

	fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
		if x < self.side && y < self.side {
			&self.buf[y * self.side + x]
		} else {
			&b'#'
		}
	}
}

impl Display for Grid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for line in (0..self.side).map(|x| &self.buf[x * self.side..(x + 1) * self.side]) {
			for &byte in line {
				write!(f, "{}", byte as char)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

impl Grid {
	fn score(&self) -> u64 {
		let mut sum = 0;

		for y in 0..self.side {
			for x in 0..self.side {
				let here = match self[(x, y)] {
					b'|' => 2,
					b'-' => 3,
					b'F' => 5,
					b'7' => 7,
					b'L' => 11,
					b'J' => 13,
					_ => continue,
				};
				sum += (1 + y as u64 + x as u64 * 1000) * here;
			}
		}

		sum
	}

	#[rustfmt::skip]
	fn deduce_square(&self, x: usize, y: usize) -> u8 {
		match [
			self[(x - 1, y - 1)], self[(x, y - 1)], self[(x + 1, y - 1)],
			self[(x - 1, y)],     self[(x, y)],     self[(x + 1, y)],
			self[(x - 1, y + 1)], self[(x, y + 1)], self[(x + 1, y + 1)],
		] {
			grid!(
				_ v _
				_ . _
				_ ^ _
			) | grid!(
				_ _ _
				a . d
				_ _ _
			) => b'|',

			grid!(
				_ _ _
				> . <
				_ _ _
			) | grid!(
				_ w _
				_ . _
				_ s _
			) => b'-',

			grid!(
				_ v _
				> . _
				_ _ _
			) | grid!(
				_ _ _
				_ . d
				_ s _
			) => b'J',


			grid!(
				_ w _
				a . _
				_ _ _
			) | grid!(
				_ _ _
				_ . <
				_ ^ _
			) => b'F',

			grid!(
				_ _ _
				a . _
				_ s _
			) | grid!(
				_ v _
				_ . <
				_ _ _
			) => b'L',

			grid!(
				_ w _
				_ . d
				_ _ _
			) | grid!(
				_ _ _
				> . _
				_ ^ _
			) => b'7',

			_ => self[(x, y)],
		}
	}

	fn deduce(&mut self) {
		let mut buffer = self.clone();
		loop {
			buffer.buf.copy_from_slice(&self.buf);

			for y in 0..self.side {
				for x in 0..self.side {
					self[(x, y)] = buffer.deduce_square(x, y);
				}
			}

			if self == &buffer {
				break;
			}
		}
	}
}

#[test]
fn score_example() {
	let input: Grid = "F-7
|#|
L-J
"
	.parse()
	.unwrap();
	assert_eq!(input.score(), 50104);
}

#[test]
fn mid_example() {
	let mut input: Grid = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
	.parse()
	.unwrap();
	let expected: Grid = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"
	.parse()
	.unwrap();

	input.deduce();

	eprintln!("{input}");
	eprintln!("-------------");
	eprintln!("{expected}");

	assert_eq!(input, expected);
	assert_eq!(input.score(), 1853455);
}

#[test]
fn small_example() {
	let mut input: Grid = "...#..
......
F...F.
L..7..
......
...#..
"
	.parse()
	.unwrap();
	let expected: Grid = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"
	.parse()
	.unwrap();

	input.deduce();

	eprintln!("{input}");

	assert_eq!(input, expected);
	assert_eq!(input.score(), 290521);
}
