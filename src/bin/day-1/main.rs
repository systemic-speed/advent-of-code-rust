#![allow(unused)]

use std::{collections::HashMap, fs};


fn main() {
   // Goal: multiply the 3 biggest numbers and print it out
   let contents = fs::read_to_string("src/bin/day-1/inputs/input.txt")
                                             .expect("Failed to read src/bin/day-1/inputs/input.txt");
   
   let vals: Vec<i32> = contents.split_whitespace().map(|s| s.trim().parse().unwrap()).collect();

   let mut freq: HashMap<i32, i32> = HashMap::new();

   for val in vals {
      *freq.entry(val).or_insert(0) += 1;
   }

   let mut first = (0, i32::MAX); // change the thing to use 0 if you want the most common
   let mut second = (0, i32::MAX); // change the thing to use 0 if you want the most common
   let mut third = (0, i32::MAX); // change the thing to use 0 if you want the most common

   for key in freq.keys() {
      if let Some(freq_in_data) = freq.get(key) {
         if *freq_in_data <= first.1 { // flip it for most common
            third = second;
            second = first;
            first = (*key, *freq_in_data);
         }

         else if *freq_in_data <= second.1 {// flip it for most common
            third = second;
            second = (*key, *freq_in_data);
         }

         else if *freq_in_data <= third.1 {// flip it for most common
            third = (*key, *freq_in_data);
         }
      }
   }

   println!("{}", first.0 * second.0 * third.0);
}
