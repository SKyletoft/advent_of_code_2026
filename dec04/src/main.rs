use anyhow::Result;
use swipl::prelude::*;

const INPUT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"));

fn main() -> PrologResult<()> {
	let engine = Engine::new();
	let activation = engine.activate();
	let context: Context<_> = activation.into();

	let mut sum = 0;

	for line in INPUT.lines() {
		let line = line.as_bytes();
		let as_char = |i| -> &str {
			match line.get(i) {
				Some(b'r') => "'r'",
				Some(b'o') => "'o'",
				Some(b'y') => "'y'",
				Some(b'g') => "'g'",
				Some(b'b') => "'b'",
				Some(b'v') => "'v'",
				_ => " _ ",
			}
		};
		let fact_text = format!(
			"goal({}, {}, {}, {}, {}, {}, {}, {}).",
			as_char(0),
			as_char(1),
			as_char(2),
			as_char(3),
			as_char(4),
			as_char(5),
			as_char(6),
			as_char(7),
		);

		let predicate_indicator = context.term_from_string("goal/8")?;
		context.call_once(pred!(abolish / 1), [&predicate_indicator])?;
		let fact = context.term_from_string(&fact_text)?;
		context.call_once(pred!(assertz / 1), [&fact])?;

		const QUERIES: [&str; 8] = [
			"goal(A, A, A, A, A, A, A, A)",
			"goal(A, B, A, B, A, B, A, B)",
			"goal(A, B, C, A, B, C, A, B)",
			"goal(A, B, C, D, A, B, C, D)",
			"goal(A, B, C, D, E, A, B, C)",
			"goal(A, B, C, D, E, F, A, B)",
			"goal(A, B, C, D, E, F, G, A)",
			"goal(A, B, C, D, E, F, G, H)",
		];

		for (idx, query) in QUERIES.iter().enumerate() {
			let query = context.term_from_string(query)?;
			if let Ok(()) = context.call_term_once(&query) {
				sum += idx + 1;
				break;
			}
		}
	}

	println!("{sum}");

	Ok(())
}
