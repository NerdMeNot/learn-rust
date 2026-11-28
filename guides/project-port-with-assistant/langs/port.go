// The Go side of the habits on the porting page.
package main

import (
	"fmt"
	"strconv"
	"unicode/utf8"
)

func main() {
	n, err := strconv.Atoi(" 3")
	fmt.Printf("strconv.Atoi(\" 3\"): %d, error: %v\n", n, err)

	name := "Đặng Thu Hà"
	cut := name[:14]
	fmt.Printf("len(name): %d bytes, %d runes\n", len(name), utf8.RuneCountInString(name))
	fmt.Printf("name[:14]: %q, valid UTF-8: %v\n", cut, utf8.ValidString(cut))
}
