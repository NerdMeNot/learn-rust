// Money as float64 dollars, in Go.
package main

import (
	"fmt"
	"math"
)

func main() {
	a, b := 0.1, 0.2
	fmt.Println("0.1 + 0.2 =", a+b)
	price := 1.15
	fmt.Println("$1.15 in cents:", int64(price*100))

	total := 0.0
	for i := 0; i < 1_000_000; i++ {
		total += 0.03
	}
	fmt.Println("a million calls at $0.03:", total)
	fmt.Println("in cents, for the invoice:", int64(total*100))
	fmt.Println("math.Round(2.5):", math.Round(2.5))
}
