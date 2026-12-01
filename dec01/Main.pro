:- use_module(library(readutil)).

solve(Text, PartOne, PartTwo) :-
	split_string(Text, "\n", "\r \t", RawLines),
	exclude(=(""), RawLines, Lines),
	maplist(number_string, ParsedLines, Lines),
	maplist(count(ParsedLines), ParsedLines, CountsPerLine),
	pairs_keys_values(ValCountMap, CountsPerLine, ParsedLines),
	sort(ValCountMap, DeduplicatedRev),
	reverse(Deduplicated, DeduplicatedRev),
	[_-A , _-B , _-C | _] = DeduplicatedRev,
	[_-X , _-Y , _-Z | _] = Deduplicated,
	PartOne is X * Y * Z,
	PartTwo is A * B * C.

count([], _, 0).
count([Key|Xs], Key, Count) :-
	count(Xs, Key, InnerCount),
	Count is InnerCount + 1.
count([OtherKey|Xs], Key, Count) :-
	dif(Key, OtherKey),
	count(Xs, Key, Count).

main :-
	current_prolog_flag(argv, [File|_]),
	read_file_to_string(File, Text, []),
	solve(Text, Answer, Answer2),
	format('~w~n', [Answer]),
	format('~w~n', [Answer2]).

:- initialization(main, main).
