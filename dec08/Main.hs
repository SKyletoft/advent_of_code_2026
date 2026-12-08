{-# LANGUAGE GHC2021 #-}
{-# LANGUAGE Strict #-}
{-# OPTIONS_GHC -fdefer-typed-holes -Wno-typed-holes #-}

module Main where

import Debug.Trace

seed :: String
seed = "nctkdbwv"

passwdStart :: Int
passwdStart = 1313

passwdLen :: Int
passwdLen = 16

generations :: [Int]
~generations = [length seed] ++ [1 + n + generations !! n | n <- [0 ..]]

-- | length . takeWhile (n >) $ generations
genIndex :: Int -> Int
genIndex n
  | n <= (length seed) = 0
  | otherwise =
      ceiling ((sqrt (fromIntegral (1 + 8 * (n - length seed))) - 1) / 2)

-- | generations !! genCount
generation :: Int -> Int
generation n = (length seed) + n * (n + 1) `div` 2

at :: Int -> Char
at n
  | n <= 0 = error "out of bounds"
  | n <= length seed = seed !! (n - 1)
  | otherwise =
      let genCount = genIndex n
          gen = generation (genCount - 1)
          nextGen = generation genCount
       in at $ genCount + nextGen - n

main :: IO ()
main = do
  print . map at . take passwdLen $ [passwdStart ..]
  print . map at . take passwdLen $ [100000000000000 + passwdStart ..]
