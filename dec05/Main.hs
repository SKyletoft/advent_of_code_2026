module Main where

import Data.CallStack (HasCallStack)
import Data.Set (Set)

import Data.Set qualified as S (empty, fromList, toList, union)

oct :: HasCallStack => Int -> Int
oct = read . print8
 where
  print8 0 = "0"
  print8 n =
    let this = toEnum $ (n `mod` 8) + fromEnum '0'
        rest = print8 (n `div` 8)
     in rest ++ [this]

split :: String -> String -> [String]
split acc [] = [acc]
split acc (']' : ' ' : '[' : xs) = acc : split "" xs
split acc (x : xs) = split (acc ++ [x]) xs

bksp :: HasCallStack => Int -> Int
bksp = read . ('0' :) . reverse . tail . reverse . show

data Fn where
  Oct :: Fn
  Bksp :: Fn
  Mul :: Int -> Fn
  Add :: Int -> Fn
  Sub :: Int -> Fn
  Div :: Int -> Fn
  Arr :: Char -> Char -> Fn
  Const :: Int -> Fn
  deriving Show

parse :: HasCallStack => String -> Fn
parse "oct" = Oct
parse "bksp" = Bksp
parse ('*' : xs) = Mul $ read xs
parse ('+' : xs) = Add $ read xs
parse ('-' : xs) = Sub $ read xs
parse ('/' : xs) = Div $ read xs
parse (l : '-' : '>' : r : []) = Arr l r
parse (d : []) = Const (read [d])

apply :: HasCallStack => Fn -> Int -> Int
apply Oct = oct
apply Bksp = bksp
apply (Mul n) = (* n)
apply (Add n) = (+ n)
apply (Sub n) = (\x -> x - n)
apply (Div n) = (`div` n)
apply (Arr l r) = read . map (\d -> if d == l then r else d) . show
apply (Const d) = \n -> case show n of
  "0" -> d
  s -> read . (++ show d) . show $ n

apply2 :: HasCallStack => Fn -> Int -> Int
apply2 f n =
  let cand = apply f n
   in if length (show cand) > 4
        then n
        else cand

part1 :: HasCallStack => [Fn] -> Int
part1 fns =
  sum
    . S.toList
    . S.fromList
    . map ($ 0)
    $ [apply f . apply g . apply h | f <- fns, g <- fns, h <- fns]

part2 :: HasCallStack => [Fn] -> Int
part2 fns = sum . S.toList . go . S.fromList $ [0]
 where
  go :: Set Int -> Set Int
  go acc =
    let next = S.union acc $ S.fromList [apply2 f x | f <- fns, x <- S.toList acc]
     in if next == acc
          then acc
          else go next

both f g x = (f x, g x)

main =
  interact
    $ show
      . both part1 part2
      . map parse
      . split ""
      . reverse
      . drop 1
      . reverse
      . drop 1
