package twentysixteen_test

import (
	"fmt"
	"iter"
	"testing"

	"github.com/stretchr/testify/assert"
)

// chip0, gen0, chip1, gen1, ...
type rtgState [14]int

var safeCache = map[rtgState]bool{}

func (r rtgState) safe() bool {
	if res, ok := safeCache[r]; ok {
		return res
	}
	var unpairedChips []int
	for i := range 5 {
		chipIdx := 2 * i
		genIdx := chipIdx + 1
		if r[chipIdx] != r[genIdx] {
			unpairedChips = append(unpairedChips, i)
		}
	}
	for _, i := range unpairedChips {
		for j := range 5 {
			if i == j || r[2*j] == 0 {
				continue
			}
			if r[2*j+1] == r[2*i] {
				safeCache[r] = false
				return false
			}
		}
	}
	safeCache[r] = true
	return true
}

type buildingState struct {
	positions    rtgState
	liftPosition int
	elements     int
}

func (b buildingState) moves() iter.Seq[buildingState] {
	minFloor := 4
	for _, f := range b.positions {
		if f < minFloor && f != 0 {
			minFloor = f
		}
	}

	return func(yield func(buildingState) bool) {
		var floorIndices []int
		for i := range b.elements * 2 {
			if b.positions[i] == b.liftPosition {
				floorIndices = append(floorIndices, i)
			}
		}

		var moves []int
		if b.liftPosition < 4 {
			moves = append(moves, 1)
		}
		if b.liftPosition > minFloor {
			moves = append(moves, -1)
		}

		for _, move := range moves {
			for _, i := range floorIndices {
				nb := b
				nb.positions[i] += move
				nb.liftPosition += move
				if !nb.positions.safe() {
					continue
				}
				if !yield(nb) {
					return
				}
			}
			for i := 0; i < len(floorIndices)-1; i++ {
				for j := i + 1; j < len(floorIndices); j++ {
					nb := b
					nb.positions[floorIndices[i]] += move
					nb.positions[floorIndices[j]] += move
					nb.liftPosition += move
					if !nb.positions.safe() {
						continue
					}
					if !yield(nb) {
						return
					}
				}
			}
		}
	}
}

func TestSafe(t *testing.T) {
	tcs := map[string]struct {
		state    rtgState
		expected bool
	}{
		"safe-1": {
			state:    rtgState{2, 1, 3, 1},
			expected: true,
		},
		"safe-2": {
			state:    rtgState{2, 2, 1, 2},
			expected: true,
		},
		"unsafe-1": {
			state:    rtgState{2, 2, 2, 1},
			expected: false,
		},
	}

	for name, tc := range tcs {
		t.Run(name, func(t *testing.T) {
			assert.Equal(t, tc.expected, tc.state.safe())
		})
	}
}

func TestEx11a(t *testing.T) {
	initialState := buildingState{
		positions:    rtgState{1, 2, 1, 3},
		liftPosition: 1,
		elements:     2,
	}
	endState := initialState
	endState.positions = rtgState{4, 4, 4, 4}
	endState.liftPosition = 4
	moves := MinLiftMoves(initialState, endState)
	assert.Equal(t, moves, 11)
}

func TestReal11a(t *testing.T) {
	initialState := buildingState{
		positions:    rtgState{1, 2, 1, 1, 1, 2, 1, 1, 1, 1},
		liftPosition: 1,
		elements:     5,
	}
	endState := initialState
	endState.positions = rtgState{4, 4, 4, 4, 4, 4, 4, 4, 4, 4}
	endState.liftPosition = 4
	moves := MinLiftMoves(initialState, endState)
	assert.Equal(t, moves, 47)
}

func TestReal11b(t *testing.T) {
	initialState := buildingState{
		positions:    rtgState{1, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1},
		liftPosition: 1,
		elements:     7,
	}
	endState := initialState
	endState.positions = rtgState{4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4}
	endState.liftPosition = 4
	moves := MinLiftMoves(initialState, endState)
	assert.Equal(t, moves, 47)
}

func MinLiftMoves(initialState, endState buildingState) int {
	distances := map[int]map[buildingState]struct{}{0: {initialState: struct{}{}}}
	visited := map[buildingState]bool{}

	dist := 0
	for dist < 100 {
		fmt.Println(dist)
		if dist > 0 {
			distances[dist-1] = nil
		}
		distances[dist+1] = map[buildingState]struct{}{}
		for cur := range distances[dist] {
			if cur == endState {
				return dist
			}
			visited[cur] = true
			for nxt := range cur.moves() {
				if visited[nxt] {
					continue
				}
				distances[dist+1][nxt] = struct{}{}
			}
		}
		dist++
	}

	return -1
}
