import re
import tempfile
import subprocess

out = []
vars = []
program = ""

with tempfile.NamedTemporaryFile(mode='w', suffix='.pl') as tmp, \
	open("input.txt", "r") as inp:

	data = inp.read()

	for line in data.split("\n"):
		xs = re.split(r'[\s,]+', line)
		match xs:
			case [p, 'is', 'at', x, y]:
				vars.append(p)
				out.append(f"{p}_X = {x}")
				out.append(f"{p}_Y = {y}")
				pass
			case [p, 'is', x, y, 'from', base]:
				vars.append(p)
				vars.append(base)
				out.append(f"{p}_X = {base}_X {x}")
				out.append(f"{p}_Y = {base}_Y {y}")
				pass
			case [p, 'is', 'between', a, 'and', b]:
				vars.append(p)
				vars.append(a)
				vars.append(b)
				out.append(f"{p}_X = ({a}_X + {b}_X) / 2")
				out.append(f"{p}_Y = ({a}_Y + {b}_Y) / 2")
				pass
			case ['']:
				pass
			case []:
				pass

	vars = list(set(vars))

	program += ":- use_module(library(clpq)).\n"
	program += "\n"
	program += "solve(SHOVEL_X-SHOVEL_Y, X_X-X_Y,\n"
	program += f"\t[ {vars[0]}_X, {vars[0]}_Y\n"
	for var in vars[1:]:
		program += f"\t, {var}_X, {var}_Y\n"
	program += "]) :- {\n"

	program += f"\t{out[0]} \n"
	for eq in out[1:]:
		program += f"\t, {eq}\n"

	program += "}.\n"

	program += "main :- solve(Shovel_X-Shovel_Y, X_X-X_Y, _), format('~d,~d~n~d,~d~n', [Shovel_X, Shovel_Y, X_X, X_Y]).\n"
	program += ":- initialization(main, main).\n"

	tmp.write(program)
	tmp.flush()

	subprocess.run(['swipl', '-q', '-s', tmp.name])
