{-# LANGUAGE GHC2024 #-}
{-# LANGUAGE TemplateHaskell #-}

module Main where

import Data.FileEmbed (embedFile)

import Data.ByteString.Char8 qualified as C8

input :: String
input = C8.unpack $(embedFile "input.txt")

runline acc s = case words s of
  ["acc", "=", "acc", "+", n] -> acc + read n
  ["acc", "=", "acc", "+", n, "if", "acc", ">", m] -> if acc > read m then acc + read n else acc
  ["acc", "=", "acc", "+", n, "if", "acc", "<", m] -> if acc < read m then acc + read n else acc
  ["acc", "=", "acc", "-", n] -> acc - read n
  ["acc", "=", "acc", "-", n, "if", "acc", ">", m] -> if acc > read m then acc - read n else acc
  ["acc", "=", n, "-", "acc"] -> read n - acc
  ["acc", "=", n, "-", "acc", "if", "acc", ">", m] -> if acc > read m then read n - acc else acc
  ["acc", "=", n, "-", "acc", "if", "acc", "<", m] -> if acc < read m then read n - acc else acc
  _ -> error . show $ (acc, s)

main = do
  print . foldl runline 2026 . lines $ input
