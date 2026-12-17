package main

// #include "ox_content.h"
import "C"
import (
	"encoding/json"
	"fmt"
	"unsafe"
)

func main() {
	source := []byte("# Go")
	result := C.ox_content_parse((*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(source))), C.size_t(len(source)), 0)
	defer C.ox_content_free(result)
	if result.status != C.OX_OK {
		panic(result.status)
	}
	ast := unsafe.Slice((*byte)(unsafe.Pointer(result.data)), int(result.len))
	if !json.Valid(ast) {
		panic("invalid MDAST")
	}
	fmt.Println(string(ast))
}
