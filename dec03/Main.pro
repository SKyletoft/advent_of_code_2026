:- use_module(library(readutil)).

solve(Grid, Answer, Answer2) :-
	findall([X, Y, Width], square(Grid, X, Y, Width), Solutions),
	length(Solutions, Answer),
	findall([X, Y, DX, DY], rotated_square(Grid, X, Y, DX, DY), Solutions2),
	length(Solutions2, Answer2).

square(Grid, X, Y, Width) :-
	length(Grid, L),
	nth0(0, Grid, Row),
	length(Row, L),

	between(0, L, Y),
	between(0, L, X),

	wall(X, Y),

	between(1, L, Width),
	X2 is X + Width,
	Y2 is Y + Width,

	wall(X2, Y),
	wall(X, Y2),
	wall(X2, Y2).

rotated_square(Grid, X, Y, DX, DY) :-
	length(Grid, L),
	nth0(0, Grid, Row),
	length(Row, L),

	between(0, L, Y),
	between(0, L, X),

	wall(X, Y),
	X1 is X + 1,
	between(X1, L, X2),
	between(Y, L, Y2),

	wall(X2, Y2),
	DX is X2 - X, DY is Y2 - Y,
	X3 is X - DY, Y3 is Y + DX,
	wall(X3, Y3),
	X4 is X3 + DX, Y4 is Y3 + DY,
	wall(X4, Y4).

:- dynamic wall/2.
build_walls(Matrix) :-
	retractall(wall(_, _)),
	forall(
		(nth0(Y, Matrix, Row), nth0(X, Row, '#')),
		assertz(wall(X, Y))
	).

main :-
	current_prolog_flag(argv, [File|_]),
	read_file_to_string(File, Text0, []),
	split_string(Text0, "\n", "\n", Rows),
	maplist(string_chars, Rows, Matrix),
	build_walls(Matrix),
	solve(Matrix, Answer, Answer2),
	format('~d~n~d~n', [Answer, Answer2]).

:- initialization(main, main).
