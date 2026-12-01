# Problem Statement

https://adventofcode.com/2026/day/1

# Thoughts

The goal of the problem is given a list of integer find the 3 most common occurrences

First thought is you can sort the list in O(nlogn) which would group all the same numbers together and scan through the list collecting the three longest occurrences of the same numbers.  The plus side is you can sort in place for no additional memory.  The downside is this can be done faster with additional memory

Second thought is this is a natural hashmap problem. Create a hashmap with (key = number, value = number of occurrences).  Hashmaps have O(1) insert so scan the list in O(n) and insert the data to count occurrences.  Then scan the keys for the three highest values.


