:- ['src/input.pro'].

repeat_to_min(In, Min, In) :-
	length(In, Len),
	Len >= Min.
repeat_to_min(In, Min, Out) :-
	length(In, Len),
	Len < Min,
	append(In, In, Double),
	repeat_to_min(Double, Min, Out).

repeating_of(In, Limit, Out) :-
	repeat_to_min(In, Limit, TooLong),
	length(Out, Limit),
	prefix(Out, TooLong).

solve_line(P, Min) :-
	length(Vars, Min),
	Min > 0,
	call(P, InputsJustForLen),
	length(InputsJustForLen, Len),
	repeating_of(Vars, Len, Inputs),
	call(P, Inputs).

main :-
	p1(Problems),
	maplist(solve_line, Problems, Solutions),
	sum_list(Solutions, Sum),
	solve_line(p2, Min),
	format('~d~n~d~n', [Sum, Min]).

:- initialization(main, main).
