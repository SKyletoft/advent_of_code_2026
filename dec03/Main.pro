:- use_module(library(readutil)).

solve(Grid, Answer, Answer2) :-
	findall([X, Y, Width], square(Grid, X, Y, Width), Solutions),
	length(Solutions, Answer),
	findall([X, Y, DX, DY], rotated_square(Grid, X, Y, DX, DY), Solutions2),
	length(Solutions2, Answer2).

get(Grid, X, Y, Val) :-
	nth0(Y, Grid, Row),
	nth0(X, Row, Val).

square(Grid, X, Y, Width) :-
	length(Grid, L),
	nth0(0, Grid, Row),
	length(Row, L),

	between(0, L, Y),
	between(0, L, X),

	get(Grid, X, Y, '#'),

	between(1, L, Width),
	X2 is X + Width,
	Y2 is Y + Width,

	get(Grid, X2, Y, '#'),
	get(Grid, X, Y2, '#'),
	get(Grid, X2, Y2, '#').

rotated_square(Grid, X, Y, DX, DY) :-
	length(Grid, L),
	nth0(0, Grid, Row),
	length(Row, L),

	between(0, L, Y),
	between(0, L, X),

	get(Grid, X, Y, '#'),
	X1 is X + 1,
	between(X1, L, X2),
	between(Y, L, Y2),

	get(Grid, X2, Y2, '#'),
	DX is X2 - X, DY is Y2 - Y,
	X3 is X - DY, Y3 is Y + DX,
	get(Grid, X3, Y3, '#'),
	X4 is X3 + DX, Y4 is Y3 + DY,
	get(Grid, X4, Y4, '#').


main :-
	current_prolog_flag(argv, [File|_]),
	read_file_to_string(File, Text0, []),
	split_string(Text0, "\n", "\n", Rows),
	maplist(string_chars, Rows, Matrix),
	solve(Matrix, Answer, Answer2),
	format('~d~n~d~n', [Answer, Answer2]).

:- initialization(main, main).
