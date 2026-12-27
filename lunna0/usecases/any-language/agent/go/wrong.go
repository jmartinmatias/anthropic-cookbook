package main

import "fmt"

// 30,000,000 * 90 is too big for 32 bits, and Go says nothing.
func refund(paid, percent int32) int32 {
	return paid * min(max(percent, 0), 100) / 100
}

func main() {
	var paid, percent int32
	for {
		if n, _ := fmt.Scan(&paid, &percent); n != 2 {
			return
		}
		fmt.Println(refund(paid, percent))
	}
}
