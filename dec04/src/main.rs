const INPUT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"));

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

fn main() {
	let mut row_names = Vec::new();
	for (idx, line) in INPUT.lines().map(str::as_bytes).enumerate() {
		let name = format!("row{idx}");
		print!("{name}([");
		print!("{}", to_variable_slot(line[0]));
		for c in line.iter().copied().map(to_variable_slot).skip(1) {
			print!(", {c}");
		}
		println!("]).");
		row_names.push(name);
	}

	print!("p1([");
	for (idx, name) in row_names.iter().enumerate() {
		if idx > 0 {
			print!(", ");
		}
		print!("{name}");
	}
	println!("]).");

	print!("p2([");
	print!("{}", to_variable_slot(INPUT.as_bytes()[0]));
	for c in INPUT
		.bytes()
		.filter(|c| !c.is_ascii_whitespace())
		.map(to_variable_slot)
		.skip(1)
	{
		print!(", {c}");
	}
	println!("]).");
}
