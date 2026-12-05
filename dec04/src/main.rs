use std::{
	fmt::Write,
	process::{Command, ExitCode},
};

fn to_variable_slot(c: u8) -> &'static str {
	match c {
		b'r' => "'r'",
		b'o' => "'o'",
		b'y' => "'y'",
		b'g' => "'g'",
		b'b' => "'b'",
		b'v' => "'v'",
		_ => " _ ",
	}
}

fn generate_prolog(input: &str) -> String {
	let mut out = String::new();

	let mut row_count = 0u32;
	for (idx, line) in input.lines().enumerate() {
		let bytes = line.as_bytes();
		write!(out, "row{idx}([{}", to_variable_slot(bytes[0])).unwrap();
		for slot in bytes.iter().copied().skip(1).map(to_variable_slot) {
			write!(out, ", {slot}").unwrap();
		}
		writeln!(out, "]).").unwrap();
		row_count += 1;
	}

	write!(out, "p1([row0").unwrap();
	for idx in 1..row_count {
		write!(out, ", row{idx}").unwrap();
	}
	writeln!(out, "]).").unwrap();

	write!(out, "p2([{}", to_variable_slot(input.as_bytes()[0])).unwrap();
	for slot in input
		.bytes()
		.filter(|c| !c.is_ascii_whitespace())
		.skip(1)
		.map(to_variable_slot)
	{
		write!(out, ", {slot}").unwrap();
	}
	writeln!(out, "]).").unwrap();

	out
}

fn main() -> ExitCode {
	let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
	let input_path = std::env::args()
		.nth(1)
		.map(|p| {
			let p = std::path::PathBuf::from(p);
			if p.is_absolute() {
				p
			} else {
				manifest_dir.join(p)
			}
		})
		.unwrap_or_else(|| manifest_dir.join("input.txt"));
	let input: String = std::fs::read_to_string(&input_path)
		.unwrap_or_else(|e| panic!("failed to read {}: {e}", input_path.display()));
	let prolog_path = manifest_dir.join("src/input.pro");
	std::fs::write(&prolog_path, generate_prolog(&input))
		.unwrap_or_else(|e| panic!("failed to write {}: {e}", prolog_path.display()));

	let status = Command::new("swipl")
		.arg("Main.pro")
		.current_dir(manifest_dir)
		.status()
		.unwrap_or_else(|e| panic!("failed to spawn swipl: {e}"));

	ExitCode::from(status.code().unwrap_or(1) as u8)
}
