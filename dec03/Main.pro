:- use_module(library(readutil)).

square(X, Y, Width) :-
	wall(X, Y),
	wall(X2, Y),
	X2 > X,
	Width is X2 - X,
	Y2 is Y + Width,
	wall(X, Y2),
	wall(X2, Y2).

rotated_square(X, Y, DX, DY) :-
	wall(X, Y),
	wall(X2, Y2),
	X2 > X,
	Y2 >= Y,
	DX is X2 - X,
	DY is Y2 - Y,
	X3 is X - DY,
	Y3 is Y + DX,
	X4 is X3 + DX,
	Y4 is Y3 + DY,
	wall(X3, Y3),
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
	findall([X, Y, Width], square(X, Y, Width), Solutions),
	length(Solutions, Answer),
	findall([X, Y, DX, DY], rotated_square(X, Y, DX, DY), Solutions2),
	length(Solutions2, Answer2),
	format('~d~n~d~n', [Answer, Answer2]).

:- initialization(main, main).
