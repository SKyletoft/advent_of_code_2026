:- use_module(library(readutil)).

distance('r'-'o', 1).
distance('o'-'y', 1).
distance('y'-'g', 1).
distance('g'-'b', 1).
distance('b'-'v', 1).
distance('v'-'r', 1).
distance(X-Y, D) :-
	distance(X-Z, 1),
	distance(Z-Y, D2),
	D is D2 + 1.

solve1(Chars, Answer) :-
	list_pairs(['v'|Chars], Pairs),
	maplist(distance, Pairs, Distances),
	sum_list(Distances, Sum),
	Answer is Sum - 1.

count_each([], [0, 0, 0, 0, 0, 0]).
count_each(['r'|Xs], [R, O, Y, G, B, V]) :- count_each(Xs, [R2, O, Y, G, B, V]), R is R2 + 1.
count_each(['o'|Xs], [R, O, Y, G, B, V]) :- count_each(Xs, [R, O2, Y, G, B, V]), O is O2 + 1.
count_each(['y'|Xs], [R, O, Y, G, B, V]) :- count_each(Xs, [R, O, Y2, G, B, V]), Y is Y2 + 1.
count_each(['g'|Xs], [R, O, Y, G, B, V]) :- count_each(Xs, [R, O, Y, G2, B, V]), G is G2 + 1.
count_each(['b'|Xs], [R, O, Y, G, B, V]) :- count_each(Xs, [R, O, Y, G, B2, V]), B is B2 + 1.
count_each(['v'|Xs], [R, O, Y, G, B, V]) :- count_each(Xs, [R, O, Y, G, B, V2]), V is V2 + 1.

step([R, O, Y, G, B, V], [0, O, Y, G, B, V], Out) :- R \= 0, Out is R * 6.
step([0, O, Y, G, B, V], [V2, 0, O, Y, G, B], 5) :- V \= 0, V2 is V - 1.
step([0, O, Y, G, B, 0], [B2, 0, 0, O, Y, G], 4) :- B \= 0, B2 is B - 1.
step([0, O, Y, G, 0, 0], [G2, 0, 0, 0, O, Y], 3) :- G \= 0, G2 is G - 1.
step([0, O, Y, 0, 0, 0], [Y2, 0, 0, 0, 0, O], 2) :- Y \= 0, Y2 is Y - 1.
step([0, O, 0, 0, 0, 0], [O2, 0, 0, 0, 0, 0], 1) :- O \= 0, O2 is O - 1.

iterate([0, 0, 0, 0, 0, 0], 0).
iterate(Freq, Out) :-
	step(Freq, Freq2, Steps),
	iterate(Freq2, Acc),
	Out is Acc + Steps.

solve2(Chars, Answer) :-
	count_each(Chars, Frequencies),
	iterate(Frequencies, Answer).

solve(Text, Answer, Answer2) :-
	string_chars(Text, Chars),
	solve1(Chars, Answer),
	solve2(Chars, Answer2).

list_pairs([], []).
list_pairs([_], []).
list_pairs([X,Y|Tail], Out) :-
	list_pairs([Y|Tail], Rest),
	Out = [X-Y|Rest].

main :-
	current_prolog_flag(argv, [File|_]),
	read_file_to_string(File, Text0, []),
	normalize_space(string(Text), Text0),
	solve(Text, Answer, Answer2),
	format('~w~n', [Answer]),
	format('~w~n', [Answer2]).

:- initialization(main, main).
