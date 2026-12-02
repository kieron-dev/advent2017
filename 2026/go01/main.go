package main

import (
	"bytes"
	"fmt"
	"os"
	"slices"
	"strconv"
)

func check(err error) {
	if err != nil {
		panic(err.Error())
	}
}

func main() {
	bs, err := os.ReadFile("../q01/src/input.txt")
	check(err)

	freqs := map[int]int{}
	for _, nbs := range bytes.Fields(bs) {
		n, err := strconv.Atoi(string(nbs))
		check(err)
		freqs[n]++
	}

	pairs := make([][2]int, 0, len(freqs))
	for k, v := range freqs {
		pairs = append(pairs, [2]int{k, v})
	}

	slices.SortFunc(pairs, func(a, b [2]int) int {
		return a[1] - b[1]
	})

	resA, resB := 1, 1

	for i := range 3 {
		resA *= pairs[len(pairs)-1-i][0]
		resB *= pairs[i][0]
	}

	fmt.Printf("Part A is %d, Part B is %d\n", resA, resB)
}
