:- use_module(library(readutil)).

:- dynamic at/3.
:- dynamic offset/4.
:- dynamic between/3.

build_rules([Pos, "is", "at", XS, YS]) :-
	number_string(X, XS),
	number_string(Y, YS),
	assertz(at(Pos, X, Y)).
build_rules([Pos, "is", DXS, DYS, "from", Base]) :-
	number_string(DX, DXS),
	number_string(DY, DYS),
	assertz(offset(Pos, Base, DX, DY)).
build_rules([Pos, "is", "between", A, "and", B]) :-
	assertz(between(Pos, A, B)).

build([]).
build([R|Rows]) :- build_rules(R), build(Rows).

split_line(Line, Out) :- split_string(Line, " ,", " \t\n\r", Out).

find(Point, X, Y) :-
	at(Point, X, Y).
find(Point, X, Y) :-
	between(Point, A, B),
	find(A, AX, AY),
	find(B, BX, BY),
	X is (AX + BX) / 2,
	Y is (AY + BY) / 2.
find(Point, X, Y) :-
	between(A, Point, B),
	find(A, AX, AY),
	find(B, BX, BY),
	% Reverse maths
	.
find(Point, X, Y) :-
	between(A, B, Point),
	find(A, AX, AY),
	find(B, BX, BY),
	% Reverse maths
	.
find(Point, X, Y) :-
	offset(Point, Base, DX, DY),
	find(Base, BX, BY),
	X is BX + DX,
	Y is BY + DY.

find(Point, X, Y) :-
	offset(Base, Point, DX, DY),
	find(Base, BX, BY),
	X is BX - DX,
	Y is BY - DY.

main :-
	current_prolog_flag(argv, [File|_]),
	read_file_to_string(File, Text0, []),
	split_string(Text0, "\n", "\n", Rows),
	maplist(split_line, Rows, Parsed),
	build(Parsed),
	find("SHOVEL", SX, SY),
	find("X", X, Y),
	format("~w~n~w~n", [SX-SY, X-Y]).

:- initialization(main, main).
