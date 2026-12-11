{-# LANGUAGE GHC2024 #-}
{-# LANGUAGE TemplateHaskell #-}

module Main where

import Data.FileEmbed (embedFile)
import Data.List (nub, sort)
import Debug.Trace

import Data.ByteString.Char8 qualified as C8

input :: String
input = C8.unpack $(embedFile "input.txt")

type Span = (Int, Int)
type Range = [Span]

simplify :: Range -> Range
simplify = merge . sort

merge :: Range -> Range
merge ((x, y) : xs)
  | y < x = merge xs
merge ((x, y) : (z, w) : xs)
  | y + 1 == z = merge ((minimum [x, y, z, w], maximum [x, y, z, w]) : xs)
  | z <= y     = merge ((minimum [x, y, z, w], maximum [x, y, z, w]) : xs)
  | otherwise  = (x, y) : merge ((z, w) : xs)
merge x = x

rangeToList :: Range -> [Int]
rangeToList [] = []
rangeToList ((lo, hi) : xs) = nub . sort $ [lo .. hi] ++ rangeToList xs

rangeLength :: Range -> Int
rangeLength [] = 0
rangeLength ((x, y) : xs) = y - x + 1 + rangeLength xs

data AST where
    Start  :: AST
    Add    :: AST -> Int -> AST
    GtAdd  :: AST -> Int -> Int -> AST
    LtAdd  :: AST -> Int -> Int -> AST
    Sub    :: AST -> Int -> AST
    GtSub  :: AST -> Int -> Int -> AST
    Sub2   :: Int -> AST -> AST
    GtSub2 :: Int -> AST -> Int -> AST
    LtSub2 :: Int -> AST -> Int -> AST
  deriving (Eq, Show)

p2 acc s = case words s of
  ["acc", "=", "acc", "+", n] -> Add acc (read n)
  ["acc", "=", "acc", "+", n, "if", "acc", ">", m] -> GtAdd acc (read n) (read m)
  ["acc", "=", "acc", "+", n, "if", "acc", "<", m] -> LtAdd acc (read n) (read m)
  ["acc", "=", "acc", "-", n] -> Sub acc (read n)
  ["acc", "=", "acc", "-", n, "if", "acc", ">", m] -> GtSub acc (read n) (read m)
  ["acc", "=", n, "-", "acc"] -> Sub2 (read n) acc
  ["acc", "=", n, "-", "acc", "if", "acc", ">", m] -> GtSub2 (read n) acc (read m)
  ["acc", "=", n, "-", "acc", "if", "acc", "<", m] -> LtSub2 (read n) acc (read m)
  _ -> error . show $ (acc, s)

solve :: Int -> AST -> Int
solve x =
  \case
    Start -> x
    Add a n ->
      let acc = solve x a
       in acc + n
    GtAdd a n m ->
      let acc = solve x a
       in if acc > m then acc + n else acc
    LtAdd a n m ->
      let acc = solve x a
       in if acc < m then acc + n else acc
    Sub a n ->
      let acc = solve x a
       in acc - n
    GtSub a n m ->
      let acc = solve x a
       in if acc > m then acc - n else acc
    Sub2 n a ->
      let acc = solve x a
       in n - acc
    GtSub2 n a m ->
      let acc = solve x a
       in if acc > m then n - acc else acc
    LtSub2 n a m ->
      let acc = solve x a
       in if acc < m then n - acc else acc

clip :: Span -> Range
clip (lo, hi) = [(lo, hi) | lo <= hi]

backsolve :: AST -> Range -> Range
backsolve Start r = r
backsolve ast r =
  let (a, f) = case ast of
        (Add a n) ->
          (a, (\(lo, hi) -> [(lo - n, hi - n), (hi - n, lo - n)]))
        (GtAdd a n m) ->
          (a, (\(lo, hi) -> [(lo, min hi m), (max lo (m + n + 1) - n, hi - n)]))
        (LtAdd a n m) ->
          (a, (\(lo, hi) -> [(max lo m, hi), (lo - n, min hi (m + n - 1) - n)]))
        (Sub a n) ->
          (a, (\(lo, hi) -> [(lo + n, hi + n)]))
        (GtSub a n m) ->
          (a, (\(lo, hi) -> [(lo, min hi m), (max lo (m - n + 1) + n, hi + n)]))
        (Sub2 n a) ->
          (a, (\(lo, hi) -> [(n - lo, n - hi), (n - hi, n - lo)]))
        (GtSub2 n a m) ->
          (a, (\(lo, hi) -> [(lo, min hi m), (n - min hi (n - m - 1), n - lo)]))
        (LtSub2 n a m) ->
          (a, (\(lo, hi) -> [(max lo m, hi), (n - hi, n - max lo (n - m + 1))]))
   in backsolve a . simplify . ((clip =<<) . f) =<< r

main = do
  let ast = foldl p2 Start . lines $ input
  print . solve 2026 $ ast
  let back = backsolve ast [(2026, 2026)]
  print . rangeLength $ back
