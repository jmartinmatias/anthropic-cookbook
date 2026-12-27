package main

import "fmt"

func refund(paid, percent int64) int64 {
	return paid * min(max(percent, 0), 100) / 100
}

func main() {
	var paid, percent int64
	for {
		if n, _ := fmt.Scan(&paid, &percent); n != 2 {
			return
		}
		fmt.Println(refund(paid, percent))
	}
}
